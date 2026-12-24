//! A PDF preview beside the `.tex` file, rebuilt each time you save.

mod tex;

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash as _, Hasher as _},
    path::{Path, PathBuf},
    sync::Arc,
};

use editor::{Editor, EditorEvent};
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Image, ImageFormat, SharedString,
    Task, Window, actions, img,
};
use project::{Project, trusted_worktrees::TrustedWorktrees};
use ui::prelude::*;
use util::ResultExt as _;
use workspace::{Item, SplitDirection, Workspace};

actions!(
    latex_preview,
    [
        /// Builds the LaTeX document you are editing and shows the PDF beside it.
        Preview,
    ]
);

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &Preview, window, cx| {
            preview(workspace, window, cx)
        });
    })
    .detach();

    // rebuild when a source file is saved
    cx.observe_new(|_: &mut Editor, _, cx: &mut Context<Editor>| {
        cx.subscribe_self(|editor, event: &EditorEvent, cx| {
            if !matches!(event, EditorEvent::Saved) {
                return;
            }
            let is_source = file_of(editor, cx).is_some_and(|(file, _)| {
                file.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| ["tex", "bib", "sty", "cls"].contains(&e))
            });
            let Some(workspace) = editor.workspace().filter(|_| is_source) else {
                return;
            };
            cx.defer(move |cx| {
                let previews: Vec<_> = workspace
                    .read(cx)
                    .items_of_type::<LatexPreview>(cx)
                    .collect();
                for preview in previews {
                    preview.update(cx, |preview, cx| preview.rebuild(cx));
                }
            });
        })
        .detach();
    })
    .detach();
}

/// The file in an editor and the project folder it belongs to.
fn file_of(editor: &Editor, cx: &App) -> Option<(PathBuf, PathBuf)> {
    let buffer = editor.buffer().read(cx).as_singleton()?;
    let file = buffer.read(cx).file()?.as_local()?.abs_path(cx);
    let folder = file.parent()?.to_path_buf();
    let project = editor
        .project()
        .and_then(|project| {
            project
                .read(cx)
                .visible_worktrees(cx)
                .map(|worktree| worktree.read(cx).abs_path().to_path_buf())
                .find(|root| root.is_dir() && file.starts_with(root))
        })
        .unwrap_or(folder);
    Some((file, project))
}

fn preview(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some((file, project)) = workspace
        .active_item_as::<Editor>(cx)
        .and_then(|editor| file_of(editor.read(cx), cx))
    else {
        return;
    };
    let document = tex::document_for(&file, &project);
    let open_project = workspace.project().clone();
    let existing = workspace.items_of_type::<LatexPreview>(cx).next();
    let view = match existing {
        Some(view) => {
            workspace.activate_item(&view, false, false, window, cx);
            view
        }
        None => {
            let view = cx.new(|cx| LatexPreview {
                focus_handle: cx.focus_handle(),
                project: open_project,
                document: document.clone(),
                pages: Vec::new(),
                pdf: None,
                error: None,
                building: None,
                again: false,
            });
            let focused = window.focused(cx);
            let active = workspace.active_pane().clone();
            let beside = workspace.split_pane(active, SplitDirection::Right, window, cx);
            workspace.add_item(beside, Box::new(view.clone()), None, false, false, window, cx);
            // a new pane takes the focus; give it back
            if let Some(focused) = focused {
                window.focus(&focused, cx);
            }
            view
        }
    };
    // save first, so the preview shows what is on screen
    let save = workspace.save_active_item(workspace::SaveIntent::Save, window, cx);
    cx.spawn(async move |_, cx| {
        save.await.log_err();
        view.update(cx, |view, cx| {
            if view.document != document {
                view.document = document;
                view.clear(cx);
            }
            view.rebuild(cx);
        });
    })
    .detach();
}

pub struct LatexPreview {
    focus_handle: FocusHandle,
    project: Entity<Project>,
    document: PathBuf,
    /// each page and its width divided by its height
    pages: Vec<(Arc<Image>, f32)>,
    pdf: Option<PathBuf>,
    error: Option<String>,
    building: Option<Task<()>>,
    /// a save arrived while building
    again: bool,
}

fn out_dir(document: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    document.hash(&mut hasher);
    paths::temp_dir()
        .join("latex")
        .join(format!("{:x}", hasher.finish()))
}

/// Whether the user trusts the folder the document is in (Zed's restricted mode). A document
/// outside every open folder is not trusted.
fn trusted(project: &Entity<Project>, document: &Path, cx: &mut App) -> bool {
    let Some(trusted) = TrustedWorktrees::try_get_global(cx) else {
        return true;
    };
    let store = project.read(cx).worktree_store();
    let Some(id) = project
        .read(cx)
        .find_worktree(document, cx)
        .map(|(worktree, _)| worktree.read(cx).id())
    else {
        return false;
    };
    trusted.update(cx, |trusted, cx| trusted.can_trust(&store, id, cx))
}

/// Width over height, from the size a PNG states at its start.
fn ratio(png: &[u8]) -> f32 {
    let number = |at: usize| {
        png.get(at..at + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .map_or(0, u32::from_be_bytes)
    };
    match (number(16), number(20)) {
        // A4, if the file says nothing sensible
        (0, _) | (_, 0) => 0.707,
        (width, height) => width as f32 / height as f32,
    }
}

impl LatexPreview {
    fn clear(&mut self, cx: &mut Context<Self>) {
        for (page, _) in self.pages.drain(..) {
            page.remove_asset(cx);
        }
        self.pdf = None;
        self.error = None;
        self.building = None;
        self.again = false;
    }

    fn rebuild(&mut self, cx: &mut Context<Self>) {
        if self.building.is_some() {
            self.again = true;
            return;
        }
        let document = self.document.clone();
        let out = out_dir(&document);
        // a latexmkrc is a program: ask about trust only when there is one to run
        let trusted = !tex::has_latexmkrc(&document) || trusted(&self.project, &document, cx);
        let build = cx.background_spawn(async move { tex::build(&document, &out, trusted) });
        self.building = Some(cx.spawn(async move |this, cx| {
            let result = build.await;
            this.update(cx, |this, cx| {
                this.building = None;
                match result {
                    Ok(built) => {
                        let pages = built
                            .pages
                            .into_iter()
                            .map(|png| {
                                let ratio = ratio(&png);
                                (Arc::new(Image::from_bytes(ImageFormat::Png, png)), ratio)
                            })
                            .collect::<Vec<_>>();
                        for (old, _) in std::mem::replace(&mut this.pages, pages) {
                            // unchanged pages are the same picture; keep those
                            if !this.pages.iter().any(|(page, _)| page.id() == old.id()) {
                                old.remove_asset(cx);
                            }
                        }
                        this.pdf = Some(built.pdf);
                        this.error = built.error;
                    }
                    // keep showing the last good pages under the message
                    Err(error) => this.error = Some(format!("{error:#}")),
                }
                if std::mem::take(&mut this.again) {
                    this.rebuild(cx);
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for LatexPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.building.is_some() {
            "Building…".to_string()
        } else if self.pages.len() == 1 {
            "1 page".to_string()
        } else {
            format!("{} pages", self.pages.len())
        };
        let pdf = self.pdf.clone();
        let name = self
            .document
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        v_flex()
            .size_full()
            .track_focus(&self.focus_handle)
            .bg(cx.theme().colors().editor_background)
            .child(
                h_flex()
                    .flex_none()
                    .px_3()
                    .py_1()
                    .gap_3()
                    .border_b_1()
                    .border_color(cx.theme().colors().border)
                    .child(Label::new(name).size(LabelSize::Small))
                    .child(Label::new(status).size(LabelSize::Small).color(Color::Muted))
                    .child(div().flex_1())
                    .when_some(pdf, |bar, pdf| {
                        bar.child(
                            Button::new("latex-open", "Open PDF")
                                .label_size(LabelSize::Small)
                                .on_click(move |_, _, cx| cx.open_with_system(&pdf)),
                        )
                    }),
            )
            .children(self.error.clone().map(|error| {
                v_flex()
                    .flex_none()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(cx.theme().colors().border)
                    .children(
                        error
                            .lines()
                            .map(|line| {
                                Label::new(line.to_string())
                                    .size(LabelSize::Small)
                                    .color(Color::Error)
                            })
                            .collect::<Vec<_>>(),
                    )
            }))
            .child(
                v_flex()
                    .id("latex-pages")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_3()
                    .gap_3()
                    .children(
                        self.pages
                            .iter()
                            .map(|(page, ratio)| {
                                // full width, and exactly as tall as the page is
                                // (a picture with an unset height takes its pixel height, so
                                // the box carries the shape and the picture fills it)
                                let mut frame = div().w_full().flex_none();
                                frame.style().aspect_ratio = Some(*ratio);
                                frame.child(img(page.clone()).size_full())
                            })
                            .collect::<Vec<_>>(),
                    ),
            )
    }
}

impl EventEmitter<()> for LatexPreview {}

impl Focusable for LatexPreview {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Item for LatexPreview {
    type Event = ();

    fn tab_content_text(&self, _: usize, _: &App) -> SharedString {
        "PDF".into()
    }

    fn tab_icon(&self, _: &Window, _: &App) -> Option<Icon> {
        Some(Icon::new(IconName::FileDoc))
    }
}
