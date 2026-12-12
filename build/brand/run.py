"""v0.5: run and debug the current file, added to Zed as a crate of its own."""
from pathlib import Path

HERE = Path(__file__).parent / "run_bar"


def apply(edit, read, write):
    for source in sorted(HERE.rglob("*")):
        if source.is_file():
            write(f"crates/run_bar/{source.relative_to(HERE).as_posix()}", source.read_text())

    edit("Cargo.toml", '    "crates/http_requests",\n', '    "crates/http_requests",\n    "crates/run_bar",\n')
    edit("Cargo.toml", 'http_requests = { path = "crates/http_requests" }\n',
         'http_requests = { path = "crates/http_requests" }\nrun_bar = { path = "crates/run_bar" }\n')
    edit("crates/zed/Cargo.toml", "http_requests.workspace = true\n",
         "http_requests.workspace = true\nrun_bar.workspace = true\n")
    edit("crates/zed/src/main.rs", "        http_requests::init(cx);\n",
         "        http_requests::init(cx);\n        run_bar::init(cx);\n")
    edit("crates/title_bar/Cargo.toml", "zed_actions.workspace = true\n",
         "zed_actions.workspace = true\nrun_bar.workspace = true\n")

    # the top bar: run this file, debug this file, and the full task list
    button = ('                .child(\n'
              '                    ui::IconButton::new("semi-colon-run", ui::IconName::PlayFilled)\n'
              '                        .icon_size(ui::IconSize::Small)\n'
              '                        .icon_color(ui::Color::Success)\n'
              '                        .tooltip(ui::Tooltip::text("Run…"))\n'
              '                        .on_click(|_, window, cx| {\n'
              '                            window.dispatch_action(Box::new(zed_actions::Spawn::modal()), cx)\n'
              '                        }),\n'
              '                )\n')

    def action(id, icon, color, tip, dispatched, style="ui::ButtonStyle::Subtle"):
        return ('                .child(\n'
                f'                    ui::IconButton::new("{id}", ui::IconName::{icon})\n'
                '                        .icon_size(ui::IconSize::Small)\n'
                f'                        .icon_color(ui::Color::{color})\n'
                f'                        .style({style})\n'
                f'                        .tooltip(ui::Tooltip::text("{tip}"))\n'
                '                        .on_click(|_, window, cx| {\n'
                f'                            window.dispatch_action(Box::new({dispatched}), cx)\n'
                '                        }),\n'
                '                )\n')

    edit("crates/title_bar/src/title_bar.rs", button,
         action("semi-colon-run", "PlayFilled", "Success", "Run this file", "run_bar::RunFile",
                "ui::ButtonStyle::Tinted(ui::TintColor::Success)")
         + action("semi-colon-debug", "Debug", "Accent", "Debug this file", "run_bar::DebugFile",
                "ui::ButtonStyle::Tinted(ui::TintColor::Error)")
         + action("semi-colon-tasks", "ChevronDown", "Muted", "All tasks…", "zed_actions::Spawn::modal()"))

    for system in ("linux", "macos"):
        keymap = f"assets/keymaps/{system}/jetbrains.json"
        body = read(keymap).rstrip()
        assert body.endswith("]"), keymap
        block = ('  {\n    "context": "Editor && mode == full",\n    "bindings": {\n'
                 '      "shift-f10": "run_bar::RunFile",\n'
                 '      "ctrl-shift-f10": "run_bar::RunFile",\n'
                 '      "shift-f9": "run_bar::DebugFile",\n    },\n  },\n]\n')
        body = body[:-1].rstrip()
        write(keymap, body + ("" if body.endswith(",") else ",") + "\n" + block)
