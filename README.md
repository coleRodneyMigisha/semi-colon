# semi-colon ;

A lightweight code editor with a JetBrains feel, built on [Zed](https://github.com/zed-industries/zed).

![semi-colon](docs/main.jpg)

## What it changes

- **Look:** its own dark theme, neon file icons, JetBrains Mono, and a neon terminal palette.
- **Layout:** one slim icon strip on the left, a quiet terminal header, a ▶ button in the top bar.
- **Motion:** short animations when you focus a pane, open or save a file, or run a task. Nothing
  moves while you are idle, and `"reduce_motion"` turns them off.
- **Defaults:** JetBrains keymap, autosave, AI completion off, telemetry off.

## Install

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

## Settings worth knowing

```json
{
  "accent_color": "#2fd3e0",
  "tab_bar": { "position": "top" },
  "reduce_motion": "off"
}
```

`position` is `"top"` or `"bottom"`; right-clicking a file tab moves the bar too.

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

## Not yet

macOS builds, a full run/debug bar, and a notebook editor (`.ipynb` files open as text).

## Licence and credits

GPL-3.0-or-later, like Zed; see [LICENSE](LICENSE). JetBrains Mono is under the SIL Open Font
Licence. semi-colon is not affiliated with or endorsed by Zed Industries or JetBrains. The
extension store it uses is Zed's, and so is any sign-in it offers.
