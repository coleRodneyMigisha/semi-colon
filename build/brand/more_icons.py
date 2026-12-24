"""Icons for every file type beyond the first set, drawn once here and written in all three styles.
Each icon is a list of straight-edged parts on a 24x24 grid, with an optional glyph and coloured lines:
Clay shades the parts in two tones, Neo traces them as neon outlines, JetBrains fills them dark with a one-colour edge.
JetBrains' own drawing (icons-src/jetbrains, Apache 2.0) is used for that style where there is one.
Usage: more_icons.py [out_dir]   (default: ./icons)"""
import math
import re
import sys
from pathlib import Path

import make_clay_icons as clay

HERE = Path(__file__).parent
SRC = HERE / "icons-src/jetbrains"

# colour: (clay, neo, neo echo, jetbrains)
HUES = {
    "red": ("#ec6a5a", "#ff6257", "#ff9a3d", "#DB5C5C"), "orange": ("#e8925a", "#ff9a3d", "#ff4f81", "#E58A4F"),
    "gold": ("#e0b04a", "#ffd84d", "#ff9a3d", "#F0C75E"), "green": ("#7fbf8a", "#4fd18b", "#2fd3e0", "#5FAD65"),
    "teal": ("#5fb8b0", "#2fe0c4", "#4f8dff", "#4DB6AC"), "sky": ("#6fb0e0", "#2fd3e0", "#a678ff", "#4FB8CC"),
    "blue": ("#4a78b0", "#4f8dff", "#2fd3e0", "#548AF7"), "violet": ("#b394e0", "#a678ff", "#4f8dff", "#B589EC"),
    "pink": ("#d97bc4", "#ff4fd8", "#2fd3e0", "#E66BC9"), "grey": ("#a3adbf", "#c9d1de", "#4f8dff", "#CED0D6"),
    "slate": ("#6b7488", "#8c9ab5", "#2fd3e0", "#9DA0A8"), "cream": ("#fbf4e6", "#ffffff", "#ff9a3d", "#F0F1F2"),
    "ink": ("#26272b", "#8c9ab5", "#2fd3e0", "#6F737A"),
}


def pts(text):
    return [tuple(float(n) for n in p.split(",")) for p in text.split()]


def ngon(cx, cy, r, n=12):
    return [(cx + r * math.sin(2 * math.pi * (i + .5) / n), cy - r * math.cos(2 * math.pi * (i + .5) / n)) for i in range(n)]


def star(cx, cy, r, inner):
    return [(cx + (inner if i % 2 else r) * math.sin(math.pi * i / 5), cy - (inner if i % 2 else r) * math.cos(math.pi * i / 5))
            for i in range(10)]


def bar(angle, w=1.7, r=10.5):
    """A thin bar through the centre."""
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    return [(12 + x * c - y * s, 12 + x * s + y * c) for x, y in ((-r, -w), (r, -w), (r, w), (-r, w))]


def plus(cx, cy, r, w):
    return [(cx + x, cy + y) for x, y in ((-w, -r), (w, -r), (w, -w), (r, -w), (r, w), (w, w), (w, r), (-w, r), (-w, w), (-r, w), (-r, -w), (-w, -w))]


rect, mirror, HEX = clay.rect, clay.mirror, clay.HEX
turn = lambda p: [(24 - x, 24 - y) for x, y in p]
PAGE = pts("4.5,2.5 14.5,2.5 19.5,7.5 19.5,21.5 4.5,21.5")
FOLD = pts("14.5,2.5 19.5,7.5 14.5,7.5")
SQUARE = rect(3, 3, 18, 18)
CHEVRON = pts("8,5 10.2,7 5.8,12 10.2,17 8,19 1.8,12")
BRACKET = pts("2,3 8,3 8,6 5,6 5,18 8,18 8,21 2,21")
CUBE = ("12,2 21,7 12,12 3,7", "3,7 12,12 12,22 3,17", "21,7 21,17 12,22 12,12")
HUMP = pts("8.5,2 15.5,2 19.5,9 12,9 8.5,15 4.5,9")
SWOOP = pts("5,9 13.5,3 18.5,3.5 20.5,8 18,11 16,7.5 14,7 9,10.5 11.5,13.5 6,13.5")


def disc(y):
    return [(3, y + 1.6), (7, y), (17, y), (21, y + 1.6), (21, y + 3.6), (17, y + 5.2), (7, y + 5.2), (3, y + 3.6)]


def orbit(angle):
    c, s = 10 * math.cos(math.radians(angle)), 10 * math.sin(math.radians(angle))
    return f"M{12 - c:.2f} {12 - s:.2f}A10 4 {angle} 1 1 {12 + c:.2f} {12 + s:.2f}A10 4 {angle} 1 1 {12 - c:.2f} {12 - s:.2f}"


def page(hue):
    return [(PAGE, hue), (FOLD, "cream")]


def icon(label, parts, glyph=None, lines=(), neo=None, jb=None, marks=None, thin=False):
    """parts [(points, hue)]; glyph: a cream stroke; lines [(path, hue)] drawn under the parts;
    neo: a simpler path for the neon style, drawn finer if thin; jb: JetBrains' own file; marks: dark strokes on a pale part."""
    parts = [(pts(p) if isinstance(p, str) else p, hue) for p, hue in parts]
    return dict(label=label, parts=parts, glyph=glyph, lines=lines, neo=neo, jb=jb, marks=marks, thin=thin)


ICONS = {
    # programs and what builds make
    "executable": icon("Program", [(rect(2.5, 7.5, 19, 13), "slate"), (rect(2.5, 3.5, 19, 4), "red"), ("9.5,10 16,14 9.5,18", "cream")],
                       neo="M3 4h18v16H3z M3 8h18 M10 11.5l4.5 2.5-4.5 2.5z"),
    "installer": icon("Installer", [(rect(3, 8.5, 18, 12.5), "orange"), ("6,3.5 18,3.5 21,8.5 3,8.5", "gold")], "M12 11V17.5 M9 15L12 18L15 15",
                      neo="M3 9l3-5h12l3 5v12H3z M12 9v8 M9 14.5l3 3 3-3"),
    "library": icon("Library", [(rect(2.5, 4, 5, 17), "teal"), (rect(8.7, 4, 5, 17), "sky"), ("15,5.2 19,4.2 22.5,19.8 18.5,20.8", "gold")],
                    neo="M3 4h5v16H3z M8 4h5v16H8z M15.5 5l3.5-1 3.5 15-3.5 1z"),
    "binary": icon("Compiled or binary", page("grey"), "M8 10.5H11V16.5H8Z M15.5 10.5V16.5", jb="binaryData",
                   neo="M4 6h6v12H4z M16 6v12 M14 8l2-2 M13.5 18h5"),
    "javaclass": icon("Java class", page("orange"), "M8 11.5H13.5V16L12.5 17.5H9L8 16Z M13.5 12.8H16V15H13.5", 
                      neo="M5 3h9l5 5v13H5z M9 12h5v5H9z M14 13h2"),
    "jar": icon("Java archive", [("6.5,8 17.5,8 20,11.5 20,19.5 17.5,22 6.5,22 4,19.5 4,11.5", "orange"), (rect(6.5, 2.5, 11, 4), "red")], "M8.5 13H15.5 M8.5 17H15.5",
                neo="M7 3h10v4H7z M7 7l-3 4v8l3 3h10l3-3v-8l-3-4 M9 15h6"),
    "wasm": icon("WebAssembly", [("2.5,3 9,3 10,5.8 14,5.8 15,3 21.5,3 21.5,21 2.5,21", "violet")], "M5.5 11.5L7 17L9 12.5L11 17L12.5 11.5 M14.8 17L16.8 11.5L18.8 17",
                 neo="M3 4h5l2 3h4l2-3h5v17H3z M7 12l2 5 3-5 3 5 2-5"),
    # archives, documents, media
    "archive": icon("Archive", [(rect(4, 2.5, 16, 19), "gold")] + [(rect(x, y, 2.6, 2.4), "cream") for x, y in ((9.4, 3), (12, 5.4), (9.4, 7.8), (12, 10.2))] + [(rect(9.5, 14, 5, 4.5), "slate")],
                    jb="archive", neo="M4 3h16v18H4z M12 3v2 M10 7h1 M13 10h1 M10 14h4v4h-4z"),
    "diskimage": icon("Disk image", [(ngon(12, 12, 10), "grey"), (ngon(12, 12, 4.4), "violet"), (ngon(12, 12, 1.4), "ink")],
                      neo="M8 3h8l5 5v8l-5 5H8l-5-5V8z M10 10h4v4h-4z"),
    "pdf": icon("PDF", page("red"), "M11.5 8.5L12.5 13L7.5 18 M12.5 13L17 16.2 M9.5 15.6L16.5 15.4"),
    "word": icon("Word document", page("blue"), "M7.5 11L9.5 17.5L12 12.5L14.5 17.5L16.5 11"),
    "spreadsheet": icon("Spreadsheet", page("green"), "M8.8 11L15.2 18 M15.2 11L8.8 18"),
    "slides": icon("Slides", [(rect(2.5, 4, 19, 12.5), "orange"), ("11,16.5 13,16.5 13,19 16.5,22 14,22 12,20.4 10,22 7.5,22 11,19", "grey")], "M7.5 13V10.5 M12 13V7.5 M16.5 13V9.2"),
    "image": icon("Image", [(rect(2.5, 4, 19, 16), "sky"), ("3,19.5 9,10.5 13,15.5 16,12.5 21,19.5", "green"), (ngon(16.5, 8, 1.7, 8), "gold")], jb="image",
                  neo="M3 4h18v16H3z M3 17l6-6 4 4 3-3 5 5 M16 8h1"),
    "audio": icon("Audio", [("8.6,5 20.5,2.5 20.5,6.5 8.6,9", "pink"), (rect(8.6, 6, 1.8, 12), "pink"), (rect(18.7, 4, 1.8, 12), "pink"), (ngon(6.7, 18.3, 3.3, 8), "violet"), (ngon(16.8, 16.3, 3.3, 8), "violet")],
                  neo="M9 18V6l11-3v13 M4 16.5h5V21H4z M15 14.5h5V19h-5z"),
    "video": icon("Video", [(rect(2.5, 4.5, 19, 15), "violet"), ("9.5,8 16.5,12 9.5,16", "cream")], neo="M3 5h18v14H3z M10 9l5 3-5 3z"),
    "font": icon("Font", [("10,3 14,3 21,21 17,21 12,8 7,21 3,21", "grey"), (rect(8, 14.2, 8, 2.6), "red")], jb="font", neo="M4 20L12 4l8 16 M7 14.5h10"),
    # data and settings
    "database": icon("Database", [(disc(2), "violet"), (disc(9.4), "sky"), (disc(16.8), "teal")], neo="M4 3h16v5H4z M4 9.5h16v5H4z M4 16h16v5H4z"),
    "model": icon("Trained model", [(ngon(*c, 8), h) for c, h in (((4.5, 6, 3), "sky"), ((4.5, 18, 3), "sky"), ((12, 12, 3.4), "gold"), ((19.5, 6, 3), "red"), ((19.5, 18, 3), "red"))],
                  lines=[("M4.5 6L12 12L19.5 6 M4.5 18L12 12L19.5 18", "grey")], neo="M3 4h3v3H3z M3 17h3v3H3z M10.5 10.5h3v3h-3z M18 4h3v3h-3z M18 17h3v3h-3z M6 7l4.5 3.5 M6 17l4.5-3.5 M18 7l-4.5 3.5 M18 17l-4.5-3.5"),
    "xml": icon("XML", [(CHEVRON, "orange"), (mirror(CHEVRON), "orange"), (ngon(12, 12, 2, 4), "gold")], jb="xml", neo="M8 5l-6 7 6 7 M16 5l6 7-6 7 M12 11v2"),
    "code": icon("Other code", [(CHEVRON, "grey"), (mirror(CHEVRON), "grey"), ("12.8,4 15,4 11.2,20 9,20", "sky")], neo="M7 6l-5 6 5 6 M17 6l5 6-5 6 M14 4l-4 16"),
    "settings": icon("Settings", [(clay.gear(), "grey"), (ngon(12, 12, 3.4, 8), "ink")], jb="config", neo="M9 3h6l1 3 3-1 3 5-3 2 3 2-3 5-3-1-1 3H9l-1-3-3 1-3-5 3-2-3-2 3-5 3 1z M10.5 10.5h3v3h-3z"),
    "editorconfig": icon("EditorConfig", [(rect(2.5, y, 19, 2), "slate") for y in (5, 11, 17)] + [(ngon(x, y, 2.9, 8), h) for x, y, h in ((8, 6, "gold"), (16, 12, "sky"), (10, 18, "red"))],
                         jb="editorConfig", neo="M2 6h4 M10 6h12 M6 4h4v4H6z M2 12h12 M18 12h4 M14 10h4v4h-4z M2 18h6 M12 18h10 M8 16h4v4H8z"),
    "env": icon("Environment", page("gold"), "M15 10.5H10.5L9 11.8V12.8L15 14.6V16L13.5 17.5H9 M12 9V19", neo="M18 7l-2-2H9L6 7.5v2L18 14v3l-3 2.5H8L6 17 M12 2v20"),
    "lock": icon("Lock file", [("6.5,11.5 6.5,6 9.3,2.8 14.7,2.8 17.5,6 17.5,11.5 14.6,11.5 14.6,7 13.4,5.6 10.6,5.6 9.4,7 9.4,11.5", "grey"), (rect(4, 11, 16, 10.5), "gold")], "M12 15V17.5"),
    "log": icon("Log", page("teal"), "M8 11H8.5 M11.5 11H16 M8 14.5H8.5 M11.5 14.5H16 M8 18H8.5 M11.5 18H14.5"),
    "key": icon("Key", [("11,10.4 22,10.4 22,16.5 19.3,16.5 19.3,13.6 17.5,13.6 17.5,16 14.8,16 14.8,13.6 11,13.6", "gold"), (ngon(7, 12, 5.4), "gold"), (ngon(7, 12, 2, 8), "ink")],
                neo="M4 8h6l2 4-2 4H4l-2-4z M12 12h10v4 M17.5 12v3"),
    "certificate": icon("Certificate", [(rect(2.5, 3.5, 19, 13), "sky"), ("13.5,16 19.5,16 19.5,22.5 16.5,20.5 13.5,22.5", "red"), (ngon(16.5, 14.5, 3.9, 8), "gold")], "M6 7.5H17 M6 11H10",
                        neo="M12 16H3V4h18v12 M7 8h9 M14 13h5v5h-5z M14.5 18v4l2-1.5 2 1.5v-4"),
    "license": icon("Licence", [(rect(11, 3, 2, 17), "grey"), (rect(3.5, 5, 17, 2), "grey"), (rect(6.5, 19.5, 11, 2.3), "grey"), ("1.5,14 5,7.5 8.5,14 7,16.3 3,16.3", "gold"), ("15.5,14 19,7.5 22.5,14 21,16.3 17,16.3", "gold")],
                    neo="M12 3v18 M7 21h10 M5 6h14 M5 6l-3 8h6z M19 6l-3 8h6z"),
    "backup": icon("Backup", [(ngon(12, 12, 10), "slate")], "M12 6.5V12.5L16 15", neo="M4 5v5h5 M4 10l4-6h8l5 5v6l-5 6H9l-4-4 M12 8v5l3 2"),
    "diff": icon("Diff or patch", [(plus(12, 8, 6, 1.8), "green"), (rect(6, 18, 12, 3.4), "red")], jb="patch", neo="M12 3v11 M6.5 8.5h11 M6.5 20h11"),
    "rst": icon("reStructuredText", page("blue"), "M8 10.5H16 M8 13.2H16 M8 18H13", neo="M5 4h14 M5 8h14 M5 14h9 M5 19h12"),
    # build tools and scripts
    "make": icon("Makefile", [("9.5,8 13.5,8 13.5,22 9.5,22", "orange"), ("3,3.5 15,3 20.5,7.5 20.5,10 15,9 3,9.5", "grey")], neo="M3 4h12l5 4v2H3z M10 10v11h3V10"),
    "cmake": icon("CMake", [("11.5,2 11.5,13 2,21", "blue"), ("12.5,2 22,21 12.5,14", "red"), ("3.5,22 12,15.2 20.5,22", "green")], neo="M12 3L2 21h20z M12 3v10 M12 13l-9 8 M12 13l9 8"),
    "gradle": icon("Gradle", [("1.5,20 2,11.5 6,7.5 13.5,7.5 16.5,4 20.5,4 22.5,6.5 21.5,9 19.8,8 18,12 17.5,20 13.8,20 13.5,16 9,16 8.5,20", "teal")], jb="gradle"),
    "powershell": icon("PowerShell", [("6,4 22.5,4 18,20 1.5,20", "blue")], "M9.5 8L13 12L7 16 M12.5 16H15.5"),
    "batch": icon("Batch file", [(rect(2.5, 3.5, 19, 17), "slate")], "M6 8L10 16 M13 8.5L17 12L13 15.5"),
    "terraform": icon("Terraform", [("2,2.5 8.3,6 8.3,13 2,9.5", "violet"), ("9,6.5 15.3,10 15.3,17 9,13.5", "violet"), ("16,10 22,6.5 22,13.5 16,17", "blue"), ("9,14.8 15.3,18.3 15.3,23 9,19.8", "violet")], jb="terraform"),
    "hcl": icon("HCL", [("3,7 9.5,3 9.5,21 3,17", "grey"), ("21,7 14.5,3 14.5,21 21,17", "grey"), (rect(9.5, 10, 5, 4), "violet")]),
    "bicep": icon("Bicep", [("4,3 10,3 11,8.5 9.5,12 14,9.5 19.5,11.5 21.5,16 17.5,21 6,21 2.5,15", "orange")], "M9.5 12L12 15"),
    "helm": icon("Helm", [(clay.gear(8, 12, 12, 11, 7.6), "blue"), (ngon(12, 12, 5), "cream"), (ngon(12, 12, 2, 8), "blue")], neo="M8 6h8l3 3v6l-3 3H8l-3-3V9z M12 1v5 M12 18v5 M1 12h4 M19 12h4 M12 11v2"),
    "puppet": icon("Puppet", [(rect(3, 2, 7, 6.5), "gold"), (rect(14, 8.8, 7, 6.5), "gold"), (rect(3, 15.5, 7, 6.5), "gold")], lines=[("M8 5L17 12L8 19", "gold")]),
    "gitlab": icon("GitLab", [("12,22 1.8,13 5,2.5 8.3,10 15.7,10 19,2.5 22.2,13", "orange"), ("12,22 8.3,10 15.7,10", "red")]),
    "heroku": icon("Heroku", [(rect(4, 2, 16, 20), "violet")], "M8.5 6V12.5L13 11.5L15.5 13V18 M8.5 15V18.5L10.5 16.8"),
    "nix": icon("Nix", [(bar(0), "sky"), (bar(60), "blue"), (bar(120), "sky")], neo="M2 12h20 M7 3l10 18 M17 3L7 21"),
    "vsproject": icon("Visual Studio project", [("16.5,1.8 22,4.5 22,19.5 16.5,22.2", "violet"), ("16.5,1.8 16.5,8 6,16.5 3.5,17.5 1.8,16 1.8,14", "violet"), ("16.5,22.2 16.5,16 6,7.5 3.5,6.5 1.8,8 1.8,10", "violet")],
                      neo="M17 3l4 2v14l-4 2L4 8 2 9v6l2 1z"),
    # web
    "react": icon("React", [(ngon(12, 12, 2.3, 8), "sky")], lines=[(orbit(a), "sky") for a in (0, 60, 120)], neo=orbit(0) + orbit(60) + orbit(120), thin=True),
    "vue": icon("Vue", [("1,3 5.7,3 12,14 18.3,3 23,3 12,22", "green"), ("6.5,3 9.8,3 12,7 14.2,3 17.5,3 12,12.5", "blue")], neo="M2 4l10 17L22 4 M8 4l4 7 4-7"),
    "svelte": icon("Svelte", [(SWOOP, "orange"), (turn(SWOOP), "red")], neo="M18 8l-2-4h-4L6 8v3l3 2 6-2 3 2v3l-6 4H8l-2-4"),
    "astro": icon("Astro", [("12,1.8 19.5,19 14.8,17 9.2,17 4.5,19", "violet"), ("9.8,18.5 14.2,18.5 12,23", "orange")]),
    "sass": icon("Sass", [(ngon(12, 12, 10.2), "pink")], "M16.5 8L14.5 6.5H10.5L8 8.5V10L15 13.5V15.5L12.5 17.5H10L8 16", neo="M18 6l-3-2H9L5 7v3l12 5v2l-4 3H8l-3-3"),
    "graphql": icon("GraphQL", [(ngon(x, y, 2.2, 8), "pink") for x, y in ((12, 3), (20, 7.5), (20, 16.5), (12, 21), (4, 16.5), (4, 7.5))],
                    lines=[("M12 3L20 7.5V16.5L12 21L4 16.5V7.5Z M12 3L20 16.5H4Z", "pink")], jb="graphql", neo="M12 3l8 4.5v9L12 21l-8-4.5v-9z M12 3l8 13.5H4z"),
    "prisma": icon("Prisma", [("10,1.8 20.5,17.5 8.5,22 3.5,15", "blue"), ("10,1.8 20.5,17.5 8.5,22", "sky")]),
    "eslint": icon("ESLint", [(HEX, "violet"), ("12,6.8 16.5,9.4 16.5,14.6 12,17.2 7.5,14.6 7.5,9.4", "cream")]),
    "prettier": icon("Prettier", [(rect(x, y, w, 2.6), h) for x, y, w, h in ((2.5, 3, 11, "teal"), (15, 3, 6.5, "gold"), (2.5, 7.8, 5, "red"), (9, 7.8, 12.5, "violet"), (2.5, 12.6, 13, "gold"), (17, 12.6, 4.5, "teal"), (2.5, 17.4, 8, "violet"), (12, 17.4, 6, "red"))],
                     neo="M3 5h8 M16 5h5 M3 10h3 M11 10h10 M3 15h10 M18 15h3 M3 20h6 M14 20h4"),
    "stylelint": icon("Stylelint", [("1.5,3 9,5.5 9,10 3.5,8.5", "grey"), ("22.5,3 15,5.5 15,10 20.5,8.5", "grey"), ("9.7,5 14.3,5 14.3,11 12,22.5 9.7,11", "sky")]),
    "coffeescript": icon("CoffeeScript", [("5,6.5 19,6.5 17.5,22 6.5,22", "cream"), (rect(3.8, 3, 16.4, 3.2), "orange"), ("5.5,11 18.5,11 18,16.5 6,16.5", "orange")], neo="M4 4h16v3H4z M5 7l2 14h10l2-14 M6 13h12"),
    "bun": icon("Bun", [("1.8,13 4,8 9,4.5 15,4.5 20,8 22.2,13 20,18 15,20.5 9,20.5 4,18", "cream")], marks="M8 11.5V13 M16 11.5V13 M10 15.5L12 17L14 15.5", neo="M2 13l3-6 5-3h4l5 3 3 6-3 5-4 2H9l-4-2z M8 12v1 M16 12v1 M10.5 16h3"),
    "phoenix": icon("Phoenix", [("1.5,5 9,7 14.5,12 20,11.5 22.5,15 16.5,16.5 18.5,21 11,19 5,13.5", "orange")]),
    # languages
    "kotlin": icon("Kotlin", [("3,3 21,3 12,12 21,21 3,21", "violet"), ("3,3 12.5,3 3,12.5", "orange")]),
    "swift": icon("Swift", [(SQUARE, "orange"), ("5,6.5 11,11.5 8,7 14,11.5 13.2,6 17.5,11 17.8,15 19.3,18 16,17 11,18 5,14.5 11,15", "cream")], neo="M3 5l9 7-5-7 9 7-1-7 5 7v5l2 4-4-1-6 1-7-4"),
    "ruby": icon("Ruby", [("2,10 22,10 12,21.5", "red"), ("6,4 18,4 22,10 2,10", "orange")], neo="M6 4h12l4 6-10 11L2 10z M2 10h20 M8 10l4 10 4-10"),
    "php": icon("PHP", [("1.5,12 5,7 10,5 14,5 19,7 22.5,12 19,17 14,19 10,19 5,17", "violet")], "M9 9L6 12L9 15 M12.5 9.5L13.8 8.5H15.8L17 9.8V11L14.8 12.5V13.2 M14.8 15.8V15.9", neo="M8 7l-5 5 5 5 M13 8l2-2h3l2 2v2l-4 3v2 M16 19v.1"),
    "dart": icon("Dart", [("6,5.5 14,2 22,10 22,20 18,20", "sky"), ("2,12.5 6,5.5 18,20 10.5,22", "teal")]),
    "scala": icon("Scala", [(pts(f"5,{y + 2} 19,{y - .5} 19,{y + 4} 5,{y + 6.5}"), "red") for y in (2, 8.7, 15.4)], neo="M5 6l14-3 M5 12l14-3 M5 18l14-3 M5 22l14-3"),
    "groovy": icon("Groovy", [(star(12, 12.5, 11, 5), "sky")], jb="groovy"),
    "clojure": icon("Clojure", [("12,2 17,3.3 20.7,7 22,12 20.7,17 17,20.7 12,22", "green"), ("12,2 7,3.3 3.3,7 2,12 3.3,17 7,20.7 12,22", "blue")], "M9 7.5H10.8L15.5 16.5 M12.2 11.5L9 16.5"),
    "perl": icon("Perl", [("12,1.8 13.5,7 19,11 20.5,16 17,21.5 7,21.5 3.5,16 5,11 10.5,7", "blue")], "M12 10V18.5 M8.5 12.5L7.8 16L9 18.5 M15.5 12.5L16.2 16L15 18.5", jb="perl", neo="M12 2l1 5 6 5v5l-4 4H9l-4-4v-5l6-5z M12 11v10"),
    "lua": icon("Lua", [(ngon(10.8, 13.2, 9.2), "blue"), (ngon(14, 10, 2.6, 8), "cream"), (ngon(20.3, 3.8, 2.4, 8), "sky")], neo="M7 5h8l4 4v8l-4 4H7l-4-4V9z M12 9h3v3h-3z M20 3h1v1h-1z"),
    "luau": icon("Luau", [("6.5,1.8 22.2,6.5 17.5,22.2 1.8,17.5", "sky"), ("13.2,7 17.6,8.3 16.3,12.7 11.9,11.4", "cream")]),
    "haskell": icon("Haskell", [("1.5,4 5.5,4 10.5,12 5.5,20 1.5,20 6.5,12", "violet"), ("7.5,4 11.5,4 21.5,20 17.5,20 14.4,15 11.5,20 7.5,20 12.5,12", "pink"), (rect(16.5, 8.5, 6, 2.2), "violet"), (rect(19, 12.8, 3.5, 2.2), "violet")],
                    neo="M2 4l5 8-5 8 M8 4l10 16 M13 12l-5 8 M17 9h5 M19 14h3"),
    "elixir": icon("Elixir", [("13,1.5 17.5,8.5 19.5,14.5 17,20.5 12,22.5 7,20.5 4.8,15 7.5,8", "violet")], "M9 13L8.8 16L10.5 18.3"),
    "erlang": icon("Erlang", [(rect(2.5, 4, 19, 16), "red")], "M8 12H16.5L15 8.5L12.8 7.3H10.5L8 9.5V14L10.5 16.7H13.5L16 15"),
    "elm": icon("Elm", [("3.8,2.5 20.2,2.5 12,10.7", "teal"), ("2.5,3.8 10.7,12 2.5,20.2", "slate"), ("21.5,3.8 21.5,20.2 13.3,12", "gold"), ("12,13.3 20.2,21.5 3.8,21.5", "green")], neo="M3 3h18v18H3z M3 3l18 18 M21 3L3 21"),
    "gleam": icon("Gleam", [(star(12, 12.8, 11.4, 6.2), "pink")], "M9.3 12.2V12.8 M14.7 12.2V12.8 M10.8 15.6H13.2"),
    "ocaml": icon("OCaml", [("2,20.5 2.5,12 5.5,7.5 8.5,12 11.5,7.5 15,12.5 17,11 18,4.5 22.5,5 22,8 20.5,8.5 19.5,16 18.5,20.5 15.5,20.5 15,16.5 6,16.5 5,20.5", "orange")]),
    "julia": icon("Julia", [(ngon(12, 6.8, 4.7), "green"), (ngon(6.2, 16.8, 4.7), "red"), (ngon(17.8, 16.8, 4.7), "violet")], neo="M10 3h4l2 2v3l-2 2h-4L8 8V5z M5 13h3l2 2v3l-2 2H5l-2-2v-3z M16 13h3l2 2v3l-2 2h-3l-2-2v-3z"),
    "nim": icon("Nim", [("1.8,6 7,10 12,4 17,10 22.2,6 19,19.5 5,19.5", "gold")]),
    "zig": icon("Zig", [("2.5,5 16,5 21.5,2.5 10,16.5 21.5,16.5 21.5,19.5 8,19.5 2.5,22 14,8 2.5,8", "gold")], neo="M4 5h16L4 19h16"),
    "crystal": icon("Crystal", [("7,2 18.5,4 22.2,14 15,21.8 4.5,19.5 1.8,9", "slate"), ("8,7.5 18,8.5 12,17", "cream")]),
    "odin": icon("Odin", [(ngon(12, 12, 10.2), "blue"), (ngon(12, 12, 5.6), "cream"), (ngon(12, 12, 2.4, 8), "blue")], neo="M8 3h8l5 5v8l-5 5H8l-5-5V8z M7 17L17 7"),
    "v": icon("V", [("1.8,4 7.5,3.3 12,16 12,21 9,21", "blue"), ("22.2,4 16.5,3.3 12,16 12,21 15,21", "sky")], neo="M3 4l8 16h2l8-16"),
    "vyper": icon("Vyper", [("1.8,4 7,4 12,12.3 9.4,16.6", "violet"), ("22.2,4 17,4 12,12.3 14.6,16.6", "violet"), ("9,18.2 12,13.4 15,18.2 12,23", "slate")]),
    "solidity": icon("Solidity", [(HUMP, "slate"), (turn(HUMP), "grey")], neo="M8 3h8l3 5H8L5 8z M16 21H8l-3-5h11l3 0z M8 8l4 4 M16 16l-4-4"),
    "cairo": icon("Cairo", [("12,3 12,20.5 1.8,20.5", "orange"), ("12,3 22.2,20.5 12,20.5", "red")], "M8 13H16"),
    "roc": icon("Roc", [("2.5,2.5 14,5.5 21.5,11.5 12,12.5", "violet"), ("12,12.5 21.5,11.5 7,22", "blue")]),
    "ballerina": icon("Ballerina", [("4,2 11,6 11,13 4,9", "teal"), ("20,2 13,6 13,13 20,9", "teal"), ("4,11.5 11,15.5 11,22 4,22", "sky"), ("20,11.5 13,15.5 13,22 20,22", "sky")]),
    "tcl": icon("Tcl", [("20,1.8 21.8,8 15,17 9,20 7,15 12,6", "blue")], lines=[("M4 22L10 14", "gold")], glyph="M10.5 15.5L17 7"),
    "fsharp": icon("F#", [("11.3,2 11.3,8 7.3,12 11.3,16 11.3,22 1.3,12", "sky"), ("12.7,2 22.7,12 12.7,22 12.7,16 16.7,12 12.7,8", "blue"), ("11.3,9.8 11.3,14.2 9.1,12", "blue")], neo="M11 3l-9 9 9 9 M13 3l9 9-9 9 M12 10v4"),
    "objc": icon("Objective-C", [(BRACKET, "blue"), (mirror(BRACKET), "blue")], lines=[("M14.8 9.5L13.3 8H10.7L9.2 9.5V14.5L10.7 16H13.3L14.8 14.5", "sky")], neo="M7 4H3v16h4 M17 4h4v16h-4 M15 9h-5v6h5"),
    "fortran": icon("Fortran", [(SQUARE, "violet")], "M8.5 17.5V6.8H16.5 M8.5 12H14"),
    "assembly": icon("Assembly", [(rect(5.5, 5.5, 13, 13), "teal"), (rect(9.3, 9.3, 5.4, 5.4), "cream")], lines=[("M9 2.5V21.5 M15 2.5V21.5 M2.5 9H21.5 M2.5 15H21.5", "grey")],
                     neo="M6 6h12v12H6z M9 2v3 M15 2v3 M9 19v3 M15 19v3 M2 9h3 M2 15h3 M19 9h3 M19 15h3"),
    "cue": icon("CUE", [(ngon(12, 12, 10.2), "blue")], "M12.5 8.8L11 7.5H8.8L7 9.3V14.7L8.8 16.5H11L12.5 15.2 M18 8H15V16H18 M15 12H17.3"),
    "kdl": icon("KDL", [(SQUARE, "gold")], "M8.5 7V17 M15.5 7L10 12L15.5 17"),
    "proto": icon("Protocol Buffers", [("8,4.5 11.5,4.5 6.5,12 1.8,12", "red"), ("1.8,12 6.5,12 11.5,19.5 8,19.5", "gold"), ("16,4.5 12.5,4.5 17.5,12 22.2,12", "green"), ("22.2,12 17.5,12 12.5,19.5 16,19.5", "blue")], neo="M10 5l-7 7 7 7 M14 5l7 7-7 7 M8 12h8"),
    "surrealql": icon("SurrealQL", [("12,1.5 21,6.5 21,11 12,6 3,11 3,6.5", "pink"), ("12,8.5 18,12 12,15.5 6,12", "violet"), ("12,22.5 3,17.5 3,13 12,18 21,13 21,17.5", "pink")]),
    "metal": icon("Metal", [("2,20 2,4 6.5,4 12,12 17.5,4 22,4 22,20 18,20 18,10.5 12,18.5 6,10.5 6,20", "grey")], neo="M3 20V4l9 11 9-11v16"),
    "wgsl": icon("WGSL", [("1.5,5 13,5 7.2,16", "sky"), ("13.8,6.3 19.5,17 8,17", "blue"), ("15,5 22.8,5 18.9,12", "teal")]),
    "shader": icon("Shader", [(CUBE[0], "gold"), (CUBE[1], "red"), (CUBE[2], "violet")], neo="M12 2l9 5v10l-9 5-9-5V7z M3 7l9 5 9-5 M12 12v10"),
}

GEARS = [(12.9, 17.0, 5.9, 8), (20.0, 10.2, 3.9, 6), (20.6, 19.6, 3.0, 6)]  # x, y, size, teeth


# icon -> the file endings (or whole names, without a leading dot) that get it
FILES = {
    "executable": "exe com appimage AppImage run out elf x86_64 aarch64",
    "installer": "deb rpm msi msix appx pkg apk aab ipa snap flatpak flatpakref whl gem vsix crx xpi",
    "library": "so dll dylib a lib",
    "binary": "bin o obj pyc pyo pyd pdb dat rlib rmeta npy npz pkl pickle joblib parquet feather arrow",
    "javaclass": "class", "jar": "jar war ear", "wasm": "wasm wat",
    "archive": "zip tar gz tgz bz2 tbz2 xz txz zst 7z rar lz lz4 lzma br cab cpio",
    "diskimage": "iso img dmg vhd vhdx vmdk qcow2 vdi",
    "pdf": "pdf ps eps", "word": "doc docx docm dotx odt rtf pages", "spreadsheet": "xls xlsx xlsm xltx ods numbers", "slides": "ppt pptx pptm potx odp",
    "image": "avif bmp gif heic heif icns ico j2k jfif jp2 jpeg jpg jxl png psd ai xcf qoi svg tif tiff webp",
    "audio": "aac aiff flac m4a mid midi mka mp3 ogg opus wav wma wv", "video": "avi flv m4v mkv mov mp4 mpeg mpg ogv webm wmv",
    "font": "eot otf ttc ttf woff woff2",
    "database": "accdb db db3 dbf fmp fp7 frm gdb ib ldf mdb mdf myd myi rdata RData rds sav sdf sqlite sqlite3 duckdb",
    "model": "pt pth ckpt onnx safetensors gguf ggml tflite keras h5 hdf5 pb mlmodel",
    "xml": "xml xsd xsl xslt plist xaml resx wsdl rss", "code": "handlebars hbs mustache ejs metadata rkt scm lisp el pas vim",
    "settings": "conf cfg cnf ini properties desktop service", "editorconfig": "editorconfig",
    "env": "env envrc env.local env.example env.sample env.development env.production env.test",
    "lock": "lock package-lock.json pnpm-lock.yaml", "log": "log", "key": "key pem ppk pub gpg pgp asc id_rsa id_ed25519",
    "certificate": "crt cer der csr p12 pfx p7b", "license": "LICENSE LICENCE COPYING NOTICE UNLICENSE LICENSE.md LICENSE.txt LICENCE.md LICENCE.txt LICENSE-MIT LICENSE-APACHE",
    "backup": "bak old orig swp", "diff": "diff patch rej", "rst": "rst adoc asciidoc org",
    "make": "Makefile makefile GNUmakefile mk mak justfile Justfile meson.build ninja", "cmake": "CMakeLists.txt cmake",
    "gradle": "gradle gradle.kts gradlew gradlew.bat", "powershell": "ps1 psm1 psd1", "batch": "bat cmd",
    "terraform": "tf tfvars tfstate", "hcl": "hcl", "bicep": "bicep", "puppet": "pp",
    "helm": "helmfile.yaml helmfile.yml Chart.yaml Chart.yml Chart.lock values.yaml values.yml requirements.yaml requirements.yml tpl",
    "gitlab": "gitlab-ci.yml gitlab-ci.yaml", "heroku": "Procfile", "nix": "nix", "vsproject": "sln slnx suo csproj fsproj vbproj vcxproj",
    "react": "jsx tsx cjsx ctsx mjsx mtsx", "vue": "vue", "svelte": "svelte", "astro": "astro", "sass": "sass scss less", "graphql": "gql graphql graphqls",
    "prisma": "prisma", "eslint": "", "prettier": "", "stylelint": "", "coffeescript": "coffee", "bun": "lockb bunfig.toml", "phoenix": "",
    "kotlin": "kt kts", "swift": "swift", "ruby": "rb erb rake gemspec Gemfile Rakefile Podfile", "php": "php phtml", "dart": "dart", "scala": "scala sc sbt",
    "groovy": "groovy Jenkinsfile", "clojure": "clj cljs cljc edn", "perl": "pl pm", "lua": "lua", "luau": "luau", "haskell": "hs lhs cabal",
    "elixir": "eex ex exs heex leex neex", "erlang": "Emakefile app.src erl escript hrl rebar.config xrl yrl", "elm": "elm", "gleam": "gleam", "ocaml": "ml mli mlx",
    "julia": "jl", "nim": "nim nims nimble", "zig": "zig zon", "crystal": "cr ecr", "odin": "odin", "v": "v vsh vv", "vyper": "vy vyi", "solidity": "sol",
    "cairo": "cairo", "roc": "roc", "ballerina": "bal", "tcl": "tcl", "fsharp": "fs fsi fsx", "objc": "m mm", "fortran": "f f90 f95 f03 f08 for",
    "assembly": "s S asm nasm", "cue": "cue", "kdl": "kdl", "proto": "proto", "surrealql": "surql", "metal": "metal", "wgsl": "wgsl",
    "shader": "glsl hlsl vert frag geom comp tesc tese fx shader",
}
# these keep the config-file names Zed already lists for them
KEPT = {"eslint": "eslint.config.js", "prettier": ".prettierrc", "stylelint": ".stylelintrc", "phoenix": "Phoenix templates"}
# drawn earlier but never connected to a file type
CONNECT = {"go": "go mod work", "yaml": "yaml yml", "http": "http rest"}
# exact folder names that get the gears
SPECIAL_FOLDERS = ("src source lib libs include test tests __tests__ spec node_modules vendor venv .venv env target build dist out bin obj "
                   ".git .github .gitlab .vscode .idea .zed .config config scripts docker __pycache__ .cache coverage migrations").split()


def outline(points):
    return "M" + "L".join(f"{x:.2f} {y:.2f}" for x, y in points) + "Z"


def in_clay(d):
    lines = "".join(f'<path d="{p}" fill="none" stroke="{HUES[h][0]}" stroke-width="1.7" stroke-linejoin="round"/>' for p, h in d["lines"])
    return clay.wrap(lines + "".join(clay.fan(p, HUES[h][0]) for p, h in d["parts"]) + (clay.glyph(d["glyph"]) if d["glyph"] else "")
                     + (f'<path d="{d["marks"]}" fill="none" stroke="{HUES["ink"][0]}" stroke-width="1.6"/>' if d["marks"] else ""))


def neon(path, hue, width=2.2):
    _, lead, echo, _ = HUES[hue]
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="-1 -1 26 26" fill="none" stroke-linecap="square" stroke-linejoin="miter">'
            f'<path d="{path}" transform="translate(-1.1 -0.8)" stroke="{echo}" stroke-width="1.6" stroke-opacity="0.45"/>'
            f'<path d="{path}" stroke="{lead}" stroke-width="{width}"/></svg>')


def in_neo(d):
    path = d["neo"] or " ".join([outline(p) for p, h in d["parts"] if h != "cream" or len(d["parts"]) == 1 or not d["glyph"]] + [p for p, _ in d["lines"]] + ([d["glyph"]] if d["glyph"] else []))
    return neon(path, d["parts"][0][1], 1.5 if d["thin"] else 2.2)


def jb_wrap(body, extra=""):
    return f'<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">{extra}<g transform="scale(.66667)">{body}</g></svg>\n'


def in_jetbrains(d):
    if d["jb"]:
        for name in (d["jb"] + "_dark", d["jb"]):
            if (SRC / f"{name}.svg").exists():
                return (SRC / f"{name}.svg").read_text()
        sys.exit(f"icons-src/jetbrains/{d['jb']}.svg is missing")
    colour = lambda h: HUES[h][3]
    body = "".join(f'<path d="{p}" stroke="{colour(h)}" stroke-width="1.4" stroke-linejoin="round"/>' for p, h in d["lines"])
    for p, h in d["parts"]:
        fill = clay.mix(colour(h), "#1E1F22", .74)
        body += f'<path d="{outline(p)}" fill="{fill}" stroke="{colour(h)}" stroke-width="1.45" stroke-linejoin="round"/>'
    if d["glyph"] or d["marks"]:
        body += f'<path d="{d["glyph"] or d["marks"]}" stroke="{colour(d["parts"][0][1])}" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>'
    return jb_wrap(body)


def special_folder(style, plain):
    """The style's own folder with three gears of different sizes in the bottom right corner."""
    body = ""
    for (x, y, r, teeth), hue in zip(GEARS, ("red", "sky", "green")):
        path, hole = outline(clay.gear(teeth, x, y, r, r * .72)), outline(ngon(x, y, r * .3, 8))
        colour = HUES[hue][{"clay": 0, "neo": 1, "jetbrains": 3}[style]]
        body += (f'<path d="{path}" fill="#1b1c1e" stroke="#1b1c1e" stroke-width="2.2" stroke-linejoin="round"/>'
                 f'<path d="{path}" fill="{colour}"/><path d="{hole}" fill="#1b1c1e"/>')
    scale = ' transform="scale(.66667)"' if style == "jetbrains" else ""
    return re.sub(r"</svg>\s*$", f"<g{scale}>{body}</g></svg>\n", plain)


def build(out):
    for style, draw in (("clay", in_clay), ("neo", in_neo), ("jetbrains", in_jetbrains)):
        (out / style).mkdir(parents=True, exist_ok=True)
        for name, d in ICONS.items():
            (out / style / f"{name}.svg").write_text(draw(d))
        (out / style / "folder_special.svg").write_text(special_folder(style, (HERE / "icons" / style / "folder.svg").read_text()))


if __name__ == "__main__":
    build(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "icons")
    print(f"{len(ICONS) + 1} icons in each of 3 styles")
