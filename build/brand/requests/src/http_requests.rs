//! `.http` files: a ▶ Send line above each request, the response in a tab below,
//! and an import for Postman collections.

mod http;

use std::{
    any::Any,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use editor::{
    Addon, Anchor, Editor, EditorEvent, MultiBuffer,
    display_map::{BlockPlacement, BlockProperties, BlockStyle, CustomBlockId},
};
use futures::{AsyncReadExt as _, FutureExt as _};
use gpui::{
    App, AppContext as _, Context, Entity, PathPromptOptions, WeakEntity, Window,
    actions,
};
use http_client::{AsyncBody, HttpClient, HttpRequestExt as _, RedirectPolicy};
use language::{Buffer, Capability, Point};
use ui::{Tooltip, prelude::*};
use util::ResultExt as _;
use project::DirectoryLister;
use workspace::{OpenOptions, OpenPathPromptMode, SplitDirection, Workspace};

const BODY_LIMIT: u64 = 5 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(60);

actions!(
    http_requests,
    [
        /// Sends the request the cursor is in.
        SendRequest,
        /// Turns a Postman collection file into a `.http` file.
        ImportPostman,
    ]
);

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &SendRequest, window, cx| {
            let Some(editor) = workspace.active_item_as::<Editor>(cx) else {
                return;
            };
            let row = editor.update(cx, |editor, cx| {
                let snapshot = editor.display_snapshot(cx);
                editor.selections.newest::<Point>(&snapshot).head().row
            });
            send(workspace, &editor, row as usize, window, cx);
        });
        workspace.register_action(|workspace, _: &ImportPostman, window, cx| {
            import(workspace, window, cx)
        });
    })
    .detach();

    cx.observe_new(|editor: &mut Editor, _, cx: &mut Context<Editor>| {
        if !is_request_file(editor, cx) {
            return;
        }
        let mut shown = Vec::new();
        mark_requests(editor, &mut shown, cx);
        let mut lines = request_lines(editor, cx);
        cx.subscribe_self(move |editor, event: &EditorEvent, cx| {
            if matches!(event, EditorEvent::BufferEdited) {
                let now = request_lines(editor, cx);
                // blocks move with the text, so redraw only when requests come or go
                if now.len() != lines.len() {
                    mark_requests(editor, &mut shown, cx);
                }
                lines = now;
            }
        })
        .detach();
    })
    .detach();
}

fn is_request_file(editor: &Editor, cx: &App) -> bool {
    editor
        .buffer()
        .read(cx)
        .as_singleton()
        .and_then(|buffer| {
            let name = buffer.read(cx).file()?.file_name(cx).to_string();
            Some(name.ends_with(".http") || name.ends_with(".rest"))
        })
        .unwrap_or(false)
}

fn text_of(editor: &Editor, cx: &App) -> Option<String> {
    Some(editor.buffer().read(cx).as_singleton()?.read(cx).text())
}

fn request_lines(editor: &Editor, cx: &App) -> Vec<usize> {
    text_of(editor, cx).map_or_else(Vec::new, |text| http::request_lines(&text))
}

fn mark_requests(editor: &mut Editor, shown: &mut Vec<CustomBlockId>, cx: &mut Context<Editor>) {
    if !shown.is_empty() {
        editor.remove_blocks(shown.drain(..).collect(), None, cx);
    }
    let snapshot = editor.buffer().read(cx).snapshot(cx);
    let weak = cx.weak_entity();
    let blocks = request_lines(editor, cx).into_iter().map(|line| {
        let anchor = snapshot.anchor_before(Point::new(line as u32, 0));
        BlockProperties {
            placement: BlockPlacement::Above(anchor),
            height: Some(1),
            style: BlockStyle::Flex,
            render: send_button(weak.clone(), anchor),
            priority: 0,
        }
    });
    *shown = editor.insert_blocks(blocks.collect::<Vec<_>>(), None, cx);
}

fn send_button(editor: WeakEntity<Editor>, anchor: Anchor) -> editor::display_map::RenderBlock {
    Arc::new(move |block| {
        let editor = editor.clone();
        let id: usize = match block.block_id {
            editor::display_map::BlockId::Custom(id) => id.0,
            _ => 0,
        };
        div()
            .pl(block.anchor_x)
            .child(
                Button::new(("http-send", id), "▶ Send")
                    .label_size(LabelSize::Small)
                    .color(Color::Accent)
                    .tooltip(Tooltip::text("Send this request"))
                    .on_click(move |_, window, cx| {
                        let Some(editor) = editor.upgrade() else {
                            return;
                        };
                        let row = editor.update(cx, |editor, cx| {
                            let snapshot = editor.buffer().read(cx).snapshot(cx);
                            snapshot.summary_for_anchor::<Point>(&anchor).row
                        });
                        let Some(workspace) = editor.read(cx).workspace() else {
                            return;
                        };
                        workspace.update(cx, |workspace, cx| {
                            send(workspace, &editor, row as usize, window, cx)
                        });
                    }),
            )
            .into_any_element()
    })
}

/// Marks the editor that shows responses, so that it is reused.
struct ResponseView;

impl Addon for ResponseView {
    fn to_any(&self) -> &dyn Any {
        self
    }
}

fn response_editor(
    workspace: &mut Workspace,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) -> Entity<Editor> {
    let existing = workspace
        .items_of_type::<Editor>(cx)
        .find(|editor| editor.read(cx).addon::<ResponseView>().is_some());
    if let Some(editor) = existing {
        workspace.activate_item(&editor, false, false, window, cx);
        return editor;
    }
    let project = workspace.project().clone();
    let buffer = project.update(cx, |project, cx| {
        project.create_local_buffer("", None, false, cx)
    });
    // a response is not a file: never ask to save it
    buffer.update(cx, |buffer, cx| {
        buffer.set_capability(Capability::ReadOnly, cx)
    });
    let editor = cx.new(|cx| {
        let multi = cx.new(|cx| MultiBuffer::singleton(buffer, cx).with_title("Response".into()));
        let mut editor = Editor::for_multibuffer(multi, Some(project), window, cx);
        editor.set_read_only(true);
        editor.register_addon(ResponseView);
        editor
    });
    // not activated: typing, and newly opened files, stay where they were
    let focused = window.focused(cx);
    let active = workspace.active_pane().clone();
    let below = workspace.split_pane(active, SplitDirection::Down, window, cx);
    workspace.add_item(below, Box::new(editor.clone()), None, false, false, window, cx);
    // a new pane takes the focus; give it back
    if let Some(focused) = focused {
        window.focus(&focused, cx);
    }
    editor
}

fn show(buffer: &Entity<Buffer>, text: String, cx: &mut App) {
    buffer.update(cx, |buffer, cx| {
        buffer.set_capability(Capability::ReadWrite, cx);
        buffer.set_text(text, cx);
        buffer.set_capability(Capability::ReadOnly, cx);
    });
}

fn send(
    workspace: &mut Workspace,
    editor: &Entity<Editor>,
    row: usize,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) {
    let Some(text) = text_of(editor.read(cx), cx) else {
        return;
    };
    let view = response_editor(workspace, window, cx);
    let Some(buffer) = view.read(cx).buffer().read(cx).as_singleton() else {
        return;
    };
    let request = match http::request_at(&text, row) {
        Ok(request) => request,
        Err(error) => return show(&buffer, error.to_string(), cx),
    };
    show(&buffer, format!("Sending {} {} …", request.method, request.url), cx);
    let client = cx.http_client();
    let languages = workspace.project().read(cx).languages().clone();
    let timer = cx.background_executor().timer(TIMEOUT);
    cx.spawn_in(window, async move |_, cx| {
        let task = cx.background_spawn(perform(client, request));
        let outcome = futures::select_biased! {
            outcome = task.fuse() => outcome,
            _ = timer.fuse() => Err(anyhow::anyhow!("no answer after {} seconds", TIMEOUT.as_secs())),
        };
        let (text, json) = match outcome {
            Ok(response) => response.render(),
            Err(error) => (format!("Failed: {error:#}"), false),
        };
        let language = if json {
            languages.language_for_name("JSONC").await.log_err()
        } else {
            None
        };
        cx.update(|window, cx| {
            buffer.update(cx, |buffer, cx| buffer.set_language(language, cx));
            show(&buffer, text, cx);
            // start reading at the status line, however long the body is
            view.update(cx, |editor, cx| {
                editor.change_selections(Default::default(), window, cx, |selections| {
                    selections.select_ranges([Point::zero()..Point::zero()])
                });
            });
        })
        .log_err();
    })
    .detach();
}

struct Answer {
    status: String,
    headers: Vec<String>,
    body: Vec<u8>,
    took: Duration,
}

impl Answer {
    /// The text to show, and whether it should be highlighted as JSON.
    fn render(&self) -> (String, bool) {
        let json = serde_json::from_slice::<serde_json::Value>(&self.body)
            .ok()
            .and_then(|value| serde_json::to_string_pretty(&value).ok());
        // with a JSON body the status and headers become comments
        let prefix = if json.is_some() { "// " } else { "" };
        let size = self.body.len();
        let size = if size < 1024 {
            format!("{size} B")
        } else {
            format!("{:.1} kB", size as f64 / 1024.)
        };
        let mut text = format!(
            "{prefix}{} · {} ms · {size}\n",
            self.status,
            self.took.as_millis()
        );
        for header in &self.headers {
            text.push_str(&format!("{prefix}{header}\n"));
        }
        text.push('\n');
        let is_json = json.is_some();
        match json {
            Some(json) => text.push_str(&json),
            None => match std::str::from_utf8(&self.body) {
                Ok(body) => text.push_str(body),
                Err(_) => text.push_str("<binary data, not shown>"),
            },
        }
        (text, is_json)
    }
}

async fn perform(client: Arc<dyn HttpClient>, request: http::Request) -> Result<Answer> {
    let mut builder = http_client::Request::builder()
        .method(request.method.as_str())
        .uri(&request.url)
        .follow_redirects(RedirectPolicy::FollowLimit(10));
    if !request
        .headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("user-agent"))
    {
        builder = builder.header("User-Agent", "semi-colon");
    }
    for (name, value) in &request.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    let body = request.body.map_or_else(AsyncBody::empty, AsyncBody::from);
    let started = Instant::now();
    let response = client
        .send(builder.body(body).context("that request is not valid")?)
        .await?;
    let status = response.status();
    let status = format!(
        "{} {}",
        status.as_u16(),
        status.canonical_reason().unwrap_or_default()
    );
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| format!("{name}: {}", String::from_utf8_lossy(value.as_bytes())))
        .collect();
    let mut body = Vec::new();
    response
        .into_body()
        .take(BODY_LIMIT)
        .read_to_end(&mut body)
        .await?;
    Ok(Answer {
        status,
        headers,
        body,
        took: started.elapsed(),
    })
}

/// A new file name in `folder` that overwrites nothing.
fn free_path(folder: &Path, name: &str) -> PathBuf {
    let clean: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '-' })
        .collect();
    let clean = match clean.trim() {
        "" => "collection",
        clean => clean,
    };
    let mut path = folder.join(format!("{clean}.http"));
    let mut number = 2;
    // a link counts, even one that points nowhere: writing would follow it out of the project
    while path.symlink_metadata().is_ok() {
        path = folder.join(format!("{clean}-{number}.http"));
        number += 1;
    }
    path
}

fn import(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let project = workspace.project().clone();
    let lister = DirectoryLister::Local(project, workspace.app_state().fs.clone());
    let chosen = workspace.prompt_for_open_path(
        PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Import".into()),
        },
        lister,
        OpenPathPromptMode::SelectPath,
        window,
        cx,
    );
    cx.spawn_in(window, async move |workspace, cx| {
        let Some(source) = chosen.await?.and_then(|chosen| chosen.paths.into_iter().next()) else {
            return anyhow::Ok(());
        };
        let folder = workspace.read_with(cx, |workspace, cx| {
            workspace
                .project()
                .read(cx)
                .visible_worktrees(cx)
                .map(|worktree| worktree.read(cx).abs_path().to_path_buf())
                .find(|path| path.is_dir())
        })?;
        let folder = folder
            .or_else(|| source.parent().map(Path::to_path_buf))
            .context("nowhere to put the imported file")?;
        let imported = cx
            .background_spawn(async move {
                let json = std::fs::read_to_string(&source)?;
                let (name, text) = http::from_postman(&json)?;
                let path = free_path(&folder, &name);
                std::fs::write(&path, text)?;
                anyhow::Ok(path)
            })
            .await;
        match imported {
            Ok(path) => {
                workspace
                    .update_in(cx, |workspace, window, cx| {
                        workspace.open_abs_path(path, OpenOptions::default(), window, cx)
                    })?
                    .await?;
            }
            Err(error) => {
                cx.update(|window, cx| {
                    window.prompt(
                        gpui::PromptLevel::Warning,
                        "Could not import the collection",
                        Some(&error.to_string()),
                        &["OK"],
                        cx,
                    )
                })?
                .await?;
            }
        }
        Ok(())
    })
    .detach_and_log_err(cx);
}
