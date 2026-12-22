"""v0.9.3: the Jazz Python panel, added to Zed as a crate of its own (drawing UI-JAZZ-ED-002)."""
from pathlib import Path

HERE = Path(__file__).parent / "jazz_panel"


def apply(edit, read, write):
    for source in sorted(HERE.rglob("*")):
        if source.is_file():
            write(f"crates/jazz_panel/{source.relative_to(HERE).as_posix()}", source.read_text())

    edit("Cargo.toml", '    "crates/crashes",\n', '    "crates/crashes",\n    "crates/jazz_panel",\n')
    edit("Cargo.toml", 'outline_panel = { path = "crates/outline_panel" }\n',
         'outline_panel = { path = "crates/outline_panel" }\njazz_panel = { path = "crates/jazz_panel" }\n')
    edit("crates/zed/Cargo.toml", "outline_panel.workspace = true\n",
         "outline_panel.workspace = true\njazz_panel.workspace = true\n")
    edit("crates/zed/src/main.rs", "        feedback::init(cx);\n",
         "        feedback::init(cx);\n        jazz_panel::init(cx);\n")

    zed = "crates/zed/src/zed.rs"
    edit(zed, "        let outline_panel = OutlinePanel::load(workspace_handle.clone(), cx.clone());\n",
         "        let outline_panel = OutlinePanel::load(workspace_handle.clone(), cx.clone());\n"
         "        let jazz_panel = jazz_panel::JazzPanel::load(workspace_handle.clone(), cx.clone());\n")
    edit(zed, "            add_panel_when_ready(outline_panel, workspace_handle.clone(), cx.clone()),\n",
         "            add_panel_when_ready(outline_panel, workspace_handle.clone(), cx.clone()),\n"
         "            add_panel_when_ready(jazz_panel, workspace_handle.clone(), cx.clone()),\n")
