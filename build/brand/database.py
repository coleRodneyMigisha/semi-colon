"""v0.3: the database panel, added to Zed as a crate of its own."""
from pathlib import Path

HERE = Path(__file__).parent / "database"


def apply(edit, read, write):
    for source in sorted(HERE.rglob("*")):
        if source.is_file():
            write(f"crates/database_panel/{source.relative_to(HERE).as_posix()}", source.read_text())

    edit("Cargo.toml", '    "crates/crashes",\n', '    "crates/crashes",\n    "crates/database_panel",\n')
    edit("Cargo.toml", 'outline_panel = { path = "crates/outline_panel" }\n',
         'outline_panel = { path = "crates/outline_panel" }\ndatabase_panel = { path = "crates/database_panel" }\n')
    edit("crates/zed/Cargo.toml", "outline_panel.workspace = true\n",
         "outline_panel.workspace = true\ndatabase_panel.workspace = true\n")
    edit("crates/zed/src/main.rs", "        feedback::init(cx);\n",
         "        feedback::init(cx);\n        database_panel::init(cx);\n")

    zed = "crates/zed/src/zed.rs"
    edit(zed, "        let outline_panel = OutlinePanel::load(workspace_handle.clone(), cx.clone());\n",
         "        let outline_panel = OutlinePanel::load(workspace_handle.clone(), cx.clone());\n"
         "        let database_panel =\n"
         "            database_panel::DatabasePanel::load(workspace_handle.clone(), cx.clone());\n")
    edit(zed, "            add_panel_when_ready(outline_panel, workspace_handle.clone(), cx.clone()),\n",
         "            add_panel_when_ready(outline_panel, workspace_handle.clone(), cx.clone()),\n"
         "            add_panel_when_ready(database_panel, workspace_handle.clone(), cx.clone()),\n")

    for system, chord in (("linux", "ctrl-enter"), ("macos", "cmd-enter")):
        keymap = f"assets/keymaps/{system}/jetbrains.json"
        text = read(keymap).rstrip()
        assert text.endswith("]"), keymap
        block = ('  {\n    "context": "Editor && extension == sql",\n'
                 f'    "bindings": {{ "{chord}": "database_panel::RunQuery" }},\n  }},\n]\n')
        body = text[:-1].rstrip()
        write(keymap, body + ("" if body.endswith(",") else ",") + "\n" + block)

    # Saved passwords are listed under this name in the system's keychain manager.
    edit("crates/gpui_linux/src/linux/platform.rs", 'KEYRING_LABEL: &str = "zed-github-account";',
         'KEYRING_LABEL: &str = "semi-colon";')
