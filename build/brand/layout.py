"""Step 3: the semi-colon layout, patched into Zed. Called by apply.py with its edit helpers."""
import re
from pathlib import Path


def apply(edit, read, write):
    tab_bar_position(edit)
    tool_strip(edit)
    terminal_header(edit)
    top_bar(edit)
    motion(edit, read, write)
    panel_defaults(read, write)


def tab_bar_position(edit):
    """`"tab_bar": { "position": "top" | "bottom" }`, also on the tab's right-click menu."""
    content = "crates/settings_content/src/workspace.rs"
    struct = ("#[with_fallible_options]\n#[derive(Clone, Default, Serialize, Deserialize, JsonSchema, "
              "MergeFrom, Debug, PartialEq)]\npub struct TabBarSettingsContent {\n")
    edit(content, struct,
         "#[derive(Clone, Copy, Default, Serialize, Deserialize, JsonSchema, MergeFrom, Debug, PartialEq, Eq)]\n"
         "#[serde(rename_all = \"snake_case\")]\n"
         "pub enum TabBarPosition {\n    #[default]\n    Top,\n    Bottom,\n}\n\n"
         + struct +
         "    /// Where the file tabs sit: \"top\" or \"bottom\".\n    ///\n    /// Default: top\n"
         "    pub position: Option<TabBarPosition>,\n")
    edit("crates/settings/src/vscode_import.rs",
         "skip_default(TabBarSettingsContent {\n", "skip_default(TabBarSettingsContent {\n            position: None,\n")

    settings = "crates/workspace/src/workspace_settings.rs"
    edit(settings, "pub struct TabBarSettings {\n",
         "pub struct TabBarSettings {\n    pub position: settings::TabBarPosition,\n")
    edit(settings, "        TabBarSettings {\n            show: tab_bar.show.unwrap(),\n",
         "        TabBarSettings {\n            position: tab_bar.position.unwrap_or_default(),\n"
         "            show: tab_bar.show.unwrap(),\n")
    edit("assets/settings/default.json", '"tab_bar": {\n',
         '"tab_bar": {\n    // Where the file tabs sit: "top" or "bottom".\n    "position": "top",\n')

    pane = "crates/workspace/src/pane.rs"
    edit(pane,
         "            .when(self.active_item().is_some() && display_tab_bar, |pane| {\n"
         "                pane.child((self.render_tab_bar.clone())(self, window, cx))\n"
         "            })\n",
         "            .when(\n"
         "                self.active_item().is_some()\n"
         "                    && display_tab_bar\n"
         "                    && TabBarSettings::get_global(cx).position == settings::TabBarPosition::Top,\n"
         "                |pane| pane.child((self.render_tab_bar.clone())(self, window, cx)),\n"
         "            )\n")
    # at the bottom: the same bar, added after the content, with a hairline above it
    edit(pane,
         "            .on_mouse_down(\n                MouseButton::Navigate(NavigationDirection::Back),\n",
         "            .when(\n"
         "                self.active_item().is_some()\n"
         "                    && display_tab_bar\n"
         "                    && TabBarSettings::get_global(cx).position == settings::TabBarPosition::Bottom,\n"
         "                |pane| {\n"
         "                    let tab_bar = (self.render_tab_bar.clone())(self, window, cx);\n"
         "                    pane.child(\n"
         "                        div()\n"
         "                            .border_t_1()\n"
         "                            .border_color(cx.theme().colors().border)\n"
         "                            .child(tab_bar),\n"
         "                    )\n"
         "                },\n"
         "            )\n"
         "            .on_mouse_down(\n                MouseButton::Navigate(NavigationDirection::Back),\n")
    edit(pane,
         "                        if let Some(entry) = single_entry_to_resolve {\n",
         "                        {\n"
         "                            use settings::TabBarPosition::{Bottom, Top};\n"
         "                            let (label, next) = match TabBarSettings::get_global(cx).position {\n"
         "                                Top => (\"Move Tab Bar to Bottom\", Bottom),\n"
         "                                Bottom => (\"Move Tab Bar to Top\", Top),\n"
         "                            };\n"
         "                            menu = menu.separator().entry(label, None, move |_, cx| {\n"
         "                                let fs = <dyn fs::Fs>::global(cx);\n"
         "                                settings::update_settings_file(fs, cx, move |content, _| {\n"
         "                                    content.tab_bar.get_or_insert_default().position = Some(next);\n"
         "                                });\n"
         "                            });\n"
         "                        }\n\n"
         "                        if let Some(entry) = single_entry_to_resolve {\n")


def tool_strip(edit):
    """A slim strip on the left holds the panel buttons: files and git on top, terminal and debug below."""
    dock = "crates/workspace/src/dock.rs"
    edit(dock, "pub struct PanelButtons {\n", "pub struct PanelButtons {\n    vertical: bool,\n")
    edit(dock,
         "        Self {\n            dock,\n            _settings_subscription: settings_subscription,\n",
         "        Self {\n            vertical: false,\n            dock,\n"
         "            _settings_subscription: settings_subscription,\n")
    edit(dock, "impl Render for PanelButtons {\n",
         "impl PanelButtons {\n"
         "    /// Stack the buttons, for the tool strip.\n"
         "    pub fn vertical(mut self) -> Self {\n"
         "        self.vertical = true;\n"
         "        self\n"
         "    }\n"
         "}\n\n"
         "impl Render for PanelButtons {\n")
    edit(dock, "        let dock_entity = self.dock.clone();\n        let workspace = dock.workspace.clone();\n",
         "        let (menu_anchor, menu_attach) = if self.vertical {\n"
         "            (Anchor::TopLeft, Anchor::TopRight)\n"
         "        } else {\n"
         "            (menu_anchor, menu_attach)\n"
         "        };\n\n"
         "        let dock_entity = self.dock.clone();\n        let workspace = dock.workspace.clone();\n")
    edit(dock,
         "        h_flex()\n            .gap_1()\n            .when(\n                has_buttons\n",
         "        if self.vertical {\n"
         "            return ui::v_flex()\n"
         "                .gap_1()\n"
         "                .items_center()\n"
         "                .children(buttons)\n"
         "                .into_any_element();\n"
         "        }\n\n"
         "        h_flex()\n            .gap_1()\n            .when(\n                has_buttons\n")
    edit(dock,
         "            .when(has_buttons && dock.position == DockPosition::Left, |this| {\n"
         "                this.child(Divider::vertical().color(DividerColor::Border))\n"
         "            })\n",
         "            .when(has_buttons && dock.position == DockPosition::Left, |this| {\n"
         "                this.child(Divider::vertical().color(DividerColor::Border))\n"
         "            })\n"
         "            .into_any_element()\n")

    ws = "crates/workspace/src/workspace.rs"
    for side in ("left", "bottom"):
        edit(ws, f"cx.new(|cx| PanelButtons::new({side}_dock.clone(), cx));",
             f"cx.new(|cx| PanelButtons::new({side}_dock.clone(), cx).vertical());")
    edit(ws, "            status_bar.add_left_item(left_dock_buttons, window, cx);\n", "")
    edit(ws, "            status_bar.add_right_item(bottom_dock_buttons, window, cx);\n", "")
    edit(ws, "    status_bar: Entity<StatusBar>,\n",
         "    status_bar: Entity<StatusBar>,\n    strip_buttons: (Entity<PanelButtons>, Entity<PanelButtons>),\n")
    edit(ws, "            status_bar,\n",
         "            status_bar,\n            strip_buttons: (left_dock_buttons, bottom_dock_buttons),\n")

    # put the strip beside the workspace area
    edit(ws,
         "                    .child(\n"
         "                        div()\n"
         "                            .id(\"workspace\")\n",
         "                    .child(\n"
         "                        div().flex().flex_row().flex_1().w_full().overflow_hidden()\n"
         "                            .child(self.render_tool_strip(cx))\n"
         "                            .child(\n"
         "                        div()\n"
         "                            .id(\"workspace\")\n"
         "                            .min_w_0()\n")
    edit(ws,
         "                            .children(self.render_notifications(window, cx)),\n"
         "                    )\n",
         "                            .children(self.render_notifications(window, cx)),\n"
         "                    ))\n")
    edit(ws, "impl Render for Workspace {\n",
         "impl Workspace {\n"
         "    fn render_tool_strip(&self, cx: &App) -> impl IntoElement + use<> {\n"
         "        use ui::{ButtonCommon as _, Clickable as _};\n"
         "        let (top, bottom) = self.strip_buttons.clone();\n"
         "        let button = |id: &'static str, icon, label: &'static str, action: &'static str| {\n"
         "            ui::IconButton::new(id, icon)\n"
         "                .icon_size(ui::IconSize::Small)\n"
         "                .tooltip(ui::Tooltip::text(label))\n"
         "                .on_click(move |_, window, cx| {\n"
         "                    if let Some(action) = cx.build_action(action, None).log_err() {\n"
         "                        window.dispatch_action(action, cx);\n"
         "                    }\n"
         "                })\n"
         "        };\n"
         "        ui::v_flex()\n"
         "            .flex_none()\n"
         "            .h_full()\n"
         "            .w(px(32.))\n"
         "            .py_1()\n"
         "            .gap_1()\n"
         "            .items_center()\n"
         "            .bg(cx.theme().colors().panel_background)\n"
         "            .border_t_1()\n"
         "            .border_b_1()\n"
         "            .border_r_1()\n"
         "            .border_color(cx.theme().colors().border)\n"
         "            .child(top)\n"
         "            .child(button(\"strip-search\", ui::IconName::MagnifyingGlass, \"Search in Project\", \"pane::DeploySearch\"))\n"
         "            .child(div().flex_1())\n"
         "            .child(bottom)\n"
         "            .child(button(\"strip-problems\", ui::IconName::Warning, \"Problems\", \"diagnostics::Deploy\"))\n"
         "    }\n"
         "}\n\n"
         "impl Render for Workspace {\n")


def terminal_header(edit):
    """A quiet header: title, plain-text tabs with an accent underline, tools on hover. Always on top."""
    pane = "crates/workspace/src/pane.rs"
    edit(pane, "    show_tab_bar_buttons: bool,\n    max_tabs",
         "    show_tab_bar_buttons: bool,\n    terminal_header: bool,\n    max_tabs")
    edit(pane, "            show_tab_bar_buttons: TabBarSettings::get_global(cx).show_tab_bar_buttons,\n",
         "            terminal_header: false,\n"
         "            show_tab_bar_buttons: TabBarSettings::get_global(cx).show_tab_bar_buttons,\n")
    edit(pane, "    pub fn set_render_tab_bar<F>(",
         "    /// Style this pane's tab bar as the terminal header.\n"
         "    pub fn set_terminal_header(&mut self) {\n"
         "        self.terminal_header = true;\n"
         "    }\n\n"
         "    pub fn set_render_tab_bar<F>(")
    edit(pane, "&& TabBarSettings::get_global(cx).position == settings::TabBarPosition::Top,",
         "&& (self.terminal_header\n"
         "                        || TabBarSettings::get_global(cx).position == settings::TabBarPosition::Top),")
    edit(pane, "&& TabBarSettings::get_global(cx).position == settings::TabBarPosition::Bottom,",
         "&& !self.terminal_header\n"
         "                    && TabBarSettings::get_global(cx).position == settings::TabBarPosition::Bottom,")
    edit(pane, "                        {\n                            use settings::TabBarPosition::{Bottom, Top};\n",
         "                        if !pane.read(cx).terminal_header {\n"
         "                            use settings::TabBarPosition::{Bottom, Top};\n")
    edit(pane, "        let tab = Tab::new(ix)\n", "        let tab = Tab::new(ix)\n            .plain(self.terminal_header)\n")

    tab = "crates/ui/src/components/tab.rs"
    edit(tab, "pub struct Tab {\n", "pub struct Tab {\n    plain: bool,\n")
    edit(tab, "        Self {\n            div: div()", "        Self {\n            plain: false,\n            div: div()")
    edit(tab, "    pub fn position(mut self, position: TabPosition) -> Self {\n",
         "    /// Text only, with an accent underline when selected.\n"
         "    pub fn plain(mut self, plain: bool) -> Self {\n"
         "        self.plain = plain;\n"
         "        self\n"
         "    }\n\n"
         "    pub fn position(mut self, position: TabPosition) -> Self {\n")
    edit(tab,
         "        self.div\n            .h(Tab::container_height(cx))\n            .bg(tab_bg)\n",
         "        if self.plain {\n"
         "            let accent = cx.theme().colors().text_accent;\n"
         "            return self\n"
         "                .div\n"
         "                .h(Tab::container_height(cx))\n"
         "                .relative()\n"
         "                .border_b_1()\n"
         "                .border_color(cx.theme().colors().border)\n"
         "                .cursor_pointer()\n"
         "                .child(\n"
         "                    h_flex()\n"
         "                        .group(\"\")\n"
         "                        .relative()\n"
         "                        .h(Tab::content_height(cx))\n"
         "                        .px(DynamicSpacing::Base04.px(cx))\n"
         "                        .gap(DynamicSpacing::Base04.rems(cx))\n"
         "                        .text_color(text_color)\n"
         "                        .child(start_slot)\n"
         "                        .children(self.children)\n"
         "                        .child(end_slot),\n"
         "                )\n"
         "                .when(self.selected, |this| {\n"
         "                    this.child(\n"
         "                        gpui::div()\n"
         "                            .absolute()\n"
         "                            .bottom_0()\n"
         "                            .left_2()\n"
         "                            .right_2()\n"
         "                            .h(gpui::px(2.))\n"
         "                            .bg(accent),\n"
         "                    )\n"
         "                });\n"
         "        }\n\n"
         "        self.div\n            .h(Tab::container_height(cx))\n            .bg(tab_bg)\n")

    panel = "crates/terminal_view/src/terminal_panel.rs"
    edit(panel, "        terminal_pane.update(cx, |pane, cx| {\n            pane.set_render_tab_bar_buttons(",
         "        terminal_pane.update(cx, |pane, cx| {\n            pane.set_terminal_header();\n"
         "            pane.set_render_tab_bar_buttons(")
    edit(panel,
         "                if !pane.has_focus(window, cx)\n"
         "                    && !pane.context_menu_focused(window, cx)\n"
         "                    && !has_focused_rename_editor\n"
         "                {\n"
         "                    return (None, None);\n"
         "                }\n",
         "                let title = ui::h_flex()\n"
         "                    .px_2()\n"
         "                    .child(\n"
         "                        ui::Label::new(\"TERMINAL\")\n"
         "                            .size(ui::LabelSize::XSmall)\n"
         "                            .color(ui::Color::Muted),\n"
         "                    )\n"
         "                    .into_any_element();\n"
         "                let split_open = pane.split_item_context_menu_handle.is_deployed();\n")
    # + opens a terminal at once; the old menu moves behind a chevron; the rest shows on hover
    edit(panel,
         "                    .child(\n"
         "                        PopoverMenu::new(\"terminal-tab-bar-popover-menu\")\n",
         "                    .child(\n"
         "                        IconButton::new(\"new-terminal\", IconName::Plus)\n"
         "                            .icon_size(IconSize::Small)\n"
         "                            .tooltip(Tooltip::text(\"New Terminal\"))\n"
         "                            .on_click(|_, window, cx| {\n"
         "                                window.dispatch_action(workspace::NewTerminal::default().boxed_clone(), cx)\n"
         "                            }),\n"
         "                    )\n"
         "                    .child(\n"
         "                        PopoverMenu::new(\"terminal-tab-bar-popover-menu\")\n")
    edit(panel, 'IconButton::new("plus", IconName::Plus).icon_size(IconSize::Small),',
         'IconButton::new("plus", IconName::ChevronDown).icon_size(IconSize::Small),')
    edit(panel,
         "                    .when(assistant_enabled, |this| {\n",
         "                    .child(ui::h_flex()\n"
         "                    .gap(DynamicSpacing::Base02.rems(cx))\n"
         "                    .when(!split_open, |this| {\n"
         "                        this.invisible().group_hover(\"tab_bar\", |style| style.visible())\n"
         "                    })\n"
         "                    .when(assistant_enabled, |this| {\n")
    edit(panel,
         "                                    cx,\n"
         "                                )\n"
         "                            })\n"
         "                    })\n"
         "                    .into_any_element()\n"
         "                    .into();\n"
         "                (None, right_children)\n",
         "                                    cx,\n"
         "                                )\n"
         "                            })\n"
         "                    })\n"
         "                    .child(\n"
         "                        IconButton::new(\"hide-terminal\", IconName::Dash)\n"
         "                            .icon_size(IconSize::Small)\n"
         "                            .tooltip(Tooltip::text(\"Hide Terminal\"))\n"
         "                            .on_click(|_, window, cx| {\n"
         "                                if let Ok(action) = cx.build_action(\"terminal_panel::Toggle\", None) {\n"
         "                                    window.dispatch_action(action, cx);\n"
         "                                }\n"
         "                            }),\n"
         "                    ))\n"
         "                    .into_any_element()\n"
         "                    .into();\n"
         "                (Some(title), right_children)\n")

    view = "crates/terminal_view/src/terminal_view.rs"
    edit(view,
         "            .child(\n"
         "                h_flex()\n"
         "                    .group(\"term-tab-icon\")\n"
         "                    .child(\n",
         "            // plain shells are text only; tasks keep their running / passed / failed icon\n"
         "            .when(terminal.task().is_some(), |this| this.child(\n"
         "                h_flex()\n"
         "                    .group(\"term-tab-icon\")\n"
         "                    .child(\n")
    edit(view,
         "                                .child(rerun_button),\n"
         "                        )\n"
         "                    }),\n"
         "            )\n",
         "                                .child(rerun_button),\n"
         "                        )\n"
         "                    }),\n"
         "            ))\n")


def top_bar(edit):
    """A green play button that opens the run list. The full run / debug bar is v0.2."""
    bar = "crates/title_bar/src/title_bar.rs"
    edit(bar, "                .child(self.render_call_controls(window, cx))\n",
         "                .child(\n"
         "                    ui::IconButton::new(\"semi-colon-run\", ui::IconName::PlayFilled)\n"
         "                        .icon_size(ui::IconSize::Small)\n"
         "                        .icon_color(ui::Color::Success)\n"
         "                        .tooltip(ui::Tooltip::text(\"Run…\"))\n"
         "                        .on_click(|_, window, cx| {\n"
         "                            window.dispatch_action(Box::new(zed_actions::Spawn::modal()), cx)\n"
         "                        }),\n"
         "                )\n"
         "                .child(self.render_call_controls(window, cx))\n")


def motion(edit, read, write):
    """Short, event-driven animations (brand/pulse.rs) and the built-in caret glide."""
    write("crates/workspace/src/pulse.rs", (Path(__file__).parent / "pulse.rs").read_text())
    ws = "crates/workspace/src/workspace.rs"
    edit(ws, "pub mod pane_group;\n", "pub mod pane_group;\npub mod pulse;\n")
    # the semicolon sits where the left panel buttons used to be
    edit(ws, "            let mut status_bar = StatusBar::new(&center_pane, multi_workspace.clone(), window, cx);\n",
         "            let mut status_bar = StatusBar::new(&center_pane, multi_workspace.clone(), window, cx);\n"
         "            status_bar.add_left_item(cx.new(pulse::SaveMark::new), window, cx);\n")
    edit(ws,
         "                            .children(self.render_notifications(window, cx)),\n"
         "                    ))\n",
         "                            .children(self.render_notifications(window, cx)),\n"
         "                    )\n"
         "                            .child(crate::pulse::toolbar_lines(cx)))\n")

    # a trace along a pane's top edge when it takes focus
    pane = "crates/workspace/src/pane.rs"
    edit(pane, "    terminal_header: bool,\n    max_tabs", "    terminal_header: bool,\n    focus_count: u64,\n    max_tabs")
    edit(pane, "            terminal_header: false,\n", "            terminal_header: false,\n            focus_count: 0,\n")
    edit(pane, "        if !self.was_focused {\n            self.was_focused = true;\n",
         "        if !self.was_focused {\n            self.was_focused = true;\n            self.focus_count += 1;\n")
    edit(pane,
         "            .on_mouse_down(\n                MouseButton::Navigate(NavigationDirection::Back),\n",
         "            .when(self.was_focused, |pane| {\n"
         "                pane.child(crate::pulse::focus_trace(\n"
         "                    self.focus_count,\n"
         "                    cx.theme().colors().text_accent,\n"
         "                ))\n"
         "            })\n"
         "            .on_mouse_down(\n                MouseButton::Navigate(NavigationDirection::Back),\n")

    # a file's icon echoes when its tab opens or the file is saved
    edit(pane, "let icon = self.tab_icon_element(item, is_active, window, cx);",
         "let icon = self.tab_icon_element(item, is_active, window, cx).and_then(|icon| {\n"
         "            let ghost = item.tab_icon(window, cx)?.size(IconSize::Small).into_any_element();\n"
         "            Some(crate::pulse::echo(item.item_id(), ghost, icon, cx))\n"
         "        });")

    # saving splits the semicolon
    edit("crates/editor/src/items.rs",
         "        // Add meta data tracking # of auto saves\n",
         "        let editor = cx.entity_id();\n"
         "        cx.default_global::<workspace::pulse::SaveCount>().record(editor);\n"
         "        // Add meta data tracking # of auto saves\n")

    # the scan line follows running tasks
    view = "crates/terminal_view/src/terminal_view.rs"
    edit(view, "fn subscribe_for_terminal_events(",
         "/// Tell the window whether this terminal has a task running, for the scan line.\n"
         "fn watch_task(terminal: &Entity<Terminal>, cx: &mut Context<TerminalView>) {\n"
         "    fn report(terminal: &Entity<Terminal>, cx: &mut App) {\n"
         "        let running = terminal\n"
         "            .read(cx)\n"
         "            .task()\n"
         "            .is_some_and(|task| task.status == TaskStatus::Running);\n"
         "        workspace::pulse::set_running(terminal.entity_id(), running, cx);\n"
         "    }\n"
         "    let id = terminal.entity_id();\n"
         "    report(terminal, cx);\n"
         "    cx.observe(terminal, |_, terminal, cx| report(&terminal, cx)).detach();\n"
         "    cx.subscribe(terminal, |_, terminal, _, cx| report(&terminal, cx)).detach();\n"
         "    cx.observe_release(terminal, move |_, _, cx| workspace::pulse::set_running(id, false, cx))\n"
         "        .detach();\n"
         "}\n\n"
         "fn subscribe_for_terminal_events(")
    text = read(view)
    start = text.index("fn subscribe_for_terminal_events(")
    body = text.index("{\n", text.index(") -> Vec<Subscription>", start)) + 2
    write(view, text[:body] + "    watch_task(terminal, cx);\n" + text[body:])

    edit("assets/settings/default.json",
         '"cursor_animation": {\n    // Whether cursor movement animation is enabled.\n    "enabled": false,',
         '"cursor_animation": {\n    // Whether cursor movement animation is enabled.\n    "enabled": true,')


def panel_defaults(read, write):
    """Files and git live on the left; Zed's sign-in-only collaboration button is hidden."""
    path = "assets/settings/default.json"

    def inside(block, key, value):
        text = read(path)
        start = text.index(f'\n  "{block}": {{')
        end = text.index("\n  },", start)
        body, n = re.subn(rf'\n    "{key}": [^,\n]+', f'\n    "{key}": {value}', text[start:end])
        assert n == 1, f"{block}.{key}: found {n}"
        write(path, text[:start] + body + text[end:])

    inside("git_panel", "dock", '"left"')
    inside("outline_panel", "dock", '"left"')
    inside("collaboration_panel", "button", "false")
    inside("search", "button", "false")
    inside("tabs", "file_icons", "true")
    inside("agent", "button", "false")
    inside("title_bar", "show_user_menu", "false")
