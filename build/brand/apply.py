"""Turn a clean Zed checkout into semi-colon (step 2: name, logo, icons, theme, defaults, accent).

Run inside the build container:  python3 apply.py /src
Every edit asserts that the text it replaces is there, so a Zed upgrade fails loudly here
instead of silently shipping half a rebrand.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

SRC = Path(sys.argv[1])
HERE = Path(__file__).parent


# Edits start from the pristine file in git and are written only if the result differs from what
# is on disk, so unchanged files keep their timestamps and cargo does not rebuild them.
BUFFER = {}


def read(path):
    if path not in BUFFER:
        BUFFER[path] = subprocess.run(["git", "-C", str(SRC), "show", f"HEAD:{path}"],
                                      check=True, capture_output=True).stdout.decode()
    return BUFFER[path]


def write(path, content):
    BUFFER[path] = content


def put(target, data):
    target.parent.mkdir(parents=True, exist_ok=True)
    if not target.exists() or target.read_bytes() != data:
        target.write_bytes(data)
        print("changed", target.relative_to(SRC))


def edit(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    if found != count:
        sys.exit(f"{path}: expected {count} of {old!r}, found {found}")
    write(path, text.replace(old, new))


# ---------- name, data folders, binaries ----------
# ~/.config/semi-colon and friends, so it never touches an installed Zed
edit("crates/paths/src/paths.rs", 'pub const APP_NAME: &str = "Zed";', 'pub const APP_NAME: &str = "semi-colon";')
edit("crates/zed/Cargo.toml", '[[bin]]\nname = "zed"\n', '[[bin]]\nname = "semi-colon"\n')
edit("crates/zed/Cargo.toml", 'default-run = "zed"', 'default-run = "semi-colon"')

channel = "crates/release_channel/src/lib.rs"
edit(channel, 'ReleaseChannel::Stable => "Zed-Editor-Stable",', 'ReleaseChannel::Stable => "semi-colon-Stable",')
edit(channel, 'ReleaseChannel::Stable => "Zed",', 'ReleaseChannel::Stable => "semi-colon",')
edit(channel, 'ReleaseChannel::Stable => "dev.zed.Zed",', 'ReleaseChannel::Stable => "io.github.coleRodneyMigisha.semicolon",')

cli = "crates/cli/src/main.rs"
text = read(cli)
assert "../libexec/zed-editor" in text
write(cli, text.replace('"../libexec/zed-editor", "../lib/zed/zed-editor", "./zed"',
                            '"../libexec/semi-colon-editor", "../lib/semi-colon/semi-colon-editor", "./semi-colon"')
                   .replace('name = "zed",', 'name = "semi-colon",', 1))

bundle = "script/bundle-linux"
edit(bundle, "--package zed --bin zed --", "--package zed --bin semi-colon --")
edit(bundle, '"${target_dir}/${target_triple}"/release/zed \\', '"${target_dir}/${target_triple}"/release/semi-colon \\')
edit(bundle, '--only-keep-debug "${target_dir}/${target_triple}/release/zed" "${target_dir}/${target_triple}/release/zed.dbg"',
     '--only-keep-debug "${target_dir}/${target_triple}/release/semi-colon" "${target_dir}/${target_triple}/release/semi-colon.dbg"')
edit(bundle, '--strip-unneeded "${target_dir}/${target_triple}/release/zed" "${zed_dir}/libexec/zed-editor"',
     '--strip-unneeded "${target_dir}/${target_triple}/release/semi-colon" "${zed_dir}/libexec/semi-colon-editor"')
edit(bundle, '"${zed_dir}/bin/zed"', '"${zed_dir}/bin/semi-colon"')
edit(bundle, "ldd ${target_dir}/${target_triple}/release/zed |", "ldd ${target_dir}/${target_triple}/release/semi-colon |")
edit(bundle, 'zed_dir="${temp_dir}/zed$suffix.app"', 'zed_dir="${temp_dir}/semi-colon$suffix.app"')
edit(bundle, "apps/zed.png", "apps/semi-colon.png", count=2)
edit(bundle, 'export APP_CLI="zed"', 'export APP_CLI="semi-colon"')
edit(bundle, 'export APP_ICON="zed"', 'export APP_ICON="semi-colon"')
edit(bundle, 'export APP_NAME="Zed"\n  APP_ID="dev.zed.Zed"\n',
     'export APP_NAME="semi-colon"\n  APP_ID="io.github.coleRodneyMigisha.semicolon"\n')
edit(bundle, 'archive="zed-linux-${arch}.tar.gz"', 'archive="semi-colon-linux-${arch}.tar.gz"')
edit(bundle, '-C ${temp_dir} "zed$suffix.app"', '-C ${temp_dir} "semi-colon$suffix.app"')

desktop = "crates/zed/resources/zed.desktop.in"
edit(desktop, "Comment=A high-performance, multiplayer code editor.", "Comment=A lightweight code editor, built on Zed.")
edit(desktop, "Keywords=zed;", "Keywords=semi-colon;semicolon;code;editor;")
edit(desktop, "x-scheme-handler/zed;", "")

# visible wording
menus = "crates/zed/src/zed/app_menus.rs"
edit(menus, 'name: "Zed".into(),', 'name: "semi-colon".into(),')
for word in ("About", "Hide", "Quit"):
    edit(menus, f'"{word} Zed"', f'"{word} semi-colon"')
edit("crates/workspace/src/welcome.rs", '"Welcome back to Zed"', '"Welcome back to semi-colon"')
edit("crates/workspace/src/welcome.rs", '"Welcome to Zed"', '"Welcome to semi-colon"')

page = "crates/onboarding/src/onboarding.rs"
edit(page, '"Welcome to Zed"', '"Welcome to semi-colon"')
edit(page, '"The editor for what\'s next"', '"A lightweight editor, built on Zed"')
basics = "crates/onboarding/src/basics_page.rs"
# the usage data still goes to Zed Industries' servers, so say so plainly (both are off by default)
edit(basics, '"Help improve Zed by sending anonymous usage data"', '"Send anonymous usage data to Zed Industries"')
edit(basics, '"Help fix Zed by sending crash reports so we can fix critical issues fast"', '"Send crash reports to Zed Industries"')
edit(basics, "to unlock all Zed's features", "to unlock all features")
edit(basics, '"Zed can only allow services', '"semi-colon can only allow services')

edit("crates/cli/src/main.rs", '"Zed {}{}{} – {}",', '"semi-colon (Zed {}{}{}) – {}",', count=2)
edit("crates/util/src/util.rs", "Running Zed as root", "Running semi-colon as root")
edit("crates/util/src/util.rs", "non-root usage of Zed.", "non-root usage of semi-colon.")

# ---------- logo ----------
put(SRC / "crates/zed/resources/app-icon.png", (HERE / "app-icon.png").read_bytes())
put(SRC / "crates/zed/resources/app-icon@2x.png", (HERE / "app-icon@2x.png").read_bytes())
# Windows: the editor quits at startup unless it finds its command line helper, and the helper
# must find the editor
edit("crates/util/src/util.rs", '&["bin/zed.exe", "./cli.exe"]', '&["bin/semi-colon.exe", "./cli.exe"]')
edit(cli, '["../Zed.exe", "../lib/zed/zed-editor.exe", "./zed.exe"]', '["../semi-colon.exe", "./semi-colon.exe"]')
put(SRC / "crates/zed/resources/windows/app-icon.ico", (HERE / "app-icon.ico").read_bytes())
resources = "crates/windows_resources/src/windows_resources.rs"
edit(resources, '"stable" => ("app-icon.ico", "Zed"),', '"stable" => ("app-icon.ico", "semi-colon"),')
edit(resources, 'VALUE "CompanyName", "Zed Industries, Inc.\\0"', 'VALUE "CompanyName", "semi-colon contributors\\0"')
put(SRC / "assets/images/zed_logo.svg", (HERE / "mark.svg").read_bytes())  # in-app logo, tinted by the theme

# ---------- file icons ----------
icons = SRC / "assets/images/semi_colon"
for svg in (HERE / "icons").glob("*.svg"):
    # rasterised at its own size, so give it room to stay sharp on a 2x screen
    put(icons / svg.name, svg.read_text().replace('width="16" height="16"', 'width="64" height="64"').encode())

# "icons/..." paths are tinted a single colour; embedded coloured art goes through img()
edit("crates/ui/src/components/icon.rs", "IconSource::External(path) => {\n                return img(path)",
     'IconSource::External(path) => {\n'
     '                let source: gpui::ImageSource = match path.to_str() {\n'
     '                    Some(asset) if asset.starts_with("images/semi_colon/") => asset.to_string().into(),\n'
     '                    _ => path.clone().into(),\n'
     '                };\n'
     '                return img(source)')

OURS = {  # Zed's icon key -> our drawing
    "python": "python", "java": "java", "c": "c", "cpp": "cpp", "rust": "rust", "javascript": "javascript",
    "typescript": "typescript", "r": "r", "storage": "sql", "html": "html", "css": "css", "json": "json",
    "markdown": "markdown", "terminal": "shell", "docker": "docker", "toml": "toml", "settings": "toml",
    "ipynb": "notebook", "vcs": "git", "csharp": "csharp", "default": "file", "document": "file",
}
theme_file = "crates/theme/src/icon_theme.rs"
text = read(theme_file)
for key, ours in OURS.items():
    text = re.sub(rf'\("{key}", "icons/file_icons/[a-z_0-9]+\.svg"\)', f'("{key}", "images/semi_colon/{ours}.svg")', text)
for state, name in (("collapsed", "folder"), ("expanded", "folder_open")):
    old = f'{state}: Some("icons/file_icons/{name}.svg".into()),'
    assert old in text
    text = text.replace(old, f'{state}: Some("images/semi_colon/folder.svg".into()),', 1)
# Zed files CSV and SQL under one "storage" icon: give each its own
for taken in ('"csv", ', '"psv", ', '"sql",', '"ssv", ', '"tsv",'):
    start = text.index('"storage",\n')
    end = text.index("),", start)
    assert taken in text[start:end], taken
    text = text[:start] + text[start:end].replace(taken, "", 1) + text[end:]
old = "const FILE_SUFFIXES_BY_ICON_KEY: &[(&str, &[&str])] = &[\n"
assert old in text
text = text.replace(old, old + '    ("csv", &["csv", "tsv", "psv", "ssv"]),\n    ("sql", &["sql"]),\n'
                    '    ("latex", &["tex", "sty", "cls", "bib", "bst"]),\n')
old = "const FILE_ICONS: &[(&str, &str)] = &[\n"
assert old in text
text = text.replace(old, old + '    ("csv", "images/semi_colon/csv.svg"),\n    ("sql", "images/semi_colon/sql.svg"),\n'
                    '    ("latex", "images/semi_colon/latex.svg"),\n')
write(theme_file, text)

# ---------- theme ----------
one = json.loads(read("assets/themes/one/one.json"))
style = next(t for t in one["themes"] if t["name"] == "One Dark")["style"]
# the clay theme: warm graphite, coral accent, the colours of the clay logo and icons
BG, PANEL, BAR, LINE, TEXT, MUTE, ACCENT = "#1b1c1eff", "#212225ff", "#25262aff", "#141517ff", "#e6e3dcff", "#9a9ea6ff", "#ff6b57ff"
style.update({
    "background": BAR, "editor.background": BG, "editor.gutter.background": BG, "panel.background": PANEL,
    "surface.background": PANEL, "elevated_surface.background": "#2c2d31ff", "tab_bar.background": PANEL,
    "tab.active_background": BG, "tab.inactive_background": PANEL, "toolbar.background": BG,
    "title_bar.background": BAR, "title_bar.inactive_background": BAR, "status_bar.background": BAR,
    "terminal.background": "#17181aff", "border": LINE, "border.variant": LINE, "border.focused": ACCENT,
    "border.selected": ACCENT, "pane.focused_border": "#00000000", "panel.focused_border": ACCENT,
    "text": TEXT, "text.muted": "#b4b6bbff", "text.placeholder": MUTE, "text.accent": ACCENT,
    "icon": "#b4b6bbff", "icon.muted": MUTE, "icon.accent": ACCENT, "link_text.hover": ACCENT,
    "element.background": "#2c2d31ff", "element.hover": "#303136ff", "element.selected": "#3a3b40ff",
    "ghost_element.hover": "#2c2d31ff", "ghost_element.selected": "#2c2d31ff",
    "editor.active_line.background": "#202125ff", "editor.line_number": "#5a5e66ff", "editor.active_line_number": TEXT,
})
# terminal: the clay palette, the same colours as the file icons
ANSI = {"black": ("#4a4d54", "#6b6f78"), "red": ("#ec6a5a", "#ff8a7a"), "green": ("#7fbf8a", "#9fd6a8"),
        "yellow": ("#e0b04a", "#f0c870"), "blue": ("#6fb0e0", "#92c4ec"), "magenta": ("#b394e0", "#c9b0ee"),
        "cyan": ("#5fb8b0", "#85d0c8"), "white": ("#e6e3dc", "#ffffff")}
for name, (normal, bright) in ANSI.items():
    style[f"terminal.ansi.{name}"] = normal + "ff"
    style[f"terminal.ansi.bright_{name}"] = bright + "ff"
    style[f"terminal.ansi.dim_{name}"] = normal + "99"
style["terminal.foreground"] = TEXT
style["terminal.bright_foreground"] = "#ffffffff"
style["players"][0] = {"cursor": ACCENT, "background": ACCENT, "selection": "#ff6b5733"}
for name, colour in {"keyword": "#e8845f", "function": "#6fb0e0", "string": "#7fbf8a", "comment": "#7d8189",
                     "number": "#e0b04a", "constant": "#b394e0", "property": "#b394e0", "type": "#5fb8b0",
                     "variable": "#e6e3dc"}.items():
    style["syntax"][name] = {**style["syntax"].get(name, {}), "color": colour + "ff"}
put(SRC / "assets/themes/semi-colon/semi-colon.json", json.dumps(
    {"$schema": one["$schema"], "name": "semi-colon", "author": "semi-colon",
     "themes": [{"name": "semi-colon Dark", "appearance": "dark", "style": style}]}, indent=2).encode())

# ---------- accent colour: one line in settings ----------
edit("crates/settings_content/src/theme.rs",
     "    #[serde(default)]\n    pub theme_overrides: HashMap<String, ThemeStyleContent>,\n}",
     "    #[serde(default)]\n    pub theme_overrides: HashMap<String, ThemeStyleContent>,\n\n"
     "    /// Accent colour as hex, for example \"#ff4f81\". Drives the cursor, selection and highlights.\n"
     "    pub accent_color: Option<String>,\n}")
edit("crates/settings/src/vscode_import.rs",
     "theme_overrides: Default::default(),\n        }\n    }",
     "theme_overrides: Default::default(),\n            accent_color: None,\n        }\n    }")
settings = "crates/theme_settings/src/settings.rs"
edit(settings, "    /// The current icon theme selection.\n    pub icon_theme: IconThemeSelection,",
     "    /// The user's accent colour, if set.\n    pub accent_color: Option<String>,\n"
     "    /// The current icon theme selection.\n    pub icon_theme: IconThemeSelection,")
edit(settings, "theme_overrides: content.theme_overrides.clone(),",
     "theme_overrides: content.theme_overrides.clone(),\n            accent_color: content.accent_color.clone(),")
edit(settings, "            arc_theme = Arc::new(theme);\n        }\n\n        arc_theme\n    }",
     """            arc_theme = Arc::new(theme);
        }

        if let Some(accent) = self
            .accent_color
            .as_deref()
            .and_then(|hex| gpui::Rgba::try_from(hex).ok())
        {
            let accent: gpui::Hsla = accent.into();
            let mut theme = (*arc_theme).clone();
            let colors = &mut theme.styles.colors;
            colors.text_accent = accent;
            colors.icon_accent = accent;
            colors.border_focused = accent;
            colors.border_selected = accent;
            colors.panel_focused_border = accent;
            colors.link_text_hover = accent;
            if let Some(player) = theme.styles.player.0.first_mut() {
                player.cursor = accent;
                player.background = accent;
                player.selection = accent.opacity(0.2);
            }
            arc_theme = Arc::new(theme);
        }

        arc_theme
    }""")
watch = "crates/theme_settings/src/theme_settings.rs"
text = read(watch)
text, n = re.subn(r"(settings\.theme_overrides\.clone\(\),)(\n(\s+)\);)", r"\1\n\3settings.accent_color.clone(),\2", text)
assert n == 2, f"{watch}: {n}"
write(watch, text)

# ---------- bundled font ----------
fonts = SRC / "assets/fonts/jetbrains-mono"
for f in (HERE / "fonts").iterdir():
    put(fonts / f.name, f.read_bytes())

# ---------- defaults ----------
defaults = "assets/settings/default.json"
edit(defaults, '"theme": {\n    "mode": "system",\n    "light": "One Light",\n    "dark": "One Dark",\n  },',
     '"theme": {\n    "mode": "dark",\n    "light": "One Light",\n    "dark": "semi-colon Dark",\n  },\n'
     '  // Accent colour as hex. Drives the cursor, selection and highlights.\n  "accent_color": "#ff6b57",\n'
     '  // Size of icons in the file tree, tabs and buttons, in pixels (12 to 28).\n  "icon_size": 18,')
edit(defaults, '"base_keymap": "Zed",', '"base_keymap": "JetBrains",')
edit(defaults, '"buffer_font_family": ".ZedMono",', '"buffer_font_family": "JetBrains Mono",')
edit(defaults, '"buffer_font_size": 15,', '"buffer_font_size": 13,')
edit(defaults, '"ui_font_size": 16,', '"ui_font_size": 15,')
edit(defaults, '\n  "autosave": "off",', '\n  "autosave": { "after_delay": { "milliseconds": 1000 } },')
edit(defaults, '"diagnostics": true,\n    // Send anonymized', '"diagnostics": false,\n    // Send anonymized')
edit(defaults, '"metrics": true,', '"metrics": false,')
edit(defaults, '"auto_update": true,', '"auto_update": false,')
edit(defaults, '// Which edit prediction provider to use.\n    "provider": "zed",',
     '// Which edit prediction provider to use.\n    "provider": "none",')
edit(defaults, '"show_sign_in": true,', '"show_sign_in": false,')
edit(defaults, '"show_onboarding_banner": true,', '"show_onboarding_banner": false,')
edit(defaults, '"auto_install_extensions": {\n    "html": true,',
     '"auto_install_extensions": {\n    "html": true,\n    "java": true,\n    "r": true,\n    "air": true,\n'
     '    "toml": true,\n    "sql": true,\n    "dockerfile": true,\n    "docker-compose": true,\n    "make": true,')
# the project panel sits on the left, as in the design
text = read(defaults)
start = text.index('"project_panel": {')
end = text.index("\n  },", start)
block, n = re.subn(r'"dock": "(left|right)"', '"dock": "left"', text[start:end])
assert n == 1, "project_panel dock"
write(defaults, text[:start] + block + text[end:])

# Java's language server needs a very new Java; let the extension fetch its own
edit(defaults, '"lsp": {\n    // Specify the LSP name as a key here.\n',
     '"lsp": {\n    "jdtls": { "settings": { "jdk_auto_download": true } },\n    // Specify the LSP name as a key here.\n')

# ---------- SQL ----------
# SQL's language server only completes against a live database, so ship the keywords ourselves
put(SRC / "crates/snippet_provider/src/semi_colon_sql.json", (HERE / "sql.json").read_bytes())
edit("crates/snippet_provider/src/lib.rs", "    SnippetRegistry::init_global(cx);\n    extension_snippet::init(cx);\n",
     "    SnippetRegistry::init_global(cx);\n"
     "    SnippetRegistry::global(cx)\n"
     "        .register_snippets(\"sql\".as_ref(), include_str!(\"semi_colon_sql.json\"))\n"
     "        .log_err();\n"
     "    extension_snippet::init(cx);\n")
edit(defaults, '"auto_install_extensions": {\n    "html": true,\n',
     '"auto_install_extensions": {\n    "postgres-language-server": true,\n    "html": true,\n')

# ---------- layout (step 3) ----------
import layout

layout.apply(edit, read, write)

import notebook

notebook.apply(edit, read, write)

import report

report.apply(edit, read, write)

import database

database.apply(edit, read, write)

import http_files

http_files.apply(edit, read, write)

import run

run.apply(edit, read, write)

import latex

latex.apply(edit, read, write)

import network

network.apply(edit, read, write)

import v07

v07.apply(edit, read, write)

import tour

tour.apply(edit, read, write)

for path, content in BUFFER.items():
    if not path.endswith("one/one.json"):
        put(SRC / path, content.encode())

print("semi-colon branding applied")
