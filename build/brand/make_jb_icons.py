"""The JetBrains icon style: JetBrains' own file-type icons (IntelliJ Community, Apache 2.0, see icons-src/jetbrains)
for every language they publish, and icons drawn in the same style (outline, dark fill, one colour) for the rest.
Usage: make_jb_icons.py [out_dir]   (default: ./icons/jetbrains)"""
import math
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).parent
SRC = HERE / "icons-src/jetbrains"
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "icons/jetbrains"

# our icon name -> JetBrains file (the _dark one is used when there is one: the editor is dark)
REAL = {"css": "css", "csv": "csv", "docker": "docker", "html": "html",
        "http": "http", "java": "java", "javascript": "javaScript", "json": "json", "markdown": "markdown",
        "shell": "shell", "sql": "sql", "toml": "toml", "typescript": "typeScript",
        "yaml": "yaml", "file": "text", "folder": "folder"}


def svg(body):
    return f'<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">{body}</svg>\n'


def shape(d, fill, stroke):
    return f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-linejoin="round"/>'


def stroke_path(d, colour, width=1.3):
    return f'<path d="{d}" stroke="{colour}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/>'


def gear(teeth=8, cx=8, cy=8, outer=6.6, inner=5.2):
    pts = []
    for i in range(teeth):
        a, w = 2 * math.pi * i / teeth, math.pi / teeth
        for ang, r in ((a - w * .5, inner), (a - w * .28, outer), (a + w * .28, outer), (a + w * .5, inner)):
            pts.append((cx + r * math.sin(ang), cy - r * math.cos(ang)))
    return "M" + "L".join(f"{x:.2f} {y:.2f}" for x, y in pts) + "Z"


# the same recipe JetBrains uses: dark tinted fill, one-colour outline, a simple glyph
HEX = "M8 1.5L14.2 4.75V11.25L8 14.5L1.8 11.25V4.75Z"
DRAWN = {
    "c": svg(shape(HEX, "#2F2936", "#B589EC") + stroke_path("M10.6 6.2C10.2 5.6 9.6 5.3 8.9 5.3H8C6.7 5.3 5.8 6.4 5.8 8C5.8 9.6 6.7 10.7 8 10.7H8.9C9.6 10.7 10.2 10.4 10.6 9.8", "#B589EC", 1.2)),
    "cpp": svg(shape(HEX, "#2F2936", "#B589EC") + stroke_path("M8.6 6.2C8.3 5.7 7.8 5.4 7.2 5.4H6.8C5.7 5.4 5 6.5 5 8C5 9.5 5.7 10.6 6.8 10.6H7.2C7.8 10.6 8.3 10.3 8.6 9.8 M10 7.2H12.4 M11.2 6V8.4 M10 9.7H12.4 M11.2 8.5V10.9", "#B589EC", 1.1)),
    "csharp": svg(shape(HEX, "#24342A", "#5FAD65") + stroke_path("M8.4 6.4C8.1 5.8 7.6 5.5 7 5.5H6.6C5.6 5.5 4.9 6.5 4.9 8C4.9 9.5 5.6 10.5 6.6 10.5H7C7.6 10.5 8.1 10.2 8.4 9.6 M10 5.6V10.4 M11.9 5.6V10.4 M9.2 7H12.7 M9.2 9H12.7", "#5FAD65", 1.0)),
    "notebook": svg(shape("M5.5 2.5H12.5C13.05 2.5 13.5 2.95 13.5 3.5V12.5C13.5 13.05 13.05 13.5 12.5 13.5H5.5V2.5Z", "#45322B", "#E58A4F")
                    + stroke_path("M2.5 4.5H5.5 M2.5 8H5.5 M2.5 11.5H5.5 M8 5.5H11.2 M8 8H11.2 M8 10.5H10", "#E58A4F", 1.1)),
    "python": svg(shape("M5.5 2.5H9.5C10.6 2.5 11.5 3.4 11.5 4.5V7.5H6.5C5.4 7.5 4.5 8.4 4.5 9.5V10.5H3.5C2.4 10.5 1.5 9.6 1.5 8.5V6.5C1.5 4.3 3.3 2.5 5.5 2.5Z", "#25324D", "#548AF7")
                  + shape("M10.5 13.5H6.5C5.4 13.5 4.5 12.6 4.5 11.5V8.5H9.5C10.6 8.5 11.5 7.6 11.5 6.5V5.5H12.5C13.6 5.5 14.5 6.4 14.5 7.5V9.5C14.5 11.7 12.7 13.5 10.5 13.5Z", "#443D22", "#F0C75E")
                  + '<rect x="5" y="4" width="1.4" height="1.4" fill="#548AF7"/><rect x="9.6" y="10.6" width="1.4" height="1.4" fill="#F0C75E"/>'),
    "rust": svg(shape(gear(), "#45322B", "#DE8A5E") + stroke_path("M6.3 10.6V5.4H8.6C9.5 5.4 10 5.9 10 6.6C10 7.3 9.5 7.8 8.6 7.8H6.3 M8.4 7.8L10 10.6", "#DE8A5E", 1.1)),
    "go": svg(shape("M3.5 3.5H12.5C13.05 3.5 13.5 3.95 13.5 4.5V11.5C13.5 12.05 13.05 12.5 12.5 12.5H3.5C2.95 12.5 2.5 12.05 2.5 11.5V4.5C2.5 3.95 2.95 3.5 3.5 3.5Z", "#1F3B42", "#4FB8CC")
              + stroke_path("M10.6 6.2C10.2 5.6 9.6 5.3 8.9 5.3C7.6 5.3 6.6 6.4 6.6 8C6.6 9.6 7.6 10.7 8.9 10.7C9.8 10.7 10.5 10.2 10.5 9.3V8.2H8.8", "#4FB8CC", 1.1)),
    "r": svg('<ellipse cx="8" cy="8" rx="6.5" ry="5" fill="#25324D" stroke="#548AF7"/>'
             + stroke_path("M6.4 10.6V5.4H8.8C9.7 5.4 10.2 5.9 10.2 6.6C10.2 7.3 9.7 7.8 8.8 7.8H6.4 M8.6 7.8L10.4 10.6", "#548AF7", 1.1)),
    "latex": svg(shape("M3.5 2.5H12.5C13.05 2.5 13.5 2.95 13.5 3.5V12.5C13.5 13.05 13.05 13.5 12.5 13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V3.5C2.5 2.95 2.95 2.5 3.5 2.5Z", "#1F3B33", "#5DB491")
                 + stroke_path("M10.6 5H6V11H10.6 M6 8H9.6", "#5DB491", 1.3)),
    "git": svg(shape("M8 1.6L14.4 8L8 14.4L1.6 8Z", "#45322B", "#E0634F")
               + stroke_path("M6.5 5.4V10.6 M6.5 9.2L9.6 6.9", "#E0634F", 1.1)
               + '<circle cx="6.5" cy="5.4" r="1" fill="#E0634F"/><circle cx="6.5" cy="10.6" r="1" fill="#E0634F"/><circle cx="9.8" cy="6.7" r="1" fill="#E0634F"/>'),
    "folder": svg(shape("M2.5 4.5C2.5 3.95 2.95 3.5 3.5 3.5H6.2L7.6 5H12.5C13.05 5 13.5 5.45 13.5 6V11.5C13.5 12.05 13.05 12.5 12.5 12.5H3.5C2.95 12.5 2.5 12.05 2.5 11.5V4.5Z", "#3F3A2B", "#C9A85C")),
}


def pick(name):
    base = REAL.get(name)
    if not base:
        return None
    for candidate in (f"{base}_dark.svg", f"{base}.svg"):
        if (SRC / candidate).exists():
            return (SRC / candidate).read_text()
    return None


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    names = list(REAL) + [n for n in DRAWN if n not in REAL]
    for name in names:
        text = pick(name) or DRAWN[name]
        (OUT / f"{name}.svg").write_text(text)
    # the licence travels with the icons
    for extra in ("LICENSE-Apache-2.0.txt", "NOTICE.txt"):
        if (SRC / extra).exists():
            shutil.copy(SRC / extra, OUT / extra)
    print(f"{len(names)} icons in {OUT}")


if __name__ == "__main__":
    build()
