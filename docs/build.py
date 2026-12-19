"""Build the manual: docs/src/*.md + docs/src/nav.txt -> docs/*.html, docs/assets/search-index.js.

    python3 docs/build.py

Standard library only. Each page is Markdown: the first line is `# Title`, then a one-line lead in
a `> ` quote, then the body. nav.txt lists the pages: `## Group` lines and one page id per line.
Links to another page are written as [text](page-id) or [text](page-id#heading)."""
import html
import json
import re
from pathlib import Path

HERE = Path(__file__).parent
SRC = HERE / "src"
SITE = "semi-colon"
REPO = "https://github.com/coleRodneyMigisha/semi-colon"


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"<[^>]+>", "", text).lower()).strip("-")


def inline(text):
    text = html.escape(text, quote=False)
    codes = []

    def keep(m):
        codes.append(f"<code>{m.group(1)}</code>")
        return f"\0{len(codes) - 1}\0"

    text = re.sub(r"`([^`]+)`", keep, text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)

    def link(m):
        label, target = m.group(1), m.group(2)
        if re.match(r"[a-z]+:", target):
            return f'<a href="{target}">{label}</a>'
        page, _, frag = target.partition("#")
        return f'<a href="{page + ".html" if page else ""}{"#" + frag if frag else ""}">{label}</a>'

    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, text)
    return re.sub(r"\0(\d+)\0", lambda m: codes[int(m.group(1))], text)


def blocks(md):
    """Markdown subset -> (html, headings). Headings are the `## ` lines."""
    out, heads, lines, i = [], [], md.split("\n"), 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("```"):
            i += 1
            body = []
            while not lines[i].startswith("```"):
                body.append(lines[i])
                i += 1
            i += 1
            out.append(f"<pre><code>{html.escape(chr(10).join(body))}</code></pre>")
        elif line.startswith("## "):
            title = line[3:].strip()
            heads.append(title)
            out.append(f'<h2 id="{slug(title)}">{inline(title)}</h2>')
            i += 1
        elif line.startswith("### "):
            title = line[4:].strip()
            out.append(f'<h3 id="{slug(title)}">{inline(title)}</h3>')
            i += 1
        elif line.startswith("> "):
            body = []
            while i < len(lines) and lines[i].startswith("> "):
                body.append(lines[i][2:])
                i += 1
            out.append(f'<div class="note">{inline(" ".join(body))}</div>')
        elif line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                cells = [c.strip() for c in lines[i].strip().strip("|").split("|")]
                if not all(re.fullmatch(r":?-+:?", c) for c in cells):
                    rows.append(cells)
                i += 1
            head = "".join(f"<th>{inline(c)}</th>" for c in rows[0])
            body = "".join("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in r) + "</tr>" for r in rows[1:])
            out.append(f'<div class="tablewrap"><table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>')
        elif re.match(r"(\d+\.|-) ", line):
            ordered = line[0].isdigit()
            start = int(line.split(".")[0]) if ordered else 1
            items = []
            while i < len(lines) and re.match(r"(\d+\.|-) ", lines[i]):
                text = re.sub(r"^(\d+\.|-) ", "", lines[i])
                i += 1
                while i < len(lines) and lines[i].startswith("   ") and not re.match(r"\s+(\d+\.|-) ", lines[i]):
                    text += " " + lines[i].strip()
                    i += 1
                items.append(f"<li>{inline(text)}</li>")
            tag = "ol" if ordered else "ul"
            attr = f' start="{start}"' if ordered and start != 1 else ""
            out.append(f"<{tag}{attr}>{''.join(items)}</{tag}>")
        else:
            body = []
            while i < len(lines) and lines[i].strip() and not re.match(r"(```|## |### |> |\||\d+\. |- )", lines[i]):
                body.append(lines[i].strip())
                i += 1
            out.append(f"<p>{inline(' '.join(body))}</p>")
    return "\n".join(out), heads


def load_nav():
    groups = []
    for line in (SRC / "nav.txt").read_text().splitlines():
        if line.startswith("## "):
            groups.append((line[3:].strip(), []))
        elif line.strip():
            groups[-1][1].append(line.strip())
    return groups


def load_page(pid):
    text = (SRC / f"{pid}.md").read_text()
    lines = text.split("\n")
    assert lines[0].startswith("# "), f"{pid}.md must start with '# Title'"
    title = lines[0][2:].strip()
    lead = ""
    rest = lines[1:]
    while rest and not rest[0].strip():
        rest.pop(0)
    if rest and rest[0].startswith("> "):
        lead = rest.pop(0)[2:].strip()
    body, heads = blocks("\n".join(rest))
    plain = re.sub(r"<[^>]+>", " ", body)
    return {"id": pid, "title": title, "lead": lead, "body": body, "heads": heads, "text": html.unescape(re.sub(r"\s+", " ", plain))}


TEMPLATE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · semi-colon manual</title>
<meta name="description" content="{desc}">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600&amp;family=JetBrains+Mono:wght@400;500&amp;display=swap">
<link rel="stylesheet" href="assets/site.css">
</head>
<body>
<header class="top">
  <button class="menu" id="menu" aria-label="Open navigation"><svg width="18" height="14" viewBox="0 0 18 14" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M1 1h16M1 7h16M1 13h16"/></svg></button>
  <a class="logo" href="index.html">semi-colon<i> ;</i> <span>manual</span></a>
  <div class="search"><input id="q" type="search" placeholder="Search the manual…" aria-label="Search the manual" autocomplete="off"><div id="hits" class="hits" hidden></div></div>
  <a class="gh" href="{repo}">GitHub ↗</a>
</header>
<div class="body">
  <nav class="side" id="nav" aria-label="Manual">
{nav}
  </nav>
  <article>
    <h1>{title}</h1>
    {lead}
{body}
{pager}
  </article>
  <aside class="toc" aria-label="On this page">
{toc}
  </aside>
</div>
<div class="scrim" id="scrim"></div>
<script src="assets/search-index.js"></script>
<script src="assets/site.js"></script>
</body>
</html>
"""


def main():
    groups = load_nav()
    order = [p for _, ids in groups for p in ids]
    pages = {pid: load_page(pid) for pid in order}
    for pid, page in pages.items():
        nav = []
        for name, ids in groups:
            nav.append(f"    <h4>{html.escape(name)}</h4>")
            for other in ids:
                cur = ' aria-current="page"' if other == pid else ""
                nav.append(f'    <a href="{other}.html"{cur}>{html.escape(pages[other]["title"])}</a>')
        n = order.index(pid)
        prev_, next_ = (order[n - 1] if n else None), (order[n + 1] if n + 1 < len(order) else None)

        def card(target, cls, label):
            return f'<a class="{cls}" href="{target}.html"><small>{label}</small>{html.escape(pages[target]["title"])}</a>' if target else '<span></span>'

        pager = f'<div class="pager">{card(prev_, "pv", "← Previous")}{card(next_, "nx", "Next →")}</div>'
        toc = ""
        if page["heads"]:
            toc = "    <h4>On this page</h4>\n" + "\n".join(f'    <a href="#{slug(h)}">{inline(h)}</a>' for h in page["heads"])
        lead = f'<p class="lead">{inline(page["lead"])}</p>' if page["lead"] else ""
        desc = html.escape(page["lead"] or page["title"], quote=True)
        (HERE / f"{pid}.html").write_text(TEMPLATE.format(
            title=html.escape(page["title"]), desc=desc, repo=REPO, nav="\n".join(nav), lead=lead,
            body=page["body"], pager=pager, toc=toc))
    index = [{"id": p["id"], "title": p["title"], "text": p["text"][:1800], "heads": p["heads"]} for p in pages.values()]
    (HERE / "assets" / "search-index.js").write_text("window.SEARCH=" + json.dumps(index, ensure_ascii=False) + ";\n")
    print(f"built {len(pages)} pages")


if __name__ == "__main__":
    main()
