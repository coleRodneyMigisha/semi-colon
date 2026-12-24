"""Connects the icons to file types: which file gets which drawing, the gears on special folders, and the program icon
for files marked as executable. check() stops the build if a drawing is missing in a style or not connected."""
import re
import xml.etree.ElementTree as ET
from pathlib import Path

import more_icons as more

ICONS = Path(__file__).parent / "icons"
STYLES = ("clay", "neo", "jetbrains")
THEME = "crates/theme/src/icon_theme.rs"
# Zed's own keys that share one of our drawings
SHARED = {"storage": "database", "template": "xml", "csproj": "vsproject", "fsproj": "vsproject", "vbproj": "vsproject",
          "vs_sln": "vsproject", "vs_suo": "vsproject"}


def table(text, name):
    """Start and end of the body of one of the constant tables in icon_theme.rs."""
    start = text.index(f"const {name}: ")
    start = text.index("= &[\n", start) + len("= &[\n")
    return start, text.index("\n];\n", start) + 1


def quoted(words):
    return ", ".join(f'"{w}"' for w in words)


def apply(edit, read, write):
    text = read(THEME)
    ours = {name: words.split() for name, words in {**more.FILES, **more.CONNECT}.items()}
    taken = [w for words in ours.values() for w in words]
    assert len(taken) == len(set(taken)), "a file ending is listed under two icons"

    # each ending belongs to one icon: take ours out of Zed's lists, then add our lists
    start, end = table(text, "FILE_SUFFIXES_BY_ICON_KEY")
    body = text[start:end]
    pairs = re.findall(r'\(\s*"(\w+)",\s*&\[(.*?)\],?\s*\)', body, re.S)
    assert len(pairs) > 85, "icon_theme.rs: the list of file endings changed shape"
    rows = [(key, [w for w in re.findall(r'"([^"]+)"', words) if w not in taken]) for key, words in pairs]
    rows = [row for row in rows if row[1]] + [(name, words) for name, words in ours.items() if words]
    text = text[:start] + "".join(f'    ("{key}", &[{quoted(words)}]),\n' for key, words in rows) + text[end:]

    start, end = table(text, "FILE_ICONS")
    icons = dict(re.findall(r'\("(\w+)", "([^"]+)"\)', text[start:end]))
    for name in ours:
        icons[name] = f"images/semi_colon/{name}.svg"
    for key, name in SHARED.items():
        assert key in icons, key
        icons[key] = f"images/semi_colon/{name}.svg"
    text = text[:start] + "".join(f'    ("{key}", "{path}"),\n' for key, path in sorted(icons.items())) + text[end:]
    write(THEME, text)
    check(rows, icons)

    # special folders
    edit(THEME, "        named_directory_icons: HashMap::default(),\n",
         "        named_directory_icons: HashMap::from_iter(SPECIAL_FOLDERS.iter().map(|name| {\n"
         '            let icon: Option<SharedString> = Some("images/semi_colon/folder_special.svg".into());\n'
         "            (\n                name.to_string(),\n                DirectoryIcons {\n"
         "                    collapsed: icon.clone(),\n                    expanded: icon,\n                },\n            )\n        })),\n")
    edit(THEME, "/// The name of the default icon theme.\n",
         "/// Folders drawn with gears: source, tests, dependencies, build output and tool settings.\n"
         f"const SPECIAL_FOLDERS: &[&str] = &[{quoted(more.SPECIAL_FOLDERS)}];\n\n/// The name of the default icon theme.\n")
    finder = "crates/file_icons/src/file_icons.rs"
    # another icon theme with folders of its own keeps them: our gears are not mixed in
    edit(finder, "            .or_else(|| {\n                Self::default_icon_theme(cx)\n"
                 "                    .and_then(|icon_theme| get_folder_icon(&icon_theme, path, expanded))\n",
         "            .or_else(|| {\n                if GlobalTheme::icon_theme(cx).directory_icons.collapsed.is_some() {\n"
         "                    return None;\n                }\n                Self::default_icon_theme(cx)\n"
         "                    .and_then(|icon_theme| get_folder_icon(&icon_theme, path, expanded))\n")

    # programs without an extension: the scanner already reads the permission, so keep it on the entry
    edit(finder, "    fn default_icon_theme(cx: &App)",
         "    /// The icon of a file marked as executable: a script keeps its language's icon. A name without a dot is a\n"
         "    /// program even if it is also a file ending (`a`, `go`, `bash`), apart from names such as Makefile, LICENSE\n"
         "    /// and gradlew; a name like `tool-1.2` is one if it has no icon of its own.\n"
         "    pub fn get_executable_icon(path: &Path, cx: &App) -> Option<SharedString> {\n"
         "        let this = Self::get(cx);\n        let icon = Self::get_icon(path, cx);\n"
         '        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");\n'
         "        let bare = path\n            .extension()\n            .and_then(|extension| extension.to_str())\n"
         "            .is_none_or(|extension| extension.starts_with(|c: char| c.is_ascii_digit()));\n"
         "        let plain_word = !name.contains('.')\n            && !name.starts_with(|c: char| c.is_uppercase())\n"
         '            && !name.ends_with("file")\n            && name != "gradlew";\n'
         '        if plain_word || (bare && icon == this.get_icon_for_type("default", cx)) {\n'
         '            if let Some(program) = this.icon_theme.file_icons.get("executable") {\n'
         "                return Some(program.path.clone());\n            }\n        }\n        icon\n    }\n\n"
         "    fn default_icon_theme(cx: &App)")
    tree = "crates/worktree/src/worktree.rs"
    edit(tree, "    pub is_fifo: bool,\n}\n", "    pub is_fifo: bool,\n    /// Whether the file is marked as executable (always false for remote projects).\n    pub is_executable: bool,\n}\n")
    edit(tree, "            is_fifo: metadata.is_fifo,\n", "            is_fifo: metadata.is_fifo,\n            is_executable: metadata.is_executable,\n")
    edit(tree, "            char_bag,\n            is_fifo: entry.is_fifo,\n", "            char_bag,\n            is_fifo: entry.is_fifo,\n            is_executable: false,\n")
    # the placeholder shown while a new file is being named
    edit("crates/project_panel/src/project_panel.rs", "                is_fifo: parent_entry.is_fifo,\n",
         "                is_fifo: parent_entry.is_fifo,\n                is_executable: false,\n")
    edit("crates/project_panel/src/project_panel.rs",
         "                    FileIcons::get_icon(entry.path.as_std_path(), cx)\n                } else {\n",
         "                    if entry.is_executable {\n                        FileIcons::get_executable_icon(entry.path.as_std_path(), cx)\n"
         "                    } else {\n                        FileIcons::get_icon(entry.path.as_std_path(), cx)\n                    }\n                } else {\n")


def check(rows, icons):
    """Every file type has a drawing in all three styles, and every drawing is used."""
    problems = [f"{key}: still Zed's own icon" for key, path in icons.items() if not path.startswith("images/semi_colon/")]
    problems += [f"{key}: has file endings but no icon" for key, _ in rows if key not in icons]
    used = {Path(path).stem for path in icons.values()} | {"folder", "folder_special"}
    for style in STYLES:
        drawn = {p.stem for p in (ICONS / style).glob("*.svg")}
        problems += [f"{style}/{n}.svg is missing" for n in sorted(used - drawn)] + [f"{style}/{n}.svg is not connected" for n in sorted(drawn - used)]
        for path in (ICONS / style).glob("*.svg"):
            try:
                tags = {e.tag.split("}")[-1] for e in ET.parse(path).iter()}
            except ET.ParseError as error:
                problems.append(f"{style}/{path.name}: {error}")
                continue
            if tags & {"script", "foreignObject", "image", "use", "text"} or 'width="16" height="16"' not in path.read_text():
                problems.append(f"{style}/{path.name}: not a plain 16x16 drawing")
    if problems:
        raise SystemExit("file icons:\n  " + "\n  ".join(problems))
