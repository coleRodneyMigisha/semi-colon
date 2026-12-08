# semi-colon ;

A lightweight code editor with a JetBrains feel, built on [Zed](https://github.com/zed-industries/zed).

![semi-colon](docs/main.jpg)

## What it changes

- **Look:** its own dark theme, neon file icons, JetBrains Mono, and a neon terminal palette.
- **Layout:** one slim icon strip on the left, a quiet terminal header, run and debug buttons in the top bar.
- **Motion:** short animations when you focus a pane, open or save a file, or run a task. Nothing
  moves while you are idle, and `"reduce_motion"` turns them off.
- **Notebooks:** open, edit and run `.ipynb` files.
- **Databases:** a side panel for PostgreSQL, MySQL and SQLite.
- **API requests:** send requests from `.http` files; import Postman collections.
- **Run and debug:** ▶ runs the file you are in; the bug button debugs it.
- **LaTeX:** edit `.tex` files with the PDF beside them, rebuilt when you save.
- **Defaults:** JetBrains keymap, autosave, AI completion off, no usage data collected.

## Install

### Linux

x86_64 Linux with glibc 2.35 or newer (Ubuntu 22.04+, Debian 12+, Fedora 37+ and similar).

**Debian and Ubuntu (updates through apt):**

```sh
sudo mkdir -p /etc/apt/keyrings
sudo curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon.asc -o /etc/apt/keyrings/semi-colon.asc
echo "deb [signed-by=/etc/apt/keyrings/semi-colon.asc] https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/ ./" | sudo tee /etc/apt/sources.list.d/semi-colon.list
sudo apt update && sudo apt install semi-colon
```

**Any distribution, no root:**

```sh
curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/install.sh | sh
```

Then run `semi-colon` (or `semi-colon my-project/`). Settings live in `~/.config/semi-colon/`,
separate from any Zed you already have.

### macOS (preview)

Apple Silicon (M1 or later), macOS 12 or newer. Download
[`semi-colon-macos-arm64.dmg`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-macos-arm64.dmg),
open it and drag semi-colon to Applications. The app is not signed with an Apple developer
account, so macOS blocks it the first time:

1. Open semi-colon once, and close the warning.
2. Go to **System Settings → Privacy & Security** and press **Open Anyway**.

If macOS says the app is damaged instead, run `xattr -cr /Applications/semi-colon.app` in
Terminal. There are no automatic updates on macOS yet; download the new version by hand.

## Settings worth knowing

```json
{
  "accent_color": "#2fd3e0",
  "tab_bar": { "position": "top" },
  "reduce_motion": "off"
}
```

`position` is `"top"` or `"bottom"`; right-clicking a file tab moves the bar too.

## Notebooks

Cells run on your computer, with the kernel the notebook names. `Shift+Enter` runs a cell and
moves on; `Ctrl+Shift+Enter` runs them all. If the package needed to run cells is missing
(`ipykernel` for Python, `IRkernel` for R), semi-colon asks before installing it: into the
project's own virtual environment if it has one, otherwise a private one. Saving keeps text,
tables and plots exactly as the kernel produced them.

## Databases

Open the panel with the database button in the left strip and press **+**. Type a URL such as
`postgres://user:password@host/database` or `mysql://user:password@host/database`, or the path of
an SQLite file, then press Enter.

- Click a connection to list its tables, and a table to see its first 200 rows.
- In a `.sql` file, **Ctrl+Enter** (**⌘+Enter** on macOS) runs the selection, or the statement the
  cursor is in, on the connection you used last. Results show below, up to 1000 rows.
- Connections are **read-only** unless you untick the box. This stops accidents; for real
  protection give semi-colon a database account that cannot write.
- Passwords are kept in your system keychain, not in a settings file. Without a keychain they are
  kept only until you quit.

## API requests

Put requests in a file ending `.http` or `.rest`, separated by `###`:

```http
@api = http://localhost:8000

### List orders
GET {{api}}/orders
Accept: application/json

### Add an order
POST {{api}}/orders
Content-Type: application/json
Authorization: Basic ann secret

{"customer": "Amara", "total": 42.5}
```

Click **▶ Send** above a request, or press **Ctrl+Enter** (**⌘+Enter** on macOS) inside it. The
status, headers and body open below; JSON is laid out and highlighted.

To bring in Postman requests, export the collection as **Collection v2.1**, then choose
**File → Import Postman Collection…**. It becomes a `.http` file in your project. Scripts, tests,
environments and file uploads are not imported. The file holds any tokens and passwords the
collection held, so check it before you commit it.

## Run and debug

**▶** (**Shift+F10**) saves the file you are in and runs it in the terminal. The **bug** button
(**Shift+F9**) starts the debugger on it; set breakpoints by clicking left of a line number, or
with **Ctrl+F8**. The arrow beside them lists every task in the project.

| File | ▶ runs | Debugger |
|---|---|---|
| Python | the project's `.venv` Python, else `python3` | yes |
| JavaScript, TypeScript | `node` (TypeScript needs Node 22.6+, or `tsx` in the project) | yes |
| C, C++ | compiles that one file with `cc` or `c++`, then runs it | yes |
| Rust | `cargo run` in a project, else `rustc` | yes |
| Java | `java File.java`, or `mvn compile exec:java` beside a `pom.xml` | yes (needs a JDK) |
| R, shell | `Rscript`, `bash` | no |

The debuggers download themselves the first time. For projects with several C or C++ files, write a
task or a `.zed/debug.json`.

## LaTeX

In a `.tex` file press **▶** (or **Ctrl+Shift+V**, **⌘+Shift+V** on macOS). The PDF opens beside
the source and is rebuilt each time you save; errors appear above it with their line. Editing a
chapter file previews the whole document: semi-colon finds the main file, or you can name it with
`% !TEX root = ../main.tex` on the first line.

Papers that use `fontspec` or system fonts are built with XeLaTeX (`% !TEX program = lualatex`
or a `latexmkrc` overrides the choice).

It uses your own LaTeX (`latexmk`, or `tectonic`) and poppler to draw the pages:

```sh
sudo apt install latexmk texlive-latex-extra texlive-xetex poppler-utils   # Debian, Ubuntu
sudo dnf install latexmk texlive-scheme-medium poppler-utils      # Fedora
brew install --cask mactex-no-gui && brew install poppler         # macOS
```

The preview shows the first 60 pages.

## Reporting a problem

**Help → Report a Problem** opens a GitHub issue in your browser with your version and system
filled in. After a crash, semi-colon offers to do the same with the error message. Nothing is
sent until you submit it, and no usage data is collected. Extensions, language servers and any
account you sign in to are still provided by their own services.

## Languages

Language servers are downloaded by the editor the first time you open a file, so you need a
network connection once. Some also need the language itself installed:

| Language | You also need |
|---|---|
| Python, JavaScript, TypeScript, C, C++ | nothing |
| Java | nothing for completion and errors (a JDK is fetched for the server); a JDK to run code |
| Rust | a current Rust from [rustup](https://rustup.rs), plus `rustup component add rust-src` (distro packages are often too old) |
| R | R with the `languageserver` and `lintr` packages |
| SQL | nothing: errors use the PostgreSQL dialect; keywords complete offline; table and column names need a [database connection](https://pg-language-server.com/) |

## Build it yourself

```sh
sh build/compile.sh     # Docker; about 40 GB of disk and 16 GB of memory
```

`build/brand/` holds every change as scripts applied to an unmodified Zed v1.31.0 checkout
(commit `d62d34e7670e83f6972ce583a54530bab66e8d9e`). That tag plus this repository is the complete
source of each release. Releases are built by GitHub Actions from the tagged commit.

## Licence and credits

GPL-3.0-or-later, like Zed; see [LICENSE](LICENSE). JetBrains Mono is under the SIL Open Font
Licence. semi-colon is not affiliated with or endorsed by Zed Industries or JetBrains. The
extension store it uses is Zed's, and so is any sign-in it offers.
