//! A short first-run tour: a few pop-ups that point out what semi-colon has.
//! It opens once, the first time the editor starts, and any time from the command palette ("app tour: show").

use std::sync::atomic::{AtomicBool, Ordering};

use db::kvp::KeyValueStore;
use gpui::{
    App, AppContext as _, Context, DismissEvent, EventEmitter, FocusHandle, Focusable, Render, Window,
    actions,
};
use ui::{Button, ButtonStyle, Color, Label, LabelSize, StyledExt as _, TintColor, prelude::*};
use util::ResultExt as _;
use workspace::{ModalView, Workspace};

const DONE_KEY: &str = "semi_colon_tour_done";
static SHOWN_THIS_SESSION: AtomicBool = AtomicBool::new(false);

actions!(
    app_tour,
    [
        /// Shows the first-run tour again.
        Show
    ]
);

const STEPS: &[(&str, &str)] = &[
    ("Welcome to semi-colon", "A quick look around, a few short steps. You can skip it now and open it again later from the command palette (Ctrl+Shift+P, then \"app tour: show\")."),
    ("Your files", "The project panel on the left lists your folders and files. Click the caret beside a folder to open it. Right-click for new file, rename and delete."),
    ("Run and debug", "The green Run button at the top runs the file you are looking at (Shift+F10). The coral flag button debugs it (Shift+F9). The arrow beside them lists every task."),
    ("Your open files", "Open files sit in the tab bar at the bottom of the window. Right-click the bar to move it to the top if you prefer."),
    ("Terminal", "Alt+F12 opens the terminal. On Windows it starts bash; open the New menu in the terminal to start PowerShell instead."),
    ("Outline", "The outline panel lists the functions, classes and variables in the file you are editing. Click an entry to jump to it."),
    ("More than code", "Open a notebook (.ipynb), a SQL file with the database panel, an .http file to send requests, or a .tex file to see the PDF as you type."),
    ("Pick your look", "Settings, then Appearance: choose the Clay or Neo theme, and the icon style: Clay (faceted), Neo (neon outlines) or JetBrains (flat colour). The accent colour and icon size are there too."),
    ("Make it yours", "Settings open with Ctrl+Alt+S. The Update button in the bottom bar turns on when a new version is out, and installs it with one click."),
];

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, window, cx| {
        workspace.register_action(|workspace, _: &Show, window, cx| open(workspace, window, cx));
        let Some(window) = window else {
            return;
        };
        let kvp = KeyValueStore::global(cx);
        if matches!(kvp.read_kvp(DONE_KEY), Ok(Some(_))) {
            return;
        }
        if SHOWN_THIS_SESSION.swap(true, Ordering::AcqRel) {
            return;
        }
        cx.defer_in(window, |workspace, window, cx| {
            mark_done(cx);
            open(workspace, window, cx);
        });
    })
    .detach();
}

fn mark_done(cx: &mut App) {
    let kvp = KeyValueStore::global(cx);
    cx.background_spawn(async move {
        kvp.write_kvp(DONE_KEY.to_string(), "true".to_string()).await.log_err();
    })
    .detach();
}

fn open(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    workspace.toggle_modal(window, cx, |_window, cx| Tour {
        step: 0,
        focus_handle: cx.focus_handle(),
    });
}

struct Tour {
    step: usize,
    focus_handle: FocusHandle,
}

impl Tour {
    fn next(&mut self, cx: &mut Context<Self>) {
        if self.step + 1 >= STEPS.len() {
            cx.emit(DismissEvent);
        } else {
            self.step += 1;
            cx.notify();
        }
    }

    fn back(&mut self, cx: &mut Context<Self>) {
        self.step = self.step.saturating_sub(1);
        cx.notify();
    }
}

impl EventEmitter<DismissEvent> for Tour {}
impl ModalView for Tour {}

impl Focusable for Tour {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Tour {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, body) = STEPS[self.step];
        let last = self.step + 1 == STEPS.len();
        v_flex()
            .id("semi-colon-tour")
            .track_focus(&self.focus_handle)
            .elevation_3(cx)
            .w(rems(30.))
            .p_5()
            .gap_3()
            .child(Label::new(title).size(LabelSize::Large))
            .child(Label::new(body))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        Label::new(format!("{} of {}", self.step + 1, STEPS.len()))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("tour-skip", "Skip")
                                    .style(ButtonStyle::Outlined)
                                    .on_click(cx.listener(|_, _, _, cx| cx.emit(DismissEvent))),
                            )
                            .when(self.step > 0, |row| {
                                row.child(
                                    Button::new("tour-back", "Back")
                                        .style(ButtonStyle::Outlined)
                                        .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                                )
                            })
                            .child(
                                Button::new("tour-next", if last { "Done" } else { "Next" })
                                    .style(ButtonStyle::Tinted(TintColor::Accent))
                                    .on_click(cx.listener(|this, _, _, cx| this.next(cx))),
                            ),
                    ),
            )
    }
}
