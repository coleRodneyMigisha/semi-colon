"""v0.4: .http request files and Postman import, added to Zed as a crate of its own."""
from pathlib import Path

HERE = Path(__file__).parent / "requests"


def apply(edit, read, write):
    for source in sorted(HERE.rglob("*")):
        if source.is_file():
            write(f"crates/http_requests/{source.relative_to(HERE).as_posix()}", source.read_text())

    edit("Cargo.toml", '    "crates/database_panel",\n',
         '    "crates/database_panel",\n    "crates/http_requests",\n')
    edit("Cargo.toml", 'database_panel = { path = "crates/database_panel" }\n',
         'database_panel = { path = "crates/database_panel" }\nhttp_requests = { path = "crates/http_requests" }\n')
    edit("crates/zed/Cargo.toml", "database_panel.workspace = true\n",
         "database_panel.workspace = true\nhttp_requests.workspace = true\n")
    edit("crates/zed/src/main.rs", "        database_panel::init(cx);\n",
         "        database_panel::init(cx);\n        http_requests::init(cx);\n")
    edit("crates/zed/src/zed/app_menus.rs",
         '                MenuItem::action("Save All", workspace::SaveAll { save_intent: None }),\n',
         '                MenuItem::action("Save All", workspace::SaveAll { save_intent: None }),\n'
         '                MenuItem::action("Import Postman Collection…", http_requests::ImportPostman),\n')

    for system, chord in (("linux", "ctrl-enter"), ("macos", "cmd-enter")):
        keymap = f"assets/keymaps/{system}/jetbrains.json"
        body = read(keymap).rstrip()
        assert body.endswith("]"), keymap
        blocks = "".join(
            f'  {{\n    "context": "Editor && extension == {extension}",\n'
            f'    "bindings": {{ "{chord}": "http_requests::SendRequest" }},\n  }},\n'
            for extension in ("http", "rest"))
        body = body[:-1].rstrip()
        write(keymap, body + ("" if body.endswith(",") else ",") + "\n" + blocks + "]\n")
