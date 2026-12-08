//! The tab that shows what a query returned.

use std::{ops::Range, rc::Rc, time::Instant};

use anyhow::Result;
use gpui::{App, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Task, Window};
use ui::{
    ColumnWidthConfig, ResizableColumnsState, Table, TableInteractionState, TableResizeBehavior,
    prelude::*,
};
use workspace::{Item, SplitDirection, Workspace};

use crate::db::Grid;

enum State {
    Running,
    Done {
        grid: Rc<Grid>,
        summary: String,
        widths: Option<Entity<ResizableColumnsState>>,
    },
    Failed(String),
}

pub struct ResultsView {
    focus_handle: FocusHandle,
    title: SharedString,
    state: State,
    interaction: Entity<TableInteractionState>,
    run: Option<Task<()>>,
}

/// Shows the outcome of `query` in the results tab, opening it below the editor if needed.
pub fn show(
    workspace: &mut Workspace,
    title: String,
    query: Task<Result<Grid>>,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) {
    let existing = workspace.items_of_type::<ResultsView>(cx).next();
    let view = match existing {
        Some(view) => {
            workspace.activate_item(&view, false, false, window, cx);
            view
        }
        None => {
            let view = cx.new(|cx| ResultsView {
                focus_handle: cx.focus_handle(),
                title: SharedString::default(),
                state: State::Running,
                interaction: cx.new(|cx| TableInteractionState::new(cx)),
                run: None,
            });
            // not activated: typing, and newly opened files, stay where they were
            let focused = window.focused(cx);
            let active = workspace.active_pane().clone();
            let below = workspace.split_pane(active, SplitDirection::Down, window, cx);
            workspace.add_item(below, Box::new(view.clone()), None, false, false, window, cx);
            // a new pane takes the focus; give it back
            if let Some(focused) = focused {
                window.focus(&focused, cx);
            }
            view
        }
    };
    view.update(cx, |view, cx| view.run(title.into(), query, cx));
}

impl ResultsView {
    fn run(&mut self, title: SharedString, query: Task<Result<Grid>>, cx: &mut Context<Self>) {
        self.title = title;
        self.state = State::Running;
        cx.notify();
        let started = Instant::now();
        // replacing the task discards the outcome of a query that is still running
        self.run = Some(cx.spawn(async move |this, cx| {
            let result = query.await;
            this.update(cx, |this, cx| {
                this.state = match result {
                    Ok(grid) => Self::done(grid, started, cx),
                    Err(error) => State::Failed(error.to_string()),
                };
                cx.notify();
            })
            .ok();
        }));
    }

    fn done(grid: Grid, started: Instant, cx: &mut Context<Self>) -> State {
        let took = format!("{} ms", started.elapsed().as_millis());
        let columns = grid.columns.len();
        let summary = if columns == 0 {
            format!("No rows returned · {} affected · {took}", grid.affected)
        } else if grid.truncated {
            format!("First {} rows · {took}", grid.rows.len())
        } else {
            format!("{} rows · {took}", grid.rows.len())
        };
        let widths = (columns > 0).then(|| {
            let widths: Vec<gpui::Pixels> = (0..columns)
                .map(|column| {
                    let longest = grid
                        .rows
                        .iter()
                        .take(100)
                        .filter_map(|row| row[column].as_ref())
                        .map(|cell| cell.chars().count())
                        .chain([grid.columns[column].chars().count()])
                        .max()
                        .unwrap_or(4);
                    px((longest.clamp(4, 48) * 8 + 24) as f32)
                })
                .collect();
            cx.new(|_| {
                ResizableColumnsState::new(
                    columns,
                    widths,
                    vec![TableResizeBehavior::Resizable; columns],
                )
            })
        });
        State::Done {
            grid: Rc::new(grid),
            summary,
            widths,
        }
    }
}

impl Render for ResultsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = match &self.state {
            State::Running => "Running…".to_string(),
            State::Done { summary, .. } => summary.clone(),
            State::Failed(_) => "Failed".to_string(),
        };
        let body = match &self.state {
            State::Failed(error) => div()
                .p_3()
                .child(Label::new(error.clone()).color(Color::Error))
                .into_any_element(),
            State::Done {
                grid,
                widths: Some(widths),
                ..
            } => {
                let headers: Vec<AnyElement> = grid
                    .columns
                    .iter()
                    .map(|name| Label::new(name.clone()).single_line().into_any_element())
                    .collect();
                let rows = grid.clone();
                Table::new(grid.columns.len())
                    .interactable(&self.interaction)
                    .width_config(ColumnWidthConfig::Resizable(widths.clone()))
                    .header(headers)
                    .uniform_list(
                        "database-rows",
                        grid.rows.len(),
                        cx.processor(move |_, range: Range<usize>, _, _| {
                            range
                                .map(|index| {
                                    rows.rows[index]
                                        .iter()
                                        .map(|cell| match cell {
                                            Some(text) => Label::new(text.replace('\n', "⏎"))
                                                .single_line()
                                                .into_any_element(),
                                            None => Label::new("NULL")
                                                .color(Color::Disabled)
                                                .into_any_element(),
                                        })
                                        .collect::<Vec<AnyElement>>()
                                })
                                .collect()
                        }),
                    )
                    .into_any_element()
            }
            _ => div().into_any_element(),
        };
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
                    .child(Label::new(self.title.clone()).size(LabelSize::Small))
                    .child(Label::new(status).size(LabelSize::Small).color(Color::Muted)),
            )
            .child(div().flex_1().min_h_0().w_full().child(body))
    }
}

impl EventEmitter<()> for ResultsView {}

impl Focusable for ResultsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Item for ResultsView {
    type Event = ();

    fn tab_content_text(&self, _: usize, _: &App) -> SharedString {
        "Results".into()
    }

    fn tab_icon(&self, _: &Window, _: &App) -> Option<Icon> {
        Some(Icon::new(IconName::Server))
    }
}
