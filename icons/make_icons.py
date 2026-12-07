# semi-colon file icons. Straight edges on a 24x24 grid; three offset outlines like the logo.
# Large sizes: *.svg (full neon). Tree size (16 px): small/*.svg (bold lead line, one faint echo).
import os
P,Y,C,G,O,V,B,R='#ff4f81','#ffd84d','#2fd3e0','#4fd18b','#ff9a3d','#a678ff','#4f8dff','#ff6257'
ICONS={ # name: (label, lead, echo1, echo2, path)
 'python':('Python',Y,C,G,'M17 4H9L6 7v2l3 3h6l3 3v2l-3 3H7 M10 7h1 M13 17h1'),
 'java':('Java',O,P,Y,'M5 11h11v6l-3 3H8l-3-3z M16 12h3v3l-3 2 M8 8l2-2-2-2 M13 8l2-2-2-2'),
 'c':('C',B,C,V,'M18 7l-4-3H9L5 8v8l4 4h5l4-3'),
 'cpp':('C++',V,B,P,'M12 7L9 5H6L3 8v8l3 3h3l3-2 M12 12h5 M14.5 9.5v5 M17 12h5 M19.5 9.5v5'),
 'rust':('Rust',O,R,Y,'M7 12l3-2h4l3 2v4l-3 2h-4l-3-2z M7 12L4 9V5l3 3 M17 12l3-3V5l-3 3 M7 17l-3 3 M17 17l3 3'),
 'javascript':('JavaScript',Y,O,P,'M13 3L5 13h6l-2 8 10-12h-6z'),
 'typescript':('TypeScript',B,C,V,'M7 4H3v16h4 M17 4h4v16h-4 M8 8h8 M12 8v9'),
 'r':('R',C,B,V,'M7 21V3h8l3 3v3l-3 3H7 M12 12l6 9'),
 'sql':('SQL',P,V,C,'M5 6l3-2h8l3 2-3 2H8z M5 6v12l3 2h8l3-2V6 M5 12l3 2h8l3-2'),
 'html':('HTML',R,O,P,'M8 6l-5 6 5 6 M16 6l5 6-5 6 M14 4l-4 16'),
 'css':('CSS',C,P,B,'M10 3L7 21 M17 3l-3 18 M4 9h17 M3 15h17'),
 'json':('JSON',Y,G,C,'M9 3H7L6 4v6l-2 2 2 2v6l1 1h2 M15 3h2l1 1v6l2 2-2 2v6l-1 1h-2'),
 'markdown':('Markdown',C,V,Y,'M3 17V7l4 5 4-5v10 M17 7v9 M14 13l3 4 3-4'),
 'shell':('Shell',G,C,Y,'M4 6l6 6-6 6 M12 19h8'),
 'docker':('Docker',B,C,G,'M3 13h6v7H3z M9 13h6v7H9z M15 13h6v7h-6z M9 6h6v7H9z'),
 'toml':('Config',V,P,Y,'M3 7h9 M16 7h5 M12 5h4v4h-4z M3 17h3 M10 17h11 M6 15h4v4H6z'),
 'csv':('CSV',G,Y,C,'M3 5h18v14H3z M3 10h18 M3 14.5h18 M9 10v9 M15 10v9'),
 'notebook':('Notebook',O,Y,P,'M6 3h13v18H6z M3 7h5 M3 12h5 M3 17h5 M11 8h5 M11 12h5 M13 15l3 2-3 2z'),
 'git':('Git',R,P,O,'M7 4v16 M17 6v4l-10 6 M5 2h4v4H5z M5 18h4v4H5z M15 3h4v4h-4z'),
 'file':('Other file',C,P,Y,'M6 3h8l4 4v14H6z M14 3v4h4 M12 11v1 M12.5 15l-1.5 3'),
 'folder':('Folder',Y,P,C,'M3 6h6l2 3h10v10l-1 1H4l-1-1z'),
}
def path(d,colour,w,dx=0,dy=0,op=1):
    return f'<path d="{d}" transform="translate({dx} {dy})" stroke="{colour}" stroke-width="{w}" stroke-opacity="{op}"/>'
def svg(body,size):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="-1 -1 26 26" fill="none" stroke-linecap="square" stroke-linejoin="miter">{body}</svg>'
os.makedirs('small',exist_ok=True)
for n,(l,a,e1,e2,d) in ICONS.items():
    open(f'{n}.svg','w').write(svg(path(d,e1,1.1,-1,-.7)+path(d,e2,1.1,1,.7)+path(d,a,1.3),96))
    open(f'small/{n}.svg','w').write(svg(path(d,e1,1.6,-1.1,-.8,.45)+path(d,a,2.2),16))
cells=''.join(f'<figure><img src="{n}.svg" width="96"><figcaption>{v[0]}</figcaption></figure>' for n,v in ICONS.items())
tree=[('folder','tools',0),('python','site.py',1),('java','Main.java',1),('c','list.c',1),('cpp','solver.cpp',1),('rust','main.rs',1),('javascript','site.js',1),('typescript','app.ts',1),('r','stats.R',1),('sql','schema.sql',1),('html','index.html',1),('css','style.css',1),('json','package.json',1),('markdown','README.md',1),('shell','build.sh',1),('docker','Dockerfile',1),('toml','Cargo.toml',1),('csv','jobs.csv',1),('notebook','eda.ipynb',1),('git','.gitignore',1),('file','LICENSE',1)]
rows=''.join(f'<div style="padding-left:{14+d*18}px"><img src="small/{n}.svg">{t}</div>' for n,t,d in tree)
open('sheet.html','w').write(f'''<!doctype html><meta charset="utf-8"><style>body{{margin:0;padding:28px;background:#191a1c;color:#dfe1e5;font:15px 'Trebuchet MS',sans-serif;display:flex;gap:32px;align-items:flex-start;width:1180px}}
.g{{display:grid;grid-template-columns:repeat(6,140px);gap:26px 0}}figure{{margin:0;text-align:center}}figcaption{{color:#b0b1b3;margin-top:6px}}
.t{{width:250px;border-left:1px solid #26282c;padding-left:8px}}.t h3{{font-size:11px;letter-spacing:.08em;color:#7a7e85;margin:0 0 8px 14px}}.t div{{height:24px;display:flex;align-items:center;gap:8px;font-size:13px}}</style>
<div class="g">{cells}</div><div class="t"><h3>ACTUAL SIZE · 16 PX</h3>{rows}</div>''')
