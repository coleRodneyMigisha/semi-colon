//! semi-colon's motion. Every animation is short and started by an event, except the scan line,
//! which only exists while a task is running. Nothing here draws while the editor is idle, and
//! GPUI skips all of it when "reduce_motion" is on.

use std::{
    collections::{HashMap, HashSet},
    f32::consts::PI,
    time::Duration,
};

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Context, ElementId, EntityId, Global, Hsla, IntoElement, Render,
    Subscription, Window, div, ease_out_quint, prelude::*, px, relative,
};
use theme::ActiveTheme as _;

use crate::{HideStatusItem, ItemHandle, StatusItemView};

/// Saves so far, in all and per editor; the status bar's semicolon and the tab's icon react.
#[derive(Default)]
pub struct SaveCount {
    total: u64,
    files: HashMap<EntityId, u64>,
}
impl Global for SaveCount {}

impl SaveCount {
    pub fn record(&mut self, editor: EntityId) {
        self.total += 1;
        *self.files.entry(editor).or_default() += 1;
    }
}

/// A faint copy of a file's icon that slides off it when the file is opened or saved.
pub(crate) fn echo(item: EntityId, ghost: AnyElement, icon: AnyElement, cx: &App) -> AnyElement {
    let saves = cx
        .try_global::<SaveCount>()
        .and_then(|count| count.files.get(&item).copied())
        .unwrap_or(0);
    let id = ElementId::Name(format!("icon-echo-{}-{saves}", item.as_u64()).into());
    div()
        .relative()
        .child(icon)
        .child(div().absolute().top_0().child(ghost).with_animation(
            id,
            Animation::new(Duration::from_millis(450)).with_easing(ease_out_quint()),
            |ghost, t| ghost.left(px(6. * t)).opacity(0.8 * (1. - t)),
        ))
        .into_any_element()
}

/// Terminals whose task is still running.
#[derive(Default)]
struct Running(HashSet<EntityId>);
impl Global for Running {}

pub fn set_running(id: EntityId, running: bool, cx: &mut App) {
    let was_running = cx
        .try_global::<Running>()
        .is_some_and(|tasks| tasks.0.contains(&id));
    if was_running == running {
        return;
    }
    let tasks = &mut cx.default_global::<Running>().0;
    if running {
        tasks.insert(id);
    } else {
        tasks.remove(&id);
    }
    cx.refresh_windows();
}

/// A line of accent that runs along the top of a pane when it takes focus.
pub(crate) fn focus_trace(count: u64, color: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .h(px(1.))
        .bg(color)
        .with_animation(
            ("focus-trace", count),
            Animation::new(Duration::from_millis(420)).with_easing(ease_out_quint()),
            |line, t| line.w(relative(t)).opacity(1. - t * t * t),
        )
}

/// Under the top bar: a line drawn once when the window opens, and a scan line while a task runs.
pub(crate) fn toolbar_lines(cx: &App) -> impl IntoElement + use<> {
    let accent = cx.theme().colors().text_accent;
    let running = cx
        .try_global::<Running>()
        .is_some_and(|tasks| !tasks.0.is_empty());
    div()
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(px(2.))
        .overflow_hidden()
        .child(
            div().absolute().top_0().left_0().h(px(1.)).bg(accent).with_animation(
                "window-open",
                Animation::new(Duration::from_millis(550)).with_easing(ease_out_quint()),
                |line, t| line.w(relative(t)).opacity(1. - t * t * t),
            ),
        )
        .when(running, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .h(px(2.))
                    .w(relative(0.25))
                    .bg(accent)
                    .with_animation(
                        "scan",
                        Animation::new(Duration::from_millis(1400)).repeat(),
                        |line, t| line.left(relative(t * 1.25 - 0.25)),
                    ),
            )
        })
}

/// The small semicolon in the status bar.
pub struct SaveMark {
    _saves: Subscription,
}

impl SaveMark {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            _saves: cx.observe_global::<SaveCount>(|_, cx| cx.notify()),
        }
    }
}

impl Render for SaveMark {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let saves = cx.try_global::<SaveCount>().map_or(0, |count| count.total);
        let accent = cx.theme().colors().text_accent;
        let animation = || Animation::new(Duration::from_millis(500));
        // how far the two halves are apart: out and back again
        let apart = |t: f32| 3. * (PI * t).sin();
        div()
            .relative()
            .w(px(10.))
            .h(px(16.))
            .child(
                div()
                    .absolute()
                    .left(px(3.))
                    .size(px(4.))
                    .rounded_full()
                    .bg(accent)
                    .with_animation(("save-dot", saves), animation(), move |dot, t| {
                        dot.top(px(3. - apart(t)))
                    }),
            )
            .child(
                div()
                    .absolute()
                    .left(px(3.))
                    .w(px(4.))
                    .h(px(6.))
                    .rounded_br(px(4.))
                    .rounded_t(px(2.))
                    .bg(accent)
                    .with_animation(("save-comma", saves), animation(), move |comma, t| {
                        comma.top(px(9. + apart(t)))
                    }),
            )
    }
}

impl StatusItemView for SaveMark {
    fn set_active_pane_item(
        &mut self,
        _: Option<&dyn ItemHandle>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        None
    }
}
