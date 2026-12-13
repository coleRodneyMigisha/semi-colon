"""v0.7: outline variables, folder carets, bash on Windows (and a PowerShell entry), icon size, the debug flag.

Every edit asserts that the text it replaces is there (see apply.py), so a Zed upgrade fails loudly."""
import re
from pathlib import Path

HERE = Path(__file__).parent

OUTLINE = {  # grammar folder -> extra query appended to Zed's outline.scm, so variables show in the outline panel
    "python": """
; variables: module level, class level, and plain assignments inside functions
(module
  (expression_statement
    (assignment
      left: (identifier) @name) @item))

(class_definition
  body: (block
    (expression_statement
      (assignment
        left: (identifier) @name) @item)))

(function_definition
  body: (block
    (expression_statement
      (assignment
        left: (identifier) @name) @item)))
""",
    "rust": """
; local variables
(let_declaration
  "let" @context
  pattern: (identifier) @name) @item

(let_declaration
  "let" @context
  pattern: (mut_pattern
    (identifier) @name)) @item
""",
}
JS_VARIABLES = """
; variables that are not exported: top level and directly inside a function
(program
  (lexical_declaration
    [
      "let"
      "const"
    ] @context
    (variable_declarator
      name: (identifier) @name) @item))

(program
  (variable_declaration
    "var" @context
    (variable_declarator
      name: (identifier) @name) @item))

(statement_block
  (lexical_declaration
    [
      "let"
      "const"
    ] @context
    (variable_declarator
      name: (identifier) @name) @item))

(statement_block
  (variable_declaration
    "var" @context
    (variable_declarator
      name: (identifier) @name) @item))
"""
for grammar in ("javascript", "typescript", "tsx"):
    OUTLINE[grammar] = JS_VARIABLES

FLAG_ICON = ('<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">\n'
             '<path d="M3.5 13.5V2.5" stroke="#DCE0E5" stroke-width="1.4" stroke-linecap="square"/>\n'
             '<path d="M3.5 3H12.5L10 6.5L12.5 10H3.5" stroke="#DCE0E5" stroke-width="1.4" stroke-linejoin="miter"/>\n'
             '<path opacity="0.15" d="M3.5 3H12.5L10 6.5L12.5 10H3.5Z" fill="#DCE0E5"/>\n</svg>\n')


def apply(edit, read, write):
    # ---- variables in the outline panel ----
    for grammar, query in OUTLINE.items():
        path = f"crates/grammars/src/{grammar}/outline.scm"
        write(path, read(path).rstrip("\n") + "\n" + query)

    # ---- carets on folders (the folder icon stays) ----
    defaults = "assets/settings/default.json"
    text = read(defaults)
    start = text.index('"project_panel": {')
    end = text.index("\n  },", start)
    block, n = re.subn(r'"folder_indicator": "icon"', '"folder_indicator": "both"', text[start:end])
    assert n == 1, "project_panel folder_indicator"
    write(defaults, text[:start] + block + text[end:])

    # ---- the debug button is a breakpoint flag, not a bug ----
    write("assets/icons/debug.svg", FLAG_ICON)

    # ---- Windows terminal: bash first (Git Bash), PowerShell from the New menu ----
    edit("crates/terminal/src/terminal.rs",
         "                        Some(ShellParams::new(\n                            util::shell::get_windows_system_shell(),",
         "                        Some(ShellParams::new(\n                            util::shell::get_default_system_shell_preferring_bash(),")
    panel = "crates/terminal_view/src/terminal_panel.rs"
    edit(panel, "        /// Toggles focus on the terminal panel.\n        ToggleFocus\n    ]",
         "        /// Toggles focus on the terminal panel.\n        ToggleFocus,\n"
         "        /// Opens a new Windows PowerShell terminal.\n        NewPowerShellTerminal\n    ]")
    edit(panel, "            workspace.register_action(TerminalPanel::open_terminal);\n",
         """            workspace.register_action(TerminalPanel::open_terminal);
            workspace.register_action(|workspace, _: &NewPowerShellTerminal, window, cx| {
                if !is_enabled_in_workspace(workspace, cx) {
                    return;
                }
                let cwd = default_working_directory(workspace, cx);
                if let Some(panel) = workspace.panel::<TerminalPanel>(cx) {
                    panel.update(cx, |panel, cx| {
                        let task = SpawnInTerminal {
                            id: TaskId("semi-colon-powershell".to_string()),
                            full_label: "PowerShell".to_string(),
                            label: "PowerShell".to_string(),
                            command: Some("powershell.exe".to_string()),
                            command_label: "powershell.exe".to_string(),
                            cwd,
                            use_new_terminal: true,
                            allow_concurrent_runs: true,
                            show_summary: false,
                            show_command: false,
                            show_rerun: false,
                            ..Default::default()
                        };
                        panel
                            .add_terminal_task(task, RevealStrategy::Always, window, cx)
                            .detach_and_log_err(cx);
                    });
                }
            });
""")
    edit(panel, """                                let menu = ContextMenu::build(window, cx, |menu, _, _| {
                                    menu.context(focus_handle.clone())
                                        .action(
                                            "New Terminal",
                                            workspace::NewTerminal::default().boxed_clone(),
                                        )""",
         """                                let menu = ContextMenu::build(window, cx, |menu, _, _| {
                                    let menu = menu.context(focus_handle.clone()).action(
                                        "New Terminal",
                                        workspace::NewTerminal::default().boxed_clone(),
                                    );
                                    let menu = if cfg!(windows) {
                                        menu.action("New PowerShell", NewPowerShellTerminal.boxed_clone())
                                    } else {
                                        menu
                                    };
                                    menu""")

    # ---- icon size: one number scales every icon (default 18 px for what used to be 14) ----
    edit("crates/theme/src/theme.rs", "use std::sync::Arc;\n",
         "use std::sync::Arc;\nuse std::sync::atomic::{AtomicU8, AtomicU32, Ordering};\n\n"
         "static ICON_SCALE: AtomicU32 = AtomicU32::new(0x3f800000); // 1.0\n\n"
         "/// How much bigger than Zed's own sizes icons are drawn (semi-colon's icon size setting).\n"
         "pub fn icon_scale() -> f32 {\n    f32::from_bits(ICON_SCALE.load(Ordering::Relaxed))\n}\n\n"
         "/// Sets the icon scale; called whenever the theme settings load.\n"
         "pub fn set_icon_scale(scale: f32) {\n    ICON_SCALE.store(scale.to_bits(), Ordering::Relaxed);\n}\n\n"
         "static ICON_STYLE: AtomicU8 = AtomicU8::new(0);\n\n"
         "/// The folder of the chosen icon style under images/semi_colon: clay, neo or jetbrains.\n"
         "pub fn icon_style_dir() -> &'static str {\n    match ICON_STYLE.load(Ordering::Relaxed) {\n        1 => \"neo\",\n        2 => \"jetbrains\",\n        _ => \"clay\",\n    }\n}\n\n"
         "/// Chooses the icon style (0 clay, 1 neo, 2 jetbrains); called whenever the theme settings load.\n"
         "pub fn set_icon_style(style: u8) {\n    ICON_STYLE.store(style, Ordering::Relaxed);\n}\n")
    edit("crates/ui/src/components/icon.rs",
         "            IconSize::Indicator => rems_from_px(10_f32),\n            IconSize::XSmall => rems_from_px(12_f32),\n"
         "            IconSize::Small => rems_from_px(14_f32),\n            IconSize::Medium => rems_from_px(16_f32),\n",
         "            IconSize::Indicator => rems_from_px(10_f32 * theme::icon_scale()),\n"
         "            IconSize::XSmall => rems_from_px(12_f32 * theme::icon_scale()),\n"
         "            IconSize::Small => rems_from_px(14_f32 * theme::icon_scale()),\n"
         "            IconSize::Medium => rems_from_px(16_f32 * theme::icon_scale()),\n")
    edit("crates/settings_content/src/theme.rs",
         "    pub accent_color: Option<String>,\n}",
         "    pub accent_color: Option<String>,\n\n"
         "    /// Size of the icons in the file tree, tabs and buttons, in pixels (12 to 28). 18 by default.\n"
         "    pub icon_size: Option<u32>,\n\n"
         "    /// Which set of file icons to draw: \"clay\", \"neo\" or \"jetbrains\".\n"
         "    pub icon_style: Option<IconStyle>,\n}")
    content_path = "crates/settings_content/src/theme.rs"
    write(content_path, read(content_path).rstrip("\n") + """

/// Which set of file icons to draw.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
    MergeFrom,
    PartialEq,
    Eq,
    strum::VariantArray,
    strum::VariantNames,
)]
#[serde(rename_all = "snake_case")]
pub enum IconStyle {
    /// Faceted two-tone clay.
    #[default]
    Clay,
    /// Neon outlines.
    Neo,
    /// Flat colour, like the JetBrains IDEs.
    #[serde(rename = "jetbrains")]
    Jetbrains,
}
""")
    edit("crates/settings/src/vscode_import.rs", "            accent_color: None,\n", "            accent_color: None,\n            icon_size: None,\n            icon_style: None,\n")
    edit("crates/theme_settings/src/settings.rs",
         "        let icon_theme_selection: IconThemeSelection = content.icon_theme.clone().unwrap().into();\n",
         "        let icon_theme_selection: IconThemeSelection = content.icon_theme.clone().unwrap().into();\n"
         "        theme::set_icon_scale(content.icon_size.unwrap_or(18).clamp(12, 28) as f32 / 14.0);\n"
         "        theme::set_icon_style(match content.icon_style.unwrap_or_default() {\n"
         "            settings::IconStyle::Clay => 0,\n            settings::IconStyle::Neo => 1,\n            settings::IconStyle::Jetbrains => 2,\n        });\n")
    edit("crates/settings_ui/src/settings_ui.rs", "        .add_basic_renderer::<settings::FolderIndicator>(render_dropdown)\n",
         "        .add_basic_renderer::<settings::FolderIndicator>(render_dropdown)\n        .add_basic_renderer::<settings::IconStyle>(render_dropdown)\n")

    # ---- Settings > Appearance: accent colour and icon size, first on the page ----
    page = "crates/settings_ui/src/page_data.rs"
    edit(page, "    let items: Box<[SettingsPageItem]> = concat_sections!(\n        theme_section(),\n        buffer_font_section(),",
         """    fn semi_colon_section() -> [SettingsPageItem; 4] {
        [
            SettingsPageItem::SectionHeader("Colour and icons"),
            SettingsPageItem::SettingItem(SettingItem {
                title: "Accent Colour",
                description: "Colour of the cursor, selection and focused borders, as hex, for example #ff6b57. Leave empty to use the theme's own colour.",
                field: Box::new(SettingField {
                    organization_override: None,
                    json_path: Some("accent_color"),
                    pick: |settings_content| settings_content.theme.accent_color.as_ref(),
                    write: |settings_content, value, _| {
                        settings_content.theme.accent_color = value;
                    },
                }),
                metadata: None,
                files: USER,
            }),
            SettingsPageItem::SettingItem(SettingItem {
                title: "Icon Style",
                description: "The look of file and folder icons: Clay (faceted, two-tone), Neo (neon outlines) or JetBrains (flat colour).",
                field: Box::new(SettingField {
                    organization_override: None,
                    json_path: Some("icon_style"),
                    pick: |settings_content| settings_content.theme.icon_style.as_ref(),
                    write: |settings_content, value, _| {
                        settings_content.theme.icon_style = value;
                    },
                }),
                metadata: None,
                files: USER,
            }),
            SettingsPageItem::SettingItem(SettingItem {
                title: "Icon Size",
                description: "Size of icons in the file tree, tabs and buttons, in pixels (12 to 28).",
                field: Box::new(SettingField {
                    organization_override: None,
                    json_path: Some("icon_size"),
                    pick: |settings_content| settings_content.theme.icon_size.as_ref(),
                    write: |settings_content, value, _| {
                        settings_content.theme.icon_size = value;
                    },
                }),
                metadata: None,
                files: USER,
            }),
        ]
    }

    let items: Box<[SettingsPageItem]> = concat_sections!(
        theme_section(),
        semi_colon_section(),
        buffer_font_section(),""")

    # ---- dragging a dock narrow closes it, instead of leaving a sliver that cannot be collapsed ----
    ws = "crates/workspace/src/workspace.rs"
    for side, name, limit in (("left", "left_dock", 80), ("right", "right_dock", 80)):
        edit(ws, f"    fn resize_{side}_dock(&mut self, new_size: Pixels, window: &mut Window, cx: &mut App) {{\n",
             f"    fn resize_{side}_dock(&mut self, new_size: Pixels, window: &mut Window, cx: &mut App) {{\n"
             f"        if new_size < px({limit}.) {{\n"
             f"            self.{name}.update(cx, |dock, cx| dock.set_open(false, window, cx));\n"
             "            return;\n        }\n"
             "        let new_size = new_size.max(px(180.));\n")
    edit(ws, "    fn resize_bottom_dock(&mut self, new_size: Pixels, window: &mut Window, cx: &mut App) {\n",
         "    fn resize_bottom_dock(&mut self, new_size: Pixels, window: &mut Window, cx: &mut App) {\n"
         "        if new_size < px(60.) {\n"
         "            self.bottom_dock.update(cx, |dock, cx| dock.set_open(false, window, cx));\n"
         "            return;\n        }\n"
         "        let new_size = new_size.max(px(120.));\n")
