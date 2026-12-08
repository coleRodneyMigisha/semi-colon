"""v0.6: LaTeX preview, added to Zed as a crate of its own."""
from pathlib import Path

HERE = Path(__file__).parent / "latex_preview"


def apply(edit, read, write):
    for source in sorted(HERE.rglob("*")):
        if source.is_file():
            write(f"crates/latex_preview/{source.relative_to(HERE).as_posix()}", source.read_text())

    edit("Cargo.toml", '    "crates/run_bar",\n', '    "crates/run_bar",\n    "crates/latex_preview",\n')
    edit("Cargo.toml", 'run_bar = { path = "crates/run_bar" }\n',
         'run_bar = { path = "crates/run_bar" }\nlatex_preview = { path = "crates/latex_preview" }\n')
    edit("crates/zed/Cargo.toml", "run_bar.workspace = true\n",
         "run_bar.workspace = true\nlatex_preview.workspace = true\n")
    edit("crates/zed/src/main.rs", "        run_bar::init(cx);\n",
         "        run_bar::init(cx);\n        latex_preview::init(cx);\n")

    for system, chord in (("linux", "ctrl-shift-v"), ("macos", "cmd-shift-v")):
        keymap = f"assets/keymaps/{system}/jetbrains.json"
        body = read(keymap).rstrip()
        assert body.endswith("]"), keymap
        block = ('  {\n    "context": "Editor && extension == tex",\n'
                 f'    "bindings": {{ "{chord}": "latex_preview::Preview" }},\n  }},\n]\n')
        body = body[:-1].rstrip()
        write(keymap, body + ("" if body.endswith(",") else ",") + "\n" + block)

    # editing help (highlighting, completion, errors) comes from the LaTeX extension and texlab
    edit("assets/settings/default.json",
         '"auto_install_extensions": {\n    "postgres-language-server": true,\n',
         '"auto_install_extensions": {\n    "latex": true,\n    "csharp": true,\n    "postgres-language-server": true,\n')

    # the ▶ button on a .tex file shows the PDF
    edit("crates/run_bar/Cargo.toml", "language.workspace = true\n",
         "language.workspace = true\nlatex_preview.workspace = true\n")
    edit("crates/run_bar/src/run_bar.rs",
         "    let scratch = paths::temp_dir().join(\"run\");\n",
         "    if target.file.extension().is_some_and(|extension| extension == \"tex\") {\n"
         "        return window.dispatch_action(Box::new(latex_preview::Preview), cx);\n"
         "    }\n"
         "    let scratch = paths::temp_dir().join(\"run\");\n")
