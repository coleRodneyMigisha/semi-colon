//! ▶ runs the file you are looking at; the bug button debugs it with the editor's debugger.

mod plan;

use std::path::PathBuf;

use gpui::{App, AppContext as _, Context, Entity, PromptLevel, TaskExt as _, Window, actions};
use language::Buffer;
use project::{TaskSourceKind, WorktreeId};
use serde_json::json;
use task::{BuildTaskDefinition, DebugScenario, TaskContext, TaskTemplate};
use workspace::{SaveIntent, Workspace};

actions!(
    run_bar,
    [
        /// Saves and runs the file in the active tab.
        RunFile,
        /// Saves the file in the active tab and starts the debugger on it.
        DebugFile,
    ]
);

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &RunFile, window, cx| {
            start(workspace, false, window, cx)
        });
        workspace.register_action(|workspace, _: &DebugFile, window, cx| {
            start(workspace, true, window, cx)
        });
    })
    .detach();
}

struct Target {
    file: PathBuf,
    root: PathBuf,
    worktree: WorktreeId,
    buffer: Entity<Buffer>,
}

fn target(workspace: &Workspace, cx: &App) -> Option<Target> {
    let editor = workspace.active_item(cx)?;
    let path = editor.project_path(cx)?;
    let project = workspace.project().read(cx);
    let worktree = project.worktree_for_id(path.worktree_id, cx)?.read(cx);
    let file = project.absolute_path(&path, cx)?;
    // a file opened on its own is its own worktree
    let root = if worktree.abs_path().is_dir() {
        worktree.abs_path().to_path_buf()
    } else {
        file.parent()?.to_path_buf()
    };
    let buffer = project.get_open_buffer(&path, cx)?;
    Some(Target {
        file,
        root,
        worktree: path.worktree_id,
        buffer,
    })
}

fn explain(message: &str, window: &mut Window, cx: &mut Context<Workspace>) {
    let answer = window.prompt(PromptLevel::Info, message, None, &["OK"], cx);
    cx.background_spawn(async move {
        answer.await.ok();
    })
    .detach();
}

fn template(label: String, command: &plan::Command) -> TaskTemplate {
    TaskTemplate {
        label,
        command: command.line.to_string(),
        env: command
            .env
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
        cwd: Some(command.cwd.to_string_lossy().into_owned()),
        // the commands are written for PowerShell on Windows, whatever the terminal uses
        shell: if cfg!(windows) {
            task::Shell::Program("powershell".into())
        } else {
            Default::default()
        },
        ..Default::default()
    }
}

fn start(workspace: &mut Workspace, debug: bool, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(target) = target(workspace, cx) else {
        return explain("Open the file you want to run first.", window, cx);
    };
    let scratch = paths::temp_dir().join("run");
    let Some(plan) = plan::plan(&target.file, &target.root, &scratch) else {
        return explain(
            "▶ runs Python, Java, C, C++, C#, Rust, JavaScript, TypeScript, R, Go and shell files. \
             For anything else use the task list.",
            window,
            cx,
        );
    };
    let name = target
        .file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let save = workspace.save_active_item(SaveIntent::Save, window, cx);
    cx.spawn_in(window, async move |workspace, cx| {
        save.await?;
        workspace.update_in(cx, |workspace, window, cx| {
            if !debug {
                let task = template(format!("Run {name}"), &plan.run);
                workspace.schedule_task(
                    TaskSourceKind::UserInput,
                    &task,
                    &TaskContext::default(),
                    false,
                    window,
                    cx,
                );
                return;
            }
            let Some(plan) = plan.debug else {
                return explain("There is no debugger for this kind of file.", window, cx);
            };
            let cwd = target.file.parent().map(|folder| folder.to_path_buf());
            let (adapter, config, build) = match plan {
                plan::Debug::Script { adapter, program } => {
                    let mut config =
                        json!({ "request": "launch", "program": program, "cwd": cwd });
                    if adapter == "JavaScript" {
                        config["type"] = "pwa-node".into();
                        let typescript = program
                            .extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| ["ts", "mts", "cts"].contains(&e));
                        if typescript {
                            config["runtimeArgs"] = json!(["--experimental-strip-types"]);
                        }
                    }
                    (adapter, config, None)
                }
                plan::Debug::Compiled { build, program } => (
                    "CodeLLDB",
                    json!({ "request": "launch", "program": program, "cwd": cwd }),
                    Some(BuildTaskDefinition::Template {
                        task_template: template(format!("Build {name}"), &build),
                        locator_name: None,
                    }),
                ),
                plan::Debug::Cargo { dir } => (
                    "CodeLLDB",
                    // no "request": that is what makes the editor ask the locator which
                    // program the build made
                    json!({ "sourceLanguages": ["rust"] }),
                    Some(BuildTaskDefinition::Template {
                        task_template: TaskTemplate {
                            label: "cargo build".into(),
                            command: "cargo".into(),
                            args: vec!["build".into()],
                            cwd: Some(dir.to_string_lossy().into_owned()),
                            ..Default::default()
                        },
                        locator_name: Some("rust-cargo-locator".into()),
                    }),
                ),
                plan::Debug::DotNet { dir, project } => (
                    "netcoredbg",
                    json!({}),
                    Some(BuildTaskDefinition::Template {
                        task_template: TaskTemplate {
                            label: "dotnet build".into(),
                            command: "dotnet".into(),
                            // the shape the C# extension's locator reads: build, then project
                            args: vec!["build".into(), project.to_string_lossy().into_owned()],
                            cwd: Some(dir.to_string_lossy().into_owned()),
                            ..Default::default()
                        },
                        locator_name: Some("dotnet".into()),
                    }),
                ),
                plan::Debug::Java => ("Java", json!({ "request": "launch", "cwd": cwd }), None),
            };
            let scenario = DebugScenario {
                adapter: adapter.into(),
                label: format!("Debug {name}").into(),
                build,
                config,
                tcp_connection: None,
            };
            workspace.start_debug_session(
                scenario,
                TaskContext::default().into(),
                Some(target.buffer.clone()),
                Some(target.worktree),
                window,
                cx,
            );
        })
    })
    .detach_and_log_err(cx);
}
