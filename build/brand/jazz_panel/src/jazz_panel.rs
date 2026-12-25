//! The Jazz Python panel: the Python of the Jazz program open in the editor, live.
//!
//! Jazz (`jazz-listen --live age.jz`) rewrites `age.py` after every phrase. This panel shows
//! that file for whichever `.jz` file is open, reloads it when it changes, and marks the lines
//! the last change made. It is read-only and says nothing aloud: Jazz speaks for itself in the
//! terminal. Drawing UI-JAZZ-ED-002.

mod code;

use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};

use anyhow::Result;
use editor::Editor;
use gpui::{
    Action, App, AsyncWindowContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Hsla,
    Pixels, SharedString, Task, WeakEntity, Window, actions,
};
use ui::prelude::*;
use workspace::{
    Workspace,
    dock::{DockPosition, Panel, PanelEvent},
};

use code::Kind;

/// How often the panel looks at the open tab and the Python file.
const LOOK_EVERY: Duration = Duration::from_millis(300);

actions!(
    jazz,
    [
        /// Shows or hides the Jazz Python panel.
        TogglePythonPanel,
    ]
);

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &TogglePythonPanel, window, cx| {
            workspace.toggle_panel_focus::<JazzPanel>(window, cx);
        });
    })
    .detach();
}

pub struct JazzPanel {
    focus_handle: FocusHandle,
    position: DockPosition,
    /// the .jz (or older .jazz) file in the active editor, if there is one
    jazz: Option<PathBuf>,
    /// when the Python file was last read, and its size then
    seen: Option<(SystemTime, u64)>,
    has_python: bool,
    lines: Vec<String>,
    changed: Vec<bool>,
    /// the panel opens by itself only the first time a .jz file is opened
    opened_once: bool,
    _watch: Task<()>,
}

/// Where the panel was last docked, kept between sessions.
fn position_file() -> PathBuf {
    paths::config_dir().join("jazz_panel_dock")
}

fn saved_position() -> DockPosition {
    match std::fs::read_to_string(position_file()).unwrap_or_default().trim() {
        "left" => DockPosition::Left,
        "bottom" => DockPosition::Bottom,
        _ => DockPosition::Right,
    }
}

/// The Jazz program in an editor, if that is what it shows: a .jz file (or an older .jazz one).
fn jazz_file(editor: &Editor, cx: &App) -> Option<PathBuf> {
    let buffer = editor.buffer().read(cx).as_singleton()?;
    let file = buffer.read(cx).file()?.as_local()?.abs_path(cx);
    file.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("jz") || extension.eq_ignore_ascii_case("jazz"))
        .then_some(file)
}

impl JazzPanel {
    pub async fn load(
        workspace: WeakEntity<Workspace>,
        mut cx: AsyncWindowContext,
    ) -> Result<Entity<Self>> {
        workspace.update_in(&mut cx, |workspace, window, cx| {
            let handle = workspace.weak_handle();
            cx.new(|cx| {
                let watch = cx.spawn_in(window, async move |this, cx| {
                    loop {
                        cx.background_executor().timer(LOOK_EVERY).await;
                        let Ok(open) = this.update(cx, |this: &mut JazzPanel, cx: &mut Context<JazzPanel>| {
                            this.look(&handle, cx)
                        }) else {
                            break;
                        };
                        if open {
                            handle
                                .update_in(cx, |workspace, window, cx| {
                                    workspace.open_panel::<JazzPanel>(window, cx)
                                })
                                .ok();
                        }
                    }
                });
                Self {
                    focus_handle: cx.focus_handle(),
                    position: saved_position(),
                    jazz: None,
                    seen: None,
                    has_python: false,
                    lines: Vec::new(),
                    changed: Vec::new(),
                    opened_once: false,
                    _watch: watch,
                }
            })
        })
    }

    /// Follow the open tab and reload the Python if it changed. True when the panel should open.
    fn look(&mut self, workspace: &WeakEntity<Workspace>, cx: &mut Context<Self>) -> bool {
        let active = workspace.upgrade().and_then(|workspace| {
            let editor = workspace.read(cx).active_item_as::<Editor>(cx)?;
            jazz_file(editor.read(cx), cx)
        });
        let mut open = false;
        if active != self.jazz {
            open = active.is_some() && !self.opened_once;
            self.opened_once |= active.is_some();
            self.jazz = active;
            self.seen = None;
            self.has_python = false;
            self.lines.clear();
            self.changed.clear();
            cx.notify();
        }
        let Some(python) = self.jazz.as_ref().map(|jazz| jazz.with_extension("py")) else {
            return open;
        };
        let stamp = std::fs::metadata(&python)
            .ok()
            .map(|meta| (meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), meta.len()));
        if stamp == self.seen {
            return open;
        }
        let first = self.seen.is_none();
        self.seen = stamp;
        match code::read_python(&python) {
            Some(text) => {
                let lines = code::shown_lines(&text);
                // the first look shows the file as it is; marks start with the next change
                self.changed = if first {
                    vec![false; lines.len()]
                } else {
                    code::changed_lines(&self.lines, &lines)
                };
                self.lines = lines;
                self.has_python = true;
            }
            None => {
                self.has_python = false;
                self.lines.clear();
                self.changed.clear();
            }
        }
        cx.notify();
        open
    }
}

fn colour(kind: Kind, cx: &App) -> Hsla {
    match kind {
        Kind::Plain => Color::Default,
        Kind::Keyword => Color::Accent,
        Kind::Builtin => Color::Info,
        Kind::Text => Color::Success,
        Kind::Number => Color::Warning,
        Kind::Note => Color::Muted,
    }
    .color(cx)
}

impl Render for JazzPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors();
        let file_name = self.jazz.as_ref().map(|jazz| {
            jazz.with_extension("py")
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
        let message = |text: &'static str| {
            v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_2()
                .p_4()
                .child(Label::new(text).color(Color::Muted))
        };
        let body = match &self.jazz {
            None => message("Open a Jazz program to see its Python.").into_any_element(),
            Some(jazz) if !self.has_python => {
                let name = jazz.file_name().unwrap_or_default().to_string_lossy().into_owned();
                message("No Python yet. Start Jazz with:")
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .border_1()
                            .border_color(colors.border)
                            .font_family("JetBrains Mono")
                            .text_sm()
                            .child(SharedString::from(format!("jazz-listen --live {name}"))),
                    )
                    .into_any_element()
            }
            Some(_) => v_flex()
                .id("jazz-python")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .py_2()
                .font_family("JetBrains Mono")
                .text_sm()
                .children(
                    self.lines
                        .iter()
                        .enumerate()
                        .map(|(index, line)| {
                            let marked = self.changed.get(index).copied().unwrap_or(false);
                            h_flex()
                                .w_full()
                                .px_3()
                                .min_h(px(20.))
                                .whitespace_nowrap()
                                .border_l_2()
                                .border_color(if marked {
                                    colors.border_focused
                                } else {
                                    gpui::transparent_black()
                                })
                                .when(marked, |row| row.bg(colors.editor_active_line_background))
                                .children(code::pieces(line).into_iter().map(|(kind, text)| {
                                    div()
                                        .text_color(colour(kind, cx))
                                        .child(SharedString::from(text))
                                }))
                        })
                        .collect::<Vec<_>>(),
                )
                .into_any_element(),
        };
        v_flex()
            .size_full()
            .track_focus(&self.focus_handle)
            .bg(colors.panel_background)
            .child(
                h_flex()
                    .flex_none()
                    .px_3()
                    .py_1()
                    .gap_3()
                    .border_b_1()
                    .border_color(colors.border)
                    .child(Label::new("Python").size(LabelSize::Small))
                    .child(div().flex_1())
                    .children(file_name.map(|name| {
                        Label::new(name).size(LabelSize::Small).color(Color::Muted)
                    })),
            )
            .child(body)
    }
}

impl EventEmitter<PanelEvent> for JazzPanel {}

impl Focusable for JazzPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for JazzPanel {
    fn persistent_name() -> &'static str {
        "Jazz Python Panel"
    }

    fn panel_key() -> &'static str {
        "JazzPanel"
    }

    fn position(&self, _: &Window, _: &App) -> DockPosition {
        self.position
    }

    fn position_is_valid(&self, _: DockPosition) -> bool {
        true
    }

    fn set_position(&mut self, position: DockPosition, _: &mut Window, cx: &mut Context<Self>) {
        self.position = position;
        let word = match position {
            DockPosition::Left => "left",
            DockPosition::Bottom => "bottom",
            DockPosition::Right => "right",
        };
        std::fs::write(position_file(), word).ok();
        cx.notify();
    }

    fn default_size(&self, _: &Window, _: &App) -> Pixels {
        px(320.)
    }

    fn icon(&self, _: &Window, _: &App) -> Option<IconName> {
        Some(IconName::Mic)
    }

    fn icon_tooltip(&self, _: &Window, _: &App) -> Option<&'static str> {
        Some("Jazz: Python")
    }

    fn toggle_action(&self) -> Box<dyn Action> {
        Box::new(TogglePythonPanel)
    }

    fn activation_priority(&self) -> u32 {
        19
    }
}
