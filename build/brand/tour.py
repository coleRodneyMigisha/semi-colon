"""v0.7: the first-run tour (app_tour) and the Update button (self_update), added to Zed as crates of their own."""
from pathlib import Path

HERE = Path(__file__).parent
CRATES = ("app_tour", "self_update", "github_login")


def apply(edit, read, write):
    for crate in CRATES:
        for source in sorted((HERE / crate).rglob("*")):
            if source.is_file():
                write(f"crates/{crate}/{source.relative_to(HERE / crate).as_posix()}", source.read_text())
    write("crates/self_update/src/version.txt", (HERE / "VERSION").read_text().strip() + "\n")

    for crate in CRATES:
        edit("Cargo.toml", '    "crates/run_bar",\n', f'    "crates/run_bar",\n    "crates/{crate}",\n')
        edit("Cargo.toml", 'run_bar = { path = "crates/run_bar" }\n',
             f'run_bar = {{ path = "crates/run_bar" }}\n{crate} = {{ path = "crates/{crate}" }}\n')
        edit("crates/zed/Cargo.toml", "run_bar.workspace = true\n", f"run_bar.workspace = true\n{crate}.workspace = true\n")

    edit("crates/zed/src/main.rs", "        run_bar::init(cx);\n", "        run_bar::init(cx);\n        app_tour::init(cx);\n")
    zed = "crates/zed/src/zed.rs"
    edit(zed, "        let git_blame_status = cx.new(|_| git_ui::GitBlameStatus::default());\n",
         "        let git_blame_status = cx.new(|_| git_ui::GitBlameStatus::default());\n"
         "        let update_button = cx.new(|cx| self_update::UpdateButton::new(cx));\n")
    edit(zed, "            status_bar.add_right_item(edit_prediction_ui, window, cx);\n",
         "            status_bar.add_right_item(update_button, window, cx);\n"
         "            status_bar.add_right_item(edit_prediction_ui, window, cx);\n")
