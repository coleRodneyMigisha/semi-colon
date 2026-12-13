"""semi-colon file icons, in the two-tone clay style of logo B.
Every icon has its own silhouette (the shape of the language's logo or the thing the file is), cut from straight-edged
convex facets: each part is fanned from a centre point into shaded triangles with soft cream seams, parts in two hues,
a cream glyph where it helps. 24x24 grid, no glow, no round fills.
Usage: make_clay_icons.py [out_dir] writes <out_dir>/*.svg and contact_sheet.html beside this file."""
import math
import sys
from pathlib import Path

HERE = Path(__file__).parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "icons"
CREAM, SEAM = "#fbf4e6", "#000000"
DEEPEN = 0.04  # how much black goes into every hue: deep, saturated clay instead of pastel
SHADES = [0.14, -0.04, 0.22, -0.09]


def mix(a, b, t):
    x = [int(a[i:i + 2], 16) for i in (1, 3, 5)]
    y = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(p + (q - p) * t):02x}" for p, q in zip(x, y))


def clip(points, nx, ny, d):
    """The part of a polygon on the side of the line nx*x + ny*y = d where nx*x + ny*y >= d."""
    out = []
    for i, a in enumerate(points):
        b = points[(i + 1) % len(points)]
        fa, fb = nx * a[0] + ny * a[1] - d, nx * b[0] + ny * b[1] - d
        if fa >= 0:
            out.append(a)
        if fa * fb < 0:
            t = fa / (fa - fb)
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    return out


def fan(points, hue, centre=None):
    """One clay part: the JetBrains-clean silhouette in two tones, light from the top left.
    (Kept under its old name; `centre` is no longer used.)"""
    hue = mix(hue, "#000000", DEEPEN)
    light, dark = mix(hue, "#ffffff", 0.10), mix(hue, "#000000", 0.20)
    cx = sum(p[0] for p in points) / len(points)
    cy = sum(p[1] for p in points) / len(points)
    def poly(pts, colour):
        text = " ".join(f"{x:.2f},{y:.2f}" for x, y in pts)
        return f'<polygon points="{text}" fill="{colour}" stroke="{colour}" stroke-width="1" stroke-linejoin="round"/>'
    out = poly(points, light)
    shaded = clip(points, 0.55, 0.83, 0.55 * cx + 0.83 * cy)
    if len(shaded) >= 3 and len(points) > 3:
        out += poly(shaded, dark)
    return out


def rect(x, y, w, h):
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]


def glyph(path):
    common = 'fill="none" stroke-linecap="square" stroke-linejoin="miter"'
    return (f'<g transform="translate(.3 .5)" opacity=".3"><path d="{path}" {common} stroke="#15161a" stroke-width="1.6"/></g>'
            f'<path d="{path}" {common} stroke="{CREAM}" stroke-width="1.5"/>')


def gear(teeth=8, cx=12, cy=12, outer=10.6, inner=8.0):
    pts = []
    for i in range(teeth):
        a = 2 * math.pi * i / teeth
        w = math.pi / teeth
        for ang, r in ((a - w * .55, inner), (a - w * .3, outer), (a + w * .3, outer), (a + w * .55, inner)):
            pts.append((cx + r * math.sin(ang), cy - r * math.cos(ang)))
    return pts


HEX = [(12, 1.5), (21.5, 6.8), (21.5, 17.2), (12, 22.5), (2.5, 17.2), (2.5, 6.8)]
SHIELD = [(3.5, 2.5), (20.5, 2.5), (19, 19.5), (12, 22), (5, 19.5)]
mirror = lambda pts: [(24 - x, y) for x, y in pts][::-1]
LEFT_BRACE = [rect(5.5, 3, 5.5, 3), rect(3.8, 6, 3.2, 4.5), rect(1.2, 10.5, 2.8, 3), rect(3.8, 13.5, 3.2, 4.5), rect(5.5, 18, 5.5, 3)]

# name: (label, files, parts [(points, hue, centre)], glyph path, extra svg)
ICONS = {
    "python": ("Python", ".py",
               [([(8, 1.5), (15, 1.5), (17, 3.5), (17, 10), (15, 12), (8.5, 12), (8.5, 14.5), (3.5, 14.5), (1.5, 12.5), (1.5, 7), (3.5, 5), (8, 5)], "#6fb0e0", (9, 8)),
                ([(16, 22.5), (9, 22.5), (7, 20.5), (7, 14), (9, 12), (15.5, 12), (15.5, 9.5), (20.5, 9.5), (22.5, 11.5), (22.5, 17), (20.5, 19), (16, 19)], "#e0b04a", (15, 16))],
               None, '<path d="M11 3.5h1.6 M11.4 20.5h1.6" stroke="#fbf4e6" stroke-width="2"/>'),
    "javascript": ("JavaScript", ".js .mjs .cjs", [([(3, 3), (21, 3), (21, 19), (19, 21), (3, 21)], "#e0b04a", None)],
                   "M10.5 8V15L9 16.8H7 M17.5 8.2H15L14 9.6V11L15 12.4H16.8L17.8 13.8V15.2L16.8 16.6H14", ""),
    "typescript": ("TypeScript", ".ts .mts", [([(5, 3), (21, 3), (21, 21), (3, 21), (3, 5)], "#6fb0e0", None)],
                   "M5.5 8H11.5 M8.5 8V17 M18 8.2H15L14 9.6V11L15 12.4H17L18 13.8V15.2L17 16.6H14", ""),
    "c": ("C", ".c .h", [(HEX, "#6fb0e0", None)], "M16 9.2L14 7.5H10L8 9.5V14.5L10 16.5H14L16 14.8", ""),
    "cpp": ("C++", ".cpp .cc .cxx", [(HEX, "#b394e0", None)], "M12.5 9.2L11 7.8H8.5L7 9.5V14.5L8.5 16.2H11L12.5 14.8 M14.2 12H19 M16.6 9.6V14.4", ""),
    "csharp": ("C#", ".cs", [(HEX, "#c9b0ee", None)], "M11.5 9.2L10 7.8H8L6.5 9.5V14.5L8 16.2H10L11.5 14.8 M14 8.5V15.5 M17 8.5V15.5 M12.8 10.5H18.5 M12.8 13.5H18.5", ""),
    "rust": ("Rust", ".rs", [(gear(), "#ff8a7a", (12, 12))], "M9.5 16.5V7.5H13L15 9.2V11L13 12.6H9.5 M12.8 12.6L15 16.5", ""),
    "java": ("Java", ".java",
             [([(3, 10), (16, 10), (16, 15), (13.5, 19.5), (5.5, 19.5), (3, 15)], "#ec6a5a", None),
              ([(16, 11.5), (21.5, 11.5), (21.5, 16.5), (15.5, 16.5), (15.5, 14.5), (19.5, 14.5), (19.5, 13.5), (16, 13.5)], "#e0b04a", (19, 14)),
              ([(2, 21), (18, 21), (16.5, 22.8), (3.5, 22.8)], "#6fb0e0", None),
              ([(6.5, 2.5), (8.5, 4.5), (7, 6.2), (8.5, 8), (5.5, 6.2), (7, 4.5)], "#ff8a7a", None),
              ([(11, 2.5), (13, 4.5), (11.5, 6.2), (13, 8), (10, 6.2), (11.5, 4.5)], "#ff8a7a", None)], None, ""),
    "go": ("Go", ".go",
           [([(8, 4), (18, 4), (22, 8), (22, 16), (18, 20), (8, 20), (5, 16), (5, 8)], "#5fb8b0", None),
            (rect(1.2, 8.5, 3.2, 1.6), "#85d0c8", None), (rect(1.8, 13, 2.6, 1.6), "#85d0c8", None)],
           "M17 9.8L15.2 8H11L9 10V14L11 16H15.2L17 14.2V12H13", ""),
    "r": ("R", ".r .R", [([(12, 3.5), (19, 5), (22.5, 9), (22.5, 15), (19, 19), (12, 20.5), (5, 19), (1.5, 15), (1.5, 9), (5, 5)], "#92c4ec", None)],
          "M9 16.5V7.5H13.5L15.5 9.3V11.2L13.5 13H9 M13 13L16 16.5", ""),
    "shell": ("Shell", ".sh .bash",
              [(rect(2.5, 3.5, 19, 3.5), "#5fb8b0", None), (rect(2.5, 7, 19, 13.5), "#7fbf8a", None)], "M6.5 10.5L10.5 13.8L6.5 17 M12.5 17.5H17.5", ""),
    "sql": ("SQL", ".sql",
            [([(3.5, 8), (20.5, 8), (20.5, 18), (17, 21.5), (7, 21.5), (3.5, 18)], "#6fb0e0", None),
             ([(3.5, 8), (7, 3), (17, 3), (20.5, 8), (17, 11), (7, 11)], "#85d0c8", None)], "M5 14L12 16.5L19 14", ""),
    "http": ("HTTP requests", ".http .rest",
             [([(2, 5), (14, 5), (14, 2), (22, 7), (14, 12), (14, 9), (2, 9)], "#ec6a5a", (12, 7)),
              ([(22, 16), (10, 16), (10, 13), (2, 18), (10, 23), (10, 20), (22, 20)], "#5fb8b0", (12, 18))], None, ""),
    "latex": ("LaTeX", ".tex .sty .bib",
              [(rect(3.5, 3, 4.5, 18), "#7fbf8a", None), (rect(8, 3, 12.5, 4.2), "#5fb8b0", None),
               (rect(8, 9.9, 9.5, 4.2), "#7fbf8a", None), (rect(8, 16.8, 12.5, 4.2), "#5fb8b0", None)], None, ""),
    "markdown": ("Markdown", ".md",
                 [([(4, 5), (12, 5), (12, 19), (2, 19), (2, 7)], "#6fb0e0", None), ([(12, 5), (22, 5), (22, 17), (20, 19), (12, 19)], "#92c4ec", None)],
                 "M4.5 16V8L7.3 11.5L10 8V16 M16.5 8V14 M14.6 12.6L16.5 14.8L18.4 12.6", ""),
    "notebook": ("Notebook", ".ipynb",
                 [(rect(6, 2.5, 15, 19), "#ff8a7a", None)] + [(rect(2.5, y, 4.5, 2.6), "#b394e0", None) for y in (5, 9.8, 14.6, 19.4 - 0.1)][:4],
                 "M10 8.5H17 M10 12H17 M10 15.5H14.5", ""),
    "csv": ("CSV / TSV", ".csv .tsv",
            [(rect(2.5, 2.5, 8.5, 8.5), "#7fbf8a", None), (rect(13, 2.5, 8.5, 8.5), "#5fb8b0", None),
             (rect(2.5, 13, 8.5, 8.5), "#5fb8b0", None), (rect(13, 13, 8.5, 8.5), "#7fbf8a", None)], None, ""),
    "json": ("JSON", ".json", [(p, "#e0b04a", None) for p in LEFT_BRACE] + [(mirror(p), "#ec6a5a", None) for p in LEFT_BRACE], None, ""),
    "toml": ("TOML / config", ".toml .ini",
             [([(3, 5), (21, 5), (19, 10), (3, 10)], "#b394e0", None), ([(5, 14), (21, 14), (21, 19), (3, 19)], "#c9b0ee", None)], None, ""),
    "yaml": ("YAML", ".yml .yaml",
             [([(3, 3), (8, 3), (13.5, 12), (10.5, 12)], "#ec6a5a", None), ([(16, 3), (21, 3), (13.5, 12), (10.5, 12)], "#e0b04a", None),
              (rect(10.5, 12, 3, 9.5), "#ec6a5a", None)], None, ""),
    "html": ("HTML", ".html .htm",
             [([(3.5, 2.5), (12, 2.5), (12, 22), (5, 19.5)], "#ec6a5a", None), ([(12, 2.5), (20.5, 2.5), (19, 19.5), (12, 22)], "#e0b04a", None)],
             "M10 8.5L6.8 12L10 15.5 M14 8.5L17.2 12L14 15.5", ""),
    "css": ("CSS", ".css",
            [([(3.5, 3.5), (6, 2), (12, 2), (12, 22.5), (5, 19.5)], "#4a78b0", None), ([(12, 2), (20.5, 2), (19, 19.5), (12, 22.5)], "#b394e0", None)],
            "M10.5 6.5L9.6 17.5 M15.6 6.5L14.7 17.5 M7.4 10.2H17.6 M6.8 14H17", ""),
    "docker": ("Docker", "Dockerfile",
               [([(2, 11), (20, 11), (22, 9.5), (22, 13), (18, 19), (9, 20.5), (3.5, 17)], "#6fb0e0", None)] +
               [(rect(x, y, 3.2, 3.2), "#92c4ec", None) for x, y in ((5, 7.4), (8.6, 7.4), (12.2, 7.4), (8.6, 3.8))], None, ""),
    "git": ("Git", ".git",
            [([(12, 1.5), (22.5, 12), (1.5, 12)], "#ec6a5a", None), ([(1.5, 12), (22.5, 12), (12, 22.5)], "#d9604f", None)],
            "M9 8.5V15.5 M9 13L14.5 10", '<path d="M8 8.5h2M8 15.5h2M13.5 10h2" stroke="#fbf4e6" stroke-width="2"/>'),
}


def wrap(body):
    return '<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24">' + body + "</svg>"


def render(name):
    label, files, parts, glyph_path, extra = ICONS[name]
    body = "".join(fan(pts, hue, centre) for pts, hue, centre in parts)
    return wrap(body + (glyph(glyph_path) if glyph_path else "") + extra)


def folder():
    top, bottom = "#f0c870", "#e0b04a"
    return wrap(fan([(2, 5.5), (9, 4.5), (11, 7), (22, 7.5), (22, 9), (2, 9.5)], top)
                + fan([(2, 9.5), (22, 9), (22, 19.5), (2.5, 20)], bottom)
                + fan([(2, 9.5), (22, 9), (17, 14), (2.2, 14.8)], mix(bottom, "#ffffff", .1)))


def plain_file():
    return wrap(fan([(5, 2.5), (15, 2), (15.5, 8), (5, 12)], "#a3adbf") + fan([(15, 2), (20, 7.5), (15.5, 8)], "#c8cfda")
                + fan([(5, 12), (15.5, 8), (20, 7.5), (19.5, 21.5), (5.5, 22)], "#8a93a6") + glyph("M8.5 14.5H16 M8.5 17.5H14"))


def flat_part(points, hue):
    hue = mix(hue, "#000000", 0.1)
    pts = " ".join(f"{x:.2f},{y:.2f}" for x, y in points)
    return f'<polygon points="{pts}" fill="{hue}" stroke="{hue}" stroke-width="1" stroke-linejoin="round"/>'


def flat_glyph(path):
    return f'<path d="{path}" fill="none" stroke="{CREAM}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>'


def render_flat(name):
    """The JetBrains look: flat colour, no seams, softly rounded corners."""
    label, files, parts, glyph_path, extra = ICONS[name]
    body = "".join(flat_part(pts, hue) for pts, hue, centre in parts)
    return wrap(body + (flat_glyph(glyph_path) if glyph_path else "") + extra.replace("stroke-width=\"1.8\"", "stroke-width=\"1.6\""))


def flat_folder():
    return wrap(flat_part([(2, 6), (9, 5), (11, 7.5), (22, 8), (22, 19.5), (2.5, 20)], "#e0b04a")
                + flat_part([(2, 10), (22, 9.5), (22, 19.5), (2.5, 20)], "#f0c870"))


def flat_file():
    return wrap(flat_part([(5, 2.5), (15, 2), (20, 7.5), (19.5, 21.5), (5.5, 22)], "#8a93a6")
                + flat_part([(15, 2), (20, 7.5), (15.5, 8)], "#c8cfda") + flat_glyph("M8.5 14.5H16 M8.5 17.5H14"))


def build():
    for style in ("clay", "jetbrains"):
        (OUT / style).mkdir(parents=True, exist_ok=True)
    for name in ICONS:
        (OUT / "clay" / f"{name}.svg").write_text(render(name))
        (OUT / "jetbrains" / f"{name}.svg").write_text(render_flat(name))
    (OUT / "clay" / "folder.svg").write_text(folder())
    (OUT / "clay" / "file.svg").write_text(plain_file())
    (OUT / "jetbrains" / "folder.svg").write_text(flat_folder())
    (OUT / "jetbrains" / "file.svg").write_text(flat_file())


def sheet(path=None):
    names = list(ICONS) + ["folder", "file"]
    labels = {n: ICONS[n][0] for n in ICONS}
    labels["folder"], labels["file"] = "Folder", "Any other file"
    def cells(style):
        return "".join(
            f'<figure><img src="{OUT}/{style}/{n}.svg" width="72" height="72">'
            f'<div class="small"><img src="{OUT}/{style}/{n}.svg" width="18"><img src="{OUT}/{style}/{n}.svg" width="22"></div>'
            f'<figcaption>{labels[n]}</figcaption></figure>' for n in names)
    blocks = "".join(f'<h2>{title}</h2><div class="grid">{cells(style)}</div>'
                     for style, title in (("clay", "Clay"), ("neo", "Neo"), ("jetbrains", "JetBrains")))
    html = ('<!doctype html><meta charset="utf-8"><title>semi-colon icon styles</title><style>'
            'body{margin:0;padding:30px 36px;background:#1b1c1e;color:#e6e3dc;font-family:"Trebuchet MS",sans-serif}'
            'h1{font-weight:400;font-size:28px;margin:0 0 6px;color:#ff6b57}p{margin:0 0 10px;color:#9a9ea6}'
            'h2{font-weight:400;font-size:20px;margin:26px 0 10px;color:#b4b6bb}'
            '.grid{display:grid;grid-template-columns:repeat(9,1fr);gap:12px}'
            'figure{margin:0;background:#212225;border-radius:8px;padding:12px 4px 8px;text-align:center}'
            '.small{display:flex;gap:10px;justify-content:center;align-items:center;height:26px;margin:4px 0}'
            'figcaption{font-size:12px;color:#b4b6bb}</style>'
            '<h1>semi-colon icon styles</h1><p>Choose one in Settings, Appearance, Icon Style.</p>' + blocks)
    Path(path or HERE / "contact_sheet.html").write_text(html)


if __name__ == "__main__":
    build()
    sheet(sys.argv[2] if len(sys.argv) > 2 else None)
    print(f"{len(ICONS) + 2} icons in {OUT}")
