"""Draws design/icon-sheet.html: every file icon in the three styles, with the files that get it, and a file tree at real size.
Usage: icon_sheet.py [icons_dir] [out.html]   Print it to PDF with: google-chrome --headless --no-pdf-header-footer --print-to-pdf=..."""
import base64
import sys
from pathlib import Path

import make_clay_icons as clay
import more_icons as more

HERE = Path(__file__).parent
NEW = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "icons"
OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else HERE.parent.parent / "design/icon-sheet.html"
WHOLE = set("makefile justfile meson.build gradlew gradlew.bat id_rsa id_ed25519 package-lock.json pnpm-lock.yaml bunfig.toml rebar.config "
            "helmfile.yaml helmfile.yml values.yaml values.yml requirements.yaml requirements.yml".split())  # names, not endings
STYLES = (("clay", "Clay"), ("neo", "Neo"), ("jetbrains", "JetBrains"))
GROUPS = [
    ("Folders", "folder folder_special"),
    ("Programs and what builds make", "executable installer library binary javaclass jar wasm"),
    ("Archives, documents and media", "archive diskimage pdf word spreadsheet slides image audio video font"),
    ("Data and settings", "database model xml code settings editorconfig env lock log key certificate license backup diff rst"),
    ("Build tools and scripts", "make cmake gradle powershell batch terraform hcl bicep helm puppet gitlab heroku nix vsproject"),
    ("Web", "react vue svelte astro sass graphql prisma eslint prettier stylelint coffeescript bun phoenix"),
    ("Languages", "kotlin swift ruby php dart scala groovy clojure perl lua luau haskell elixir erlang elm gleam ocaml julia nim zig crystal odin v vyper "
                  "solidity cairo roc ballerina tcl fsharp objc fortran assembly cue kdl proto surrealql metal wgsl shader"),
    ("Drawn earlier, now connected", "go yaml http"),
    ("Already in semi-colon, unchanged", "python java c cpp csharp rust javascript typescript r sql jazz shell html css json toml markdown latex notebook csv docker git file"),
]
TREE = [("folder_special", "src", 0), ("c", "main.c", 1), ("executable", "main", 1), ("react", "App.tsx", 1), ("kotlin", "Main.kt", 1), ("folder_special", "tests", 0),
        ("folder", "notes", 0), ("pdf", "report.pdf", 1), ("spreadsheet", "marks.xlsx", 1), ("image", "plot.png", 1), ("library", "libfoo.so", 0), ("installer", "app.deb", 0),
        ("archive", "data.zip", 0), ("model", "best.pt", 0), ("database", "app.db", 0), ("env", ".env", 0), ("make", "Makefile", 0), ("license", "LICENSE", 0), ("yaml", "ci.yml", 0), ("go", "main.go", 0)]


def img(style, name, size):
    path = NEW / style / f"{name}.svg"
    if not path.exists():
        path = HERE / "icons" / style / f"{name}.svg"
    return f'<img alt="" width="{size}" height="{size}" src="data:image/svg+xml;base64,{base64.b64encode(path.read_bytes()).decode()}">'


def label(name):
    if name in more.ICONS:
        return more.ICONS[name]["label"]
    return clay.ICONS[name][0] if name in clay.ICONS else {"folder": "Folder", "folder_special": "Special folder", "jazz": "Jazz", "file": "Any other file"}[name]


def files(name):
    if name == "folder_special":
        return ", ".join(more.SPECIAL_FOLDERS)
    if name in more.KEPT:
        return more.KEPT[name]
    text = more.FILES.get(name) or more.CONNECT.get(name)
    note = " + files marked as executable" if name == "executable" else ""
    if text:
        return ", ".join(s if s in WHOLE or s[0].isupper() and s not in ("AppImage", "RData", "S") else f".{s}" for s in text.split()) + note
    return clay.ICONS[name][1] if name in clay.ICONS else {"jazz": ".jz, .jazz"}.get(name, "")


def card(name):
    return (f'<figure{" class=wide" if name == "folder_special" else ""}><div class="row">' + "".join(img(s, name, 38) for s, _ in STYLES) + '</div><div class="row small">'
            + "".join(img(s, name, 18) for s, _ in STYLES) + f"</div><b>{label(name)}</b><code>{files(name)}</code></figure>")


tree = "".join(f'<div class="tree"><h3>{title}</h3>' + "".join(f'<p style="padding-left:{8 + d * 18}px">{img(s, i, 18)}{n}</p>' for i, n, d in TREE) + "</div>" for s, title in STYLES)
groups = "".join(f"<section><h2>{t}</h2><div class=grid>{''.join(card(n) for n in names.split())}</div></section>" for t, names in GROUPS)
OUT.write_text(f"""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>semi-colon file icons</title><style>
@page{{size:A4;margin:10mm 0;background:#000}}*{{box-sizing:border-box;-webkit-print-color-adjust:exact;print-color-adjust:exact}}
html{{background:#000}}body{{margin:0 auto;max-width:1100px;padding:28px;background:#000;color:#DAD9C7;font:14px "Trebuchet MS",sans-serif}}
h1{{font-weight:400;color:#FF7F50;font-size:28px;margin:0 0 4px}}h2{{font-weight:400;color:#E9C38B;font-size:18px;margin:24px 0 10px;break-after:avoid}}
h3{{font-weight:400;color:#8FC9A8;font-size:14px;margin:0 0 8px}}.trees{{display:grid;grid-template-columns:repeat(3,1fr);gap:10px;margin-top:16px}}
.tree{{background:#1b1c1e;border-radius:6px;padding:12px}}.tree p{{display:flex;gap:7px;align-items:center;margin:0;height:23px;font-size:13px}}
.grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(165px,1fr));gap:8px}}figure{{margin:0;padding:10px;background:#1b1c1e;border-radius:6px;break-inside:avoid;min-width:0}}
.wide{{grid-column:span 2}}.row{{display:flex;gap:9px}}.small{{gap:29px;margin:7px 0 7px 10px}}b{{display:block;font-weight:400}}
code{{display:block;font:11px/1.35 Consolas,monospace;color:#9a958a;overflow-wrap:anywhere;margin-top:2px}}
</style><h1>semi-colon file icons</h1><div>Each card, left to right: Clay, Neo, JetBrains. Large to judge the drawing, then at the 18 px the file tree uses.</div>
<div class="trees">{tree}</div>{groups}</html>""")
print(OUT)
