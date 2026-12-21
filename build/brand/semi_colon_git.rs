//! Git actions that Zed leaves to the command line: merge, abort a merge, delete a tag, set who commits are
//! from. They are in the git panel's menu and the command palette; the work is done by `github_login`.

use editor::Editor;
use github_login::{
    AbortMerge, AbortRebase, AbortRevert, ContinueRebase, DeleteTag, MergeBranch, RebaseBranch, RevertCommit, SetIdentity,
};
use gpui::{
    App, Context, DismissEvent, Entity, EventEmitter, FocusHandle, Focusable, PromptLevel, SharedString, WeakEntity,
    Window,
};
use menu::{Cancel, Confirm};
use ui::prelude::*;
use workspace::{ModalView, Workspace};

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &MergeBranch, window, cx| merge_branch(workspace, window, cx));
        workspace.register_action(|workspace, _: &AbortMerge, window, cx| abort_merge(workspace, window, cx));
        workspace.register_action(|workspace, _: &RevertCommit, window, cx| revert_commit(workspace, window, cx));
        workspace.register_action(|workspace, _: &AbortRevert, window, cx| {
            confirm_and_run(workspace, window, cx, "Abort the revert?", "The branch goes back to how it was before the revert.", "Abort revert", |dir| {
                github_login::abort_revert(&dir).map(|()| "The revert was aborted.".to_string())
            })
        });
        workspace.register_action(|workspace, _: &RebaseBranch, window, cx| rebase_branch(workspace, window, cx));
        workspace.register_action(|workspace, _: &ContinueRebase, window, cx| {
            confirm_and_run(workspace, window, cx, "Continue the rebase?", "Use this after you resolved the conflicts and staged those files.", "Continue", |dir| {
                github_login::continue_rebase(&dir)
            })
        });
        workspace.register_action(|workspace, _: &AbortRebase, window, cx| {
            confirm_and_run(workspace, window, cx, "Abort the rebase?", "The branch goes back to how it was before the rebase. Changes you made while resolving conflicts are lost.", "Abort rebase", |dir| {
                github_login::abort_rebase(&dir).map(|()| "The rebase was aborted.".to_string())
            })
        });
        workspace.register_action(|workspace, _: &DeleteTag, window, cx| delete_tag(workspace, window, cx));
        workspace.register_action(|workspace, _: &SetIdentity, window, cx| set_identity(workspace, window, cx));
    })
    .detach();
}

fn report(workspace: &WeakEntity<Workspace>, cx: &mut gpui::AsyncWindowContext, message: String, keep: bool) {
    workspace
        .update(cx, |workspace, cx| github_login::say(workspace, message, keep, cx))
        .ok();
}

fn merge_branch(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(dir) = github_login::repo_dir(workspace, cx) else {
        github_login::say(workspace, "Open a folder first, then merge.", false, cx);
        return;
    };
    let handle = workspace.weak_handle();
    cx.spawn_in(window, async move |workspace, cx| {
        let listing = {
            let dir = dir.clone();
            cx.background_executor().spawn(async move { github_login::mergeable_branches(&dir) }).await
        };
        let names = match listing {
            Ok(names) if !names.is_empty() => names,
            Ok(_) => return report(&workspace, cx, "There is no other branch to merge.".into(), false),
            Err(error) => return report(&workspace, cx, format!("Could not list branches: {error:#}"), false),
        };
        let options: Vec<SharedString> = names.iter().map(|name| name.clone().into()).collect();
        let Ok(choose) = cx.update(|window, cx| {
            crate::picker_prompt::prompt("Merge which branch into the current one?", options, handle.clone(), window, cx)
        }) else {
            return;
        };
        let Some(index) = choose.await else { return };
        let branch = names[index].clone();
        let Ok(sure) = cx.update(|window, cx| {
            window.prompt(
                PromptLevel::Info,
                &format!("Merge {branch} into the current branch?"),
                Some("Save your open files first. If the two branches changed the same lines, you will be shown the conflicts to resolve."),
                &["Merge", "Cancel"],
                cx,
            )
        }) else {
            return;
        };
        if sure.await.ok() != Some(0) {
            return;
        }
        let outcome = cx.background_executor().spawn(async move { github_login::merge(&dir, &branch) }).await;
        match outcome {
            Ok(message) => report(&workspace, cx, message, false),
            Err(error) => report(&workspace, cx, format!("Could not merge: {error:#}"), true),
        }
    })
    .detach();
}

fn abort_merge(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(dir) = github_login::repo_dir(workspace, cx) else {
        github_login::say(workspace, "Open a folder first.", false, cx);
        return;
    };
    cx.spawn_in(window, async move |workspace, cx| {
        let Ok(sure) = cx.update(|window, cx| {
            window.prompt(
                PromptLevel::Warning,
                "Abort the merge?",
                Some("The branch goes back to how it was before the merge. Changes you made while resolving conflicts are lost."),
                &["Abort merge", "Keep going"],
                cx,
            )
        }) else {
            return;
        };
        if sure.await.ok() != Some(0) {
            return;
        }
        let outcome = cx.background_executor().spawn(async move { github_login::abort_merge(&dir) }).await;
        match outcome {
            Ok(()) => report(&workspace, cx, "The merge was aborted.".into(), false),
            Err(error) => report(&workspace, cx, format!("{error:#}"), false),
        }
    })
    .detach();
}

/// Ask "are you sure?", then run `run` in the repository folder and say how it went.
fn confirm_and_run(
    workspace: &mut Workspace,
    window: &mut Window,
    cx: &mut Context<Workspace>,
    title: &'static str,
    detail: &'static str,
    button: &'static str,
    run: impl FnOnce(std::path::PathBuf) -> anyhow::Result<String> + Send + 'static,
) {
    let Some(dir) = github_login::repo_dir(workspace, cx) else {
        github_login::say(workspace, "Open a folder first.", false, cx);
        return;
    };
    cx.spawn_in(window, async move |workspace, cx| {
        let Ok(sure) = cx.update(|window, cx| window.prompt(PromptLevel::Warning, title, Some(detail), &[button, "Cancel"], cx))
        else {
            return;
        };
        if sure.await.ok() != Some(0) {
            return;
        }
        match cx.background_executor().spawn(async move { run(dir) }).await {
            Ok(message) => report(&workspace, cx, message, false),
            Err(error) => report(&workspace, cx, format!("{error:#}"), true),
        }
    })
    .detach();
}

/// Pick one of `names`, confirm, then run `run(folder, choice)`.
fn pick_and_run(
    workspace: &mut Workspace,
    window: &mut Window,
    cx: &mut Context<Workspace>,
    list: impl FnOnce(&std::path::Path) -> anyhow::Result<Vec<(String, String)>> + Send + 'static,
    asking: &'static str,
    confirm_title: impl FnOnce(&str) -> String + 'static,
    confirm_detail: &'static str,
    button: &'static str,
    run: impl FnOnce(&std::path::Path, &str) -> anyhow::Result<String> + Send + 'static,
) {
    let Some(dir) = github_login::repo_dir(workspace, cx) else {
        github_login::say(workspace, "Open a folder first.", false, cx);
        return;
    };
    let handle = workspace.weak_handle();
    cx.spawn_in(window, async move |workspace, cx| {
        let listing = {
            let dir = dir.clone();
            cx.background_executor().spawn(async move { list(&dir) }).await
        };
        // each entry is (what to run on, what to show)
        let entries = match listing {
            Ok(entries) if !entries.is_empty() => entries,
            Ok(_) => return report(&workspace, cx, "There is nothing to choose from.".into(), false),
            Err(error) => return report(&workspace, cx, format!("{error:#}"), false),
        };
        let options: Vec<SharedString> = entries.iter().map(|(_, shown)| shown.clone().into()).collect();
        let Ok(choose) = cx.update(|window, cx| crate::picker_prompt::prompt(asking, options, handle.clone(), window, cx)) else {
            return;
        };
        let Some(index) = choose.await else { return };
        let target = entries[index].0.clone();
        let title = confirm_title(&entries[index].1);
        let Ok(sure) = cx.update(|window, cx| {
            window.prompt(PromptLevel::Warning, &title, Some(confirm_detail), &[button, "Cancel"], cx)
        }) else {
            return;
        };
        if sure.await.ok() != Some(0) {
            return;
        }
        match cx.background_executor().spawn(async move { run(&dir, &target) }).await {
            Ok(message) => report(&workspace, cx, message, false),
            Err(error) => report(&workspace, cx, format!("Could not finish: {error:#}"), true),
        }
    })
    .detach();
}

fn revert_commit(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    pick_and_run(
        workspace,
        window,
        cx,
        github_login::recent_commits,
        "Undo which commit?",
        |shown| format!("Undo the commit {shown}?"),
        "This adds a new commit that reverses it. The old commit stays in the history, so nothing is lost.",
        "Undo it",
        github_login::revert,
    );
}

fn rebase_branch(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    pick_and_run(
        workspace,
        window,
        cx,
        |dir| github_login::mergeable_branches(dir).map(|names| names.into_iter().map(|n| (n.clone(), n)).collect()),
        "Rebase the current branch onto which branch?",
        |shown| format!("Rebase the current branch onto {shown}?"),
        "Your commits are replayed on top of that branch, which rewrites them. If you already pushed them, \
         pushing again needs a force push. Save your open files first.",
        "Rebase",
        github_login::rebase,
    );
}

fn delete_tag(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(dir) = github_login::repo_dir(workspace, cx) else {
        github_login::say(workspace, "Open a folder first.", false, cx);
        return;
    };
    let handle = workspace.weak_handle();
    let token = github_login::saved_token(cx);
    cx.spawn_in(window, async move |workspace, cx| {
        let listing = {
            let dir = dir.clone();
            cx.background_executor().spawn(async move { github_login::tags(&dir) }).await
        };
        let names = match listing {
            Ok(names) if !names.is_empty() => names,
            Ok(_) => return report(&workspace, cx, "This repository has no tags.".into(), false),
            Err(error) => return report(&workspace, cx, format!("Could not list tags: {error:#}"), false),
        };
        let options: Vec<SharedString> = names.iter().map(|name| name.clone().into()).collect();
        let Ok(choose) =
            cx.update(|window, cx| crate::picker_prompt::prompt("Delete which tag?", options, handle.clone(), window, cx))
        else {
            return;
        };
        let Some(index) = choose.await else { return };
        let tag = names[index].clone();
        let Ok(sure) = cx.update(|window, cx| {
            window.prompt(
                PromptLevel::Warning,
                &format!("Delete the tag \"{tag}\"?"),
                Some("Deleting it only on this computer leaves it on GitHub. Deleting it there too removes it for everyone."),
                &["Delete here only", "Delete here and on GitHub", "Cancel"],
                cx,
            )
        }) else {
            return;
        };
        let remote = match sure.await.ok() {
            Some(0) => false,
            Some(1) => true,
            _ => return,
        };
        let token = token.await;
        let outcome = cx
            .background_executor()
            .spawn(async move { github_login::delete_tag(&dir, &tag, remote, token.as_deref()) })
            .await;
        match outcome {
            Ok(message) => report(&workspace, cx, message, false),
            Err(error) => report(&workspace, cx, format!("Could not delete the tag: {error:#}"), true),
        }
    })
    .detach();
}

fn set_identity(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let dir = github_login::repo_dir(workspace, cx).unwrap_or_else(|| std::path::PathBuf::from("."));
    let current = github_login::identity(&dir)
        .map(|(name, email)| format!("{name} <{email}>"))
        .unwrap_or_default();
    workspace.toggle_modal(window, cx, |window, cx| IdentityModal::new(current, window, cx));
}

/// One line, "Your Name <you@example.com>": the name and email that go on every commit from this computer.
struct IdentityModal {
    editor: Entity<Editor>,
}

impl IdentityModal {
    fn new(current: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            let mut editor = Editor::single_line(window, cx);
            editor.set_placeholder_text("Your Name <you@example.com>", window, cx);
            if !current.is_empty() {
                editor.set_text(current, window, cx);
            }
            editor
        });
        Self { editor }
    }

    fn cancel(&mut self, _: &Cancel, _window: &mut Window, cx: &mut Context<Self>) {
        cx.emit(DismissEvent);
    }

    fn confirm(&mut self, _: &Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.editor.read(cx).text(cx);
        let Some((name, email)) = github_login::parse_identity(&text) else {
            // keep the box open: say what shape is expected
            window.prompt(
                PromptLevel::Info,
                "Name and email",
                Some("Type your name, then your email in angle brackets, like: Ada Lovelace <ada@example.com>"),
                &["OK"],
                cx,
            );
            return;
        };
        let outcome = github_login::set_identity(&name, &email);
        let message = match outcome {
            Ok(()) => format!("Commits will now be made as {name} <{email}>."),
            Err(error) => format!("Could not save your name and email: {error:#}"),
        };
        window.prompt(PromptLevel::Info, "Git identity", Some(&message), &["OK"], cx);
        cx.emit(DismissEvent);
    }
}

impl EventEmitter<DismissEvent> for IdentityModal {}
impl ModalView for IdentityModal {}
impl Focusable for IdentityModal {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.focus_handle(cx)
    }
}

impl Render for IdentityModal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .key_context("IdentityModal")
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::confirm))
            .elevation_2(cx)
            .w(rems(34.))
            .child(
                h_flex().px_3().pt_2().pb_1().w_full().gap_1p5().child(
                    Headline::new("Who are your commits from?").size(HeadlineSize::XSmall),
                ),
            )
            .child(div().px_3().pb_1().w_full().child(self.editor.clone()))
            .child(
                div().px_3().pb_3().w_full().child(
                    Label::new("Git puts this name and email on every commit you make.")
                        .color(Color::Muted)
                        .size(LabelSize::Small),
                ),
            )
    }
}
