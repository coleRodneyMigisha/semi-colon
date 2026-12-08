//! A side panel of saved database connections: browse tables and run queries.
//! Passwords are kept in the system keychain, never in the settings file.

mod db;
mod results;

use std::{collections::HashMap, path::PathBuf};

use anyhow::{Context as _, Result};
use editor::Editor;
use gpui::{
    Action, App, AsyncWindowContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels,
    SharedString, Task, WeakEntity, Window, actions,
};
use gpui_tokio::Tokio;
use language::Point;
use serde::{Deserialize, Serialize};
use ui::{Tooltip, prelude::*};
use ui_input::InputField;
use util::ResultExt as _;
use workspace::{
    Workspace,
    dock::{DockPosition, Panel, PanelEvent},
};

const ROW_LIMIT: usize = 1000;

actions!(
    database_panel,
    [
        /// Shows or hides the database panel.
        ToggleFocus,
        /// Runs the selected SQL, or the statement under the cursor.
        RunQuery,
    ]
);

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &ToggleFocus, window, cx| {
            workspace.toggle_panel_focus::<DatabasePanel>(window, cx);
        });
        workspace.register_action(|workspace, _: &RunQuery, window, cx| {
            run_from_editor(workspace, window, cx);
        });
    })
    .detach();
}

#[derive(Serialize, Deserialize, Clone)]
struct Connection {
    name: String,
    /// without the password
    url: String,
    read_only: bool,
    #[serde(default)]
    has_password: bool,
}

enum Tables {
    Loading,
    Loaded(Vec<String>),
    Failed(String),
}

struct Form {
    name: Entity<InputField>,
    url: Entity<InputField>,
    read_only: bool,
    error: Option<String>,
}

pub struct DatabasePanel {
    workspace: WeakEntity<Workspace>,
    focus_handle: FocusHandle,
    position: DockPosition,
    connections: Vec<Connection>,
    /// passwords typed or read this session
    passwords: HashMap<String, String>,
    expanded: HashMap<String, Tables>,
    selected: Option<String>,
    form: Option<Form>,
    notice: Option<String>,
}

fn store_path() -> PathBuf {
    paths::config_dir().join("databases.json")
}

fn keychain_key(name: &str) -> String {
    format!("semi-colon-database://{name}")
}

/// Turns what was typed into a connection URL and, separately, its password.
fn parse(input: &str) -> Result<(String, Option<String>)> {
    let input = input.trim();
    if !input.contains("://") {
        let path = match input.strip_prefix("~/") {
            Some(rest) => paths::home_dir().join(rest),
            None => PathBuf::from(input),
        };
        anyhow::ensure!(path.is_file(), "no such SQLite file: {}", path.display());
        return Ok((format!("sqlite://{}", path.display()), None));
    }
    db::kind(input)?;
    if input.starts_with("sqlite:") {
        return Ok((input.to_string(), None));
    }
    let mut url = url::Url::parse(input).context("that is not a valid connection URL")?;
    let password = url.password().map(str::to_string);
    if password.is_some() {
        url.set_password(None).ok();
    }
    Ok((url.to_string(), password))
}

impl DatabasePanel {
    pub async fn load(
        workspace: WeakEntity<Workspace>,
        mut cx: AsyncWindowContext,
    ) -> Result<Entity<Self>> {
        workspace.update_in(&mut cx, |workspace, _, cx| {
            let handle = workspace.weak_handle();
            cx.new(|cx| {
                let connections = std::fs::read(store_path())
                    .ok()
                    .and_then(|data| serde_json::from_slice(&data).log_err())
                    .unwrap_or_default();
                Self {
                    workspace: handle,
                    focus_handle: cx.focus_handle(),
                    position: DockPosition::Left,
                    connections,
                    passwords: HashMap::new(),
                    expanded: HashMap::new(),
                    selected: None,
                    form: None,
                    notice: None,
                }
            })
        })
    }

    fn persist(&self) {
        serde_json::to_vec_pretty(&self.connections)
            .ok()
            .and_then(|data| std::fs::write(store_path(), data).log_err());
    }

    /// The URL to connect with, fetching the password from the keychain if needed.
    fn full_url(&self, connection: &Connection, cx: &mut Context<Self>) -> Task<Result<String>> {
        let url = connection.url.clone();
        let with = |url: &str, password: &str| -> Result<String> {
            let mut url = url::Url::parse(url)?;
            url.set_password(Some(password)).ok();
            Ok(url.to_string())
        };
        if let Some(password) = self.passwords.get(&connection.name) {
            return Task::ready(with(&url, password));
        }
        if !connection.has_password {
            return Task::ready(Ok(url));
        }
        let read = cx.read_credentials(&keychain_key(&connection.name));
        cx.background_spawn(async move {
            let (_, password) = read
                .await?
                .context("the password is not in the keychain: remove and add the connection")?;
            with(&url, &String::from_utf8(password)?)
        })
    }

    fn run_sql(
        &mut self,
        name: &str,
        title: String,
        sql: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(connection) = self.connections.iter().find(|c| c.name == name).cloned() else {
            return;
        };
        let url = self.full_url(&connection, cx);
        let query = cx.spawn(async move |_, cx| {
            let url = url.await?;
            cx.update(|cx| {
                Tokio::spawn_result(cx, db::query(url, connection.read_only, sql, ROW_LIMIT))
            })
            .await
        });
        let workspace = self.workspace.clone();
        // the workspace may be updating us right now, so open the tab afterwards
        window.defer(cx, move |window, cx| {
            workspace
                .update(cx, |workspace, cx| {
                    results::show(workspace, title, query, window, cx)
                })
                .log_err();
        });
    }

    fn toggle(&mut self, name: String, cx: &mut Context<Self>) {
        self.selected = Some(name.clone());
        if self.expanded.remove(&name).is_none() {
            self.load_tables(name, cx);
        }
        cx.notify();
    }

    fn load_tables(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(connection) = self.connections.iter().find(|c| c.name == name) else {
            return;
        };
        let url = self.full_url(&connection.clone(), cx);
        self.expanded.insert(name.clone(), Tables::Loading);
        cx.spawn(async move |this, cx| {
            let tables = async {
                let url = url.await?;
                cx.update(|cx| Tokio::spawn_result(cx, db::tables(url))).await
            }
            .await;
            this.update(cx, |this, cx| {
                // closed again while loading
                if let Some(entry) = this.expanded.get_mut(&name) {
                    *entry = match tables {
                        Ok(tables) => Tables::Loaded(tables),
                        Err(error) => Tables::Failed(format!("{error:#}")),
                    };
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = cx.new(|cx| InputField::new(window, cx, "Name (optional)"));
        let url = cx.new(|cx| InputField::new(window, cx, "postgres://user:password@host/database"));
        window.focus(&url.focus_handle(cx), cx);
        self.form = Some(Form {
            name,
            url,
            read_only: true,
            error: None,
        });
        cx.notify();
    }

    fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.form.as_mut() else {
            return;
        };
        let typed = form.url.read(cx).text(cx);
        let (url, password) = match parse(&typed) {
            Ok(parsed) => parsed,
            Err(error) => {
                form.error = Some(error.to_string());
                cx.notify();
                return;
            }
        };
        let mut name = form.name.read(cx).text(cx).trim().to_string();
        if name.is_empty() {
            let last = url.trim_end_matches('/').rsplit('/').next();
            name = last.unwrap_or("database").to_string();
        }
        if self.connections.iter().any(|c| c.name == name) {
            form.error = Some(format!("there is already a connection called {name}"));
            cx.notify();
            return;
        }
        let read_only = form.read_only;
        self.form = None;
        self.notice = None;
        if let Some(password) = &password {
            self.passwords.insert(name.clone(), password.clone());
            let user = url::Url::parse(&url)
                .map(|url| url.username().to_string())
                .unwrap_or_default();
            let write = cx.write_credentials(&keychain_key(&name), &user, password.as_bytes());
            cx.spawn(async move |this, cx| {
                if write.await.is_err() {
                    this.update(cx, |this, cx| {
                        this.notice = Some(
                            "No system keychain: the password is kept only until you quit."
                                .to_string(),
                        );
                        cx.notify();
                    })
                    .ok();
                }
            })
            .detach();
        }
        self.connections.push(Connection {
            name: name.clone(),
            url,
            read_only,
            has_password: password.is_some(),
        });
        self.persist();
        self.toggle(name, cx);
    }

    fn remove(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(connection) = self.connections.iter().find(|c| c.name == name)
            && connection.has_password
        {
            cx.delete_credentials(&keychain_key(name))
                .detach_and_log_err(cx);
        }
        self.connections.retain(|c| c.name != name);
        self.expanded.remove(name);
        self.passwords.remove(name);
        if self.selected.as_deref() == Some(name) {
            self.selected = None;
        }
        self.persist();
        cx.notify();
    }

    fn render_form(&self, form: &Form, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .on_action(cx.listener(|this, _: &menu::Confirm, _, cx| this.save_form(cx)))
            .on_action(cx.listener(|this, _: &menu::Cancel, _, cx| {
                this.form = None;
                cx.notify();
            }))
            .p_2()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().colors().border)
            .child(form.name.clone())
            .child(form.url.clone())
            .child(
                Label::new("Or the path of an SQLite file.")
                    .size(LabelSize::XSmall)
                    .color(Color::Muted),
            )
            .child(
                Button::new(
                    "db-read-only",
                    if form.read_only {
                        "☑ Read-only"
                    } else {
                        "☐ Read-only"
                    },
                )
                .label_size(LabelSize::Small)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(form) = this.form.as_mut() {
                        form.read_only = !form.read_only;
                        cx.notify();
                    }
                })),
            )
            .children(form.error.clone().map(|error| {
                Label::new(error)
                    .size(LabelSize::Small)
                    .color(Color::Error)
            }))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("db-save", "Save")
                            .color(Color::Accent)
                            .on_click(cx.listener(|this, _, _, cx| this.save_form(cx))),
                    )
                    .child(
                        Button::new("db-cancel", "Cancel")
                            .color(Color::Muted)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.form = None;
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_row(&self, id: SharedString, indent: bool, cx: &App) -> gpui::Stateful<Div> {
        h_flex()
            .id(id)
            .w_full()
            .h(px(24.))
            .flex_none()
            .gap_1()
            .pl(if indent { px(28.) } else { px(8.) })
            .pr_2()
            .cursor_pointer()
            .hover(|row| row.bg(cx.theme().colors().element_hover))
    }

    fn render_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut rows: Vec<AnyElement> = Vec::new();
        for connection in &self.connections {
            let name = connection.name.clone();
            let open = self.expanded.get(&name);
            let (toggle, delete) = (name.clone(), name.clone());
            let selected = self.selected.as_deref() == Some(name.as_str());
            rows.push(
                self.render_row(format!("db:{name}").into(), false, cx)
                    .group("database")
                    .child(
                        Icon::new(if open.is_some() {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                    )
                    .child(
                        Label::new(name.clone())
                            .single_line()
                            .color(if selected {
                                Color::Accent
                            } else {
                                Color::Default
                            }),
                    )
                    .when(connection.read_only, |row| {
                        row.child(
                            Label::new("read-only")
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        div().visible_on_hover("database").child(
                            IconButton::new(
                                SharedString::from(format!("db-remove:{name}")),
                                IconName::Trash,
                            )
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text("Remove connection"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.remove(&delete, cx);
                            })),
                        ),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(toggle.clone(), cx)))
                    .into_any_element(),
            );
            let note = |text: String, color: Color| {
                div()
                    .pl(px(28.))
                    .pr_2()
                    .child(Label::new(text).size(LabelSize::Small).color(color))
                    .into_any_element()
            };
            match open {
                None => {}
                Some(Tables::Loading) => rows.push(note("Connecting…".into(), Color::Muted)),
                Some(Tables::Failed(error)) => rows.push(note(error.clone(), Color::Error)),
                Some(Tables::Loaded(tables)) if tables.is_empty() => {
                    rows.push(note("No tables".into(), Color::Muted))
                }
                Some(Tables::Loaded(tables)) => {
                    let kind = db::kind(&connection.url).ok();
                    for table in tables {
                        let (name, table) = (name.clone(), table.clone());
                        rows.push(
                            self.render_row(format!("table:{name}:{table}").into(), true, cx)
                                .child(
                                    Icon::new(IconName::Table)
                                        .size(IconSize::XSmall)
                                        .color(Color::Muted),
                                )
                                .child(Label::new(table.clone()).single_line())
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    let Some(kind) = kind else {
                                        return;
                                    };
                                    this.selected = Some(name.clone());
                                    let sql = db::preview(kind, &table);
                                    let title = format!("{name} · {table}");
                                    this.run_sql(&name, title, sql, window, cx);
                                    cx.notify();
                                }))
                                .into_any_element(),
                        );
                    }
                }
            }
        }
        v_flex()
            .id("database-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .children(rows)
    }
}

fn run_from_editor(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(editor) = workspace.active_item_as::<Editor>(cx) else {
        return;
    };
    let Some(panel) = workspace.panel::<DatabasePanel>(cx) else {
        return;
    };
    let sql = editor.update(cx, |editor, cx| {
        let snapshot = editor.display_snapshot(cx);
        let selection = editor.selections.newest::<Point>(&snapshot);
        let text = editor.buffer().read(cx).as_singleton()?.read(cx).text();
        let offset = |point: Point| {
            let line_start: usize = text
                .split_inclusive('\n')
                .take(point.row as usize)
                .map(str::len)
                .sum();
            (line_start + point.column as usize).min(text.len())
        };
        let (start, end) = (offset(selection.start), offset(selection.end));
        if start != end {
            return text.get(start..end).map(str::to_string);
        }
        // the statement holding the cursor, or the last one before it
        let statements = db::statements(&text);
        statements
            .iter()
            .find(|range| start <= range.end)
            .or_else(|| statements.last())
            .map(|range| text[range.clone()].trim().to_string())
    });
    let Some(sql) = sql else {
        return;
    };
    let target = panel.read_with(cx, |panel, _| {
        panel
            .selected
            .clone()
            .or_else(|| panel.connections.first().map(|c| c.name.clone()))
    });
    match target {
        Some(name) => panel.update(cx, |panel, cx| {
            let title = name.clone();
            panel.run_sql(&name, title, sql, window, cx);
        }),
        None => {
            workspace.toggle_panel_focus::<DatabasePanel>(window, cx);
        }
    }
}

impl Render for DatabasePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .key_context("DatabasePanel")
            .track_focus(&self.focus_handle)
            .child(
                h_flex()
                    .flex_none()
                    .h(px(28.))
                    .px_2()
                    .border_b_1()
                    .border_color(cx.theme().colors().border)
                    .child(
                        Label::new("DATABASES")
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(div().flex_1())
                    .child(
                        IconButton::new("db-add", IconName::Plus)
                            .icon_size(IconSize::Small)
                            .tooltip(Tooltip::text("Add a connection"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_form(window, cx)),
                            ),
                    ),
            )
            .children(self.form.as_ref().map(|form| self.render_form(form, cx)))
            .children(self.notice.clone().map(|notice| {
                div().p_2().child(
                    Label::new(notice)
                        .size(LabelSize::Small)
                        .color(Color::Warning),
                )
            }))
            .when(self.connections.is_empty() && self.form.is_none(), |panel| {
                panel.child(
                    div().p_2().child(
                        Label::new("No connections yet. Press + to add one.")
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    ),
                )
            })
            .child(self.render_list(cx))
    }
}

impl EventEmitter<PanelEvent> for DatabasePanel {}

impl Focusable for DatabasePanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for DatabasePanel {
    fn persistent_name() -> &'static str {
        "Database Panel"
    }

    fn panel_key() -> &'static str {
        "DatabasePanel"
    }

    fn position(&self, _: &Window, _: &App) -> DockPosition {
        self.position
    }

    fn position_is_valid(&self, position: DockPosition) -> bool {
        matches!(position, DockPosition::Left | DockPosition::Right)
    }

    fn set_position(&mut self, position: DockPosition, _: &mut Window, cx: &mut Context<Self>) {
        self.position = position;
        cx.notify();
    }

    fn default_size(&self, _: &Window, _: &App) -> Pixels {
        px(260.)
    }

    fn icon(&self, _: &Window, _: &App) -> Option<IconName> {
        Some(IconName::Server)
    }

    fn icon_tooltip(&self, _: &Window, _: &App) -> Option<&'static str> {
        Some("Databases")
    }

    fn toggle_action(&self) -> Box<dyn Action> {
        Box::new(ToggleFocus)
    }

    fn activation_priority(&self) -> u32 {
        17
    }
}
