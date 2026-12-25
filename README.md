# semi-colon ;

A lightweight code editor with a JetBrains feel, built on [Zed](https://github.com/zed-industries/zed).

![semi-colon](docs/main.jpg)

**Manual:** [colerodneymigisha.github.io/semi-colon](https://colerodneymigisha.github.io/semi-colon/), one page for every feature and language. In the editor, open it with **Help → Documentation**. Its pages are the Markdown files in [`docs/src/`](docs/src/).

## What it changes

- **Look:** two themes (Clay, warm graphite with a coral accent, and Neo, the original neon look), three file-icon styles you can switch between (Clay, Neo, JetBrains), JetBrains Mono, and a matching terminal palette.
- **Layout:** one slim icon strip on the left, a quiet terminal header, run and debug buttons in the top bar.
- **Motion:** short animations when you focus a pane, open or save a file, or run a task. Nothing
  moves while you are idle, and `"reduce_motion"` turns them off.
- **Notebooks:** open, edit and run `.ipynb` files.
- **Databases:** a side panel for PostgreSQL, MySQL and SQLite.
- **API requests:** send requests from `.http` files; import Postman collections.
- **Run and debug:** ▶ runs the file you are in; the bug button debugs it.
- **LaTeX:** edit `.tex` files with the PDF beside them, rebuilt when you save.
- **Jazz:** for [Jazz](https://github.com/coleRodneyMigisha/jazz), the spoken programming language, a
  Python panel that shows the Python of the open `.jz` program as you speak, with the last
  phrase's lines marked (**Jazz: Toggle Python Panel**), and a file icon for `.jz` files (and older `.jazz` ones).
- **Defaults:** JetBrains keymap, autosave, AI completion off, no usage data collected.

## Install

| System | Supported | How |
|---|---|---|
| Linux, x86_64, glibc 2.35 or newer (Ubuntu 22.04+, Debian 12+, Fedora 37+, Arch, CachyOS, Manjaro, openSUSE and similar) | yes | Debian and Ubuntu: [apt](#debian-ubuntu-and-relatives). Everything else: [the install script](#any-linux-distribution-without-root) |
| macOS 12 or newer on Apple Silicon (M1 or later) | preview | [disk image](#macos-preview) |
| Windows 10 (1809 or newer) and Windows 11, x86_64 | preview | [installer](#windows-preview) |
| Intel Macs, ARM Linux, ARM Windows | not yet | |

### Debian, Ubuntu and relatives

This way semi-colon updates along with the rest of your system. It needs `sudo`.

1. Open a terminal. If `curl` is missing, install it: `sudo apt install curl`.
2. Add the key that signs semi-colon's releases:

   ```sh
   sudo mkdir -p /etc/apt/keyrings
   sudo curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon.asc -o /etc/apt/keyrings/semi-colon.asc
   ```

3. Add the package source:

   ```sh
   echo "deb [signed-by=/etc/apt/keyrings/semi-colon.asc] https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/ ./" | sudo tee /etc/apt/sources.list.d/semi-colon.list
   ```

4. Install:

   ```sh
   sudo apt update && sudo apt install semi-colon
   ```

5. Start it from your application menu, or type `semi-colon`. To open a project:
   `semi-colon path/to/project`.

**Update:** `sudo apt update && sudo apt upgrade`

**Remove:**

```sh
sudo apt remove semi-colon
sudo rm /etc/apt/sources.list.d/semi-colon.list /etc/apt/keyrings/semi-colon.asc
```

### Any Linux distribution, without root

This installs into your home folder (`~/.local`).

1. Open a terminal. You need `curl`.
2. Install:

   ```sh
   curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/install.sh | sh
   ```

3. Start it from your application menu, or type `semi-colon`. If the command is not found, add
   `~/.local/bin` to your `PATH` (for zsh: `echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc`; bash uses `~/.bashrc`,
   then open a new terminal).

**Update:** click the **Update** button in the bottom bar when it lights up, or type `semi-colon update` in a terminal to check and `semi-colon update --apply` to install. Running the install command again also works.

**Remove:**

```sh
curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/install.sh | sh -s -- --uninstall
```

**Fedora, Arch, CachyOS and other non-Debian systems:** the script is the way to install. You do
not need a package for sound or the C++ runtime; semi-colon brings what it needs, and the script
tells you if anything is still missing.

**If the window does not open:** semi-colon draws with Vulkan, so it needs your graphics card's
Vulkan driver. The install script prints the exact command for your system if the driver is
missing. For reference:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install mesa-vulkan-drivers libvulkan1` |
| Fedora | `sudo dnf install mesa-vulkan-drivers vulkan-loader` |
| Arch, CachyOS, Manjaro | `sudo pacman -S vulkan-icd-loader` plus your card's driver: `vulkan-radeon` (AMD), `vulkan-intel` (Intel) or `nvidia-utils` (NVIDIA) |
| openSUSE | `sudo zypper install libvulkan1 Mesa-vulkan-device-select` |

Then run `semi-colon --foreground` in a terminal to see any error, and
[open an issue](https://github.com/coleRodneyMigisha/semi-colon/issues) with what it prints.

### macOS (preview)

To check your Mac, open the Apple menu → **About This Mac**: the chip should start with
"Apple M". Intel Macs are not supported.

1. Download [`semi-colon-macos-arm64.dmg`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-macos-arm64.dmg).
2. Double-click the downloaded file, then drag **semi-colon** onto **Applications**.
3. Open semi-colon from Applications. macOS blocks it, because the app is not signed with an
   Apple developer account. Close the warning with **Done** (not "Move to Bin").
4. Open **System Settings → Privacy & Security**, scroll down to the message about semi-colon
   and press **Open Anyway**. Enter your password if asked.
5. Open semi-colon again and choose **Open**. From now on it opens normally.

If macOS says the app is "damaged" instead, open **Terminal**, run this, and open the app again:

```sh
xattr -cr /Applications/semi-colon.app
```

**Update:** the **Update** button in the bottom bar lights up when a new version is out and opens
the download page. Download the new `.dmg` and drag it onto Applications again, choosing
**Replace**; your settings are kept. `semi-colon update` in a terminal says whether a new version is out.

**Remove:** drag semi-colon from Applications to the Bin.

The macOS build is new. Please
[open an issue](https://github.com/coleRodneyMigisha/semi-colon/issues) if something is wrong.

### Windows (preview)

1. Download [`semi-colon-windows-x86_64-setup.exe`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-windows-x86_64-setup.exe).
2. Open it. Windows shows **"Windows protected your PC"** because the installer is not signed with
   a paid certificate: click **More info**, then **Run anyway**.
3. Accept the licence and choose the extras: a desktop shortcut, and **Open with semi-colon** in
   the right-click menu. It installs for your account only and needs no administrator rights.
4. For the terminal to open **bash**, install Git for Windows (`winget install -e --id Git.Git`);
   without it the terminal opens PowerShell. PowerShell is always one click away: open the **New**
   menu in the terminal panel and choose **New PowerShell**.
5. Start semi-colon from the Start menu. To open folders from a terminal with `semi-colon .`, add
   `%LOCALAPPDATA%\Programs\semi-colon\bin` to your `PATH`.

**Without installing:** download
[`semi-colon-windows-x86_64.zip`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-windows-x86_64.zip), unzip it and run
`semi-colon\semi-colon.exe`.

**Update:** click the **Update** button in the bottom bar when it lights up. semi-colon downloads
the new installer, checks it, and restarts itself; your settings are kept. From a terminal,
`semi-colon update` checks and `semi-colon update --apply` installs.

**Remove:** **Settings → Apps → Installed apps → semi-colon → Uninstall**. Your settings stay in
`%APPDATA%\semi-colon`.

The Windows build is new. Please
[open an issue](https://github.com/coleRodneyMigisha/semi-colon/issues) if something is wrong.

### Tools for running your code

semi-colon uses the compilers and runtimes on your computer. Install only what you use. Your
settings are kept in `~/.config/semi-colon/` (on Windows, `%APPDATA%\semi-colon`), separate from any
Zed you have.

| For | Debian, Ubuntu | Fedora | macOS ([Homebrew](https://brew.sh)) |
|---|---|---|---|
| C, C++ | `sudo apt install build-essential cmake` | `sudo dnf install gcc gcc-c++ make cmake` | `xcode-select --install`, `brew install cmake` |
| C# | `sudo apt install dotnet-sdk-10.0` | `sudo dnf install dotnet-sdk-10.0` | `brew install --cask dotnet-sdk` |
| Go | `sudo apt install golang-go` | `sudo dnf install golang` | `brew install go` |
| Python | `sudo apt install python3 python3-venv` | `sudo dnf install python3` | `brew install python` |
| JavaScript, TypeScript | `sudo apt install nodejs npm` | `sudo dnf install nodejs` | `brew install node` |
| Java | `sudo apt install default-jdk` | `sudo dnf install java-latest-openjdk-devel` | `brew install openjdk` |
| R | `sudo apt install r-base` | `sudo dnf install R` | `brew install --cask r` |
| LaTeX preview | `sudo apt install latexmk texlive-latex-extra texlive-xetex poppler-utils` | `sudo dnf install latexmk texlive-scheme-medium poppler-utils` | `brew install --cask mactex-no-gui`, `brew install poppler` |

On **Windows**, run these in PowerShell, then restart semi-colon so it sees the new programs:

| For | Command |
|---|---|
| C, C++ (with make) | `winget install -e --id BrechtSanders.WinLibs.POSIX.UCRT` |
| CMake projects | `winget install -e --id Kitware.CMake` |
| C# | `winget install -e --id Microsoft.DotNet.SDK.10` |
| Go | `winget install -e --id GoLang.Go` |
| Python | `winget install -e --id Python.Python.3.13` |
| JavaScript, TypeScript | `winget install -e --id OpenJS.NodeJS.LTS` |
| Java | `winget install -e --id Microsoft.OpenJDK.21` |
| R | `winget install -e --id RProject.R` |
| LaTeX preview | `winget install -e --id MiKTeX.MiKTeX`, `winget install -e --id StrawberryPerl.StrawberryPerl`, `winget install -e --id oschwartz10612.Poppler` |

Rust is best installed with [rustup](https://rustup.rs). Where your distribution has no
`dotnet-sdk-10.0` package (Debian, older Ubuntu), follow
[Microsoft's instructions](https://learn.microsoft.com/dotnet/core/install/linux).

## Settings worth knowing

Open Settings with `Ctrl+Alt+S`. Under **Appearance**:

- **Theme:** *semi-colon Clay* (warm graphite, coral accent; the default) or *semi-colon Neo* (the
  original near-black look with a cyan accent and neon terminal colours).
- **Icon Style:** *Clay* (flat two-tone shapes), *Neo* (neon outlines) or *JetBrains* (flat colour).
  Each style has its own icon for about 125 languages and file types. Compiled programs with no
  extension get the program icon, and folders such as `src`, `tests` and `.git` carry three gears.
- **Accent Colour:** leave it empty to use the theme's own, or type a hex colour.
- **Icon Size:** in pixels, 12 to 28.

In the settings file they look like this:

```json
{
  "theme": { "mode": "dark", "dark": "semi-colon Neo" },
  "icon_style": "neo",
  "accent_color": "#ff6b57",
  "icon_size": 18,
  "tab_bar": { "position": "top" },
  "reduce_motion": "off"
}
```

`icon_size` is in pixels (12 to 28). The first time you start semi-colon a short tour points out
the main parts; open it again from the command palette (`Ctrl+Shift+P`, then "app tour: show").

`position` is `"top"` or `"bottom"`; right-clicking a file tab moves the bar too.

## Notebooks

Cells run on your computer, with the kernel the notebook names. `Shift+Enter` runs a cell and
moves on; `Ctrl+Shift+Enter` runs them all. If the package needed to run cells is missing
(`ipykernel` for Python, `IRkernel` for R), semi-colon asks before installing it: into the
project's own virtual environment if it has one, otherwise a private one. Saving keeps text,
tables and plots exactly as the kernel produced them.

A kernel runs code from the notebook's folder, so in a folder you have not trusted yet none is
started until you do; the notebook still opens, and its saved outputs still show.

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

## Git and GitHub

**Set up version control.** Open a folder that is not a git repository and the git panel offers two buttons:
**Initialize Repository** (a plain `git init`) and **Set up and publish…**. The second one makes the folder a
repository with a first commit, then asks where it should live: **Private on GitHub**, **Public on GitHub** or
**Only on this computer**. Choosing the computer needs no GitHub account. You can also run **github: publish**
from the command palette, and a push in a folder with no remote opens the same question.

**Sign in.** To push or pull over HTTPS, run **github: sign in** from the command palette. A window shows a
one-time code in large type (it is also copied to your clipboard and kept in a message at the bottom). Press
**Copy code and open GitHub**, enter the code on the GitHub page and approve; semi-colon finishes by itself.
The token stays in your own system keychain, so each person pushes to their own GitHub account, and it
answers git's github.com password prompts. If you push or publish without signing in, the sign-in starts by
itself. **github: sign out** removes it. SSH remotes, and any git credentials you already have, are not
affected: they keep working as before.

**Git without the terminal.** Stage, commit, amend, push, pull, fetch, branches, stash, tags, history and
conflicts are in the git panel. The panel's **…** menu adds what Zed leaves to the command line: **Merge
Branch…**, **Abort Merge**, **Undo a Commit (Revert)…**, **Rebase onto Branch…** (with **Continue** and **Abort**), **Delete Tag…** and **Set Name and Email for Commits…** (signing in to GitHub fills
these in for you). Cloning works for your private GitHub repositories once you are signed in.

## Run and debug

**▶** (**Shift+F10**) saves the file you are in and runs it in the terminal. The **bug** button
(**Shift+F9**) starts the debugger on it; set breakpoints by clicking left of a line number, or
with **Ctrl+F8**. The arrow beside them lists every task in the project.

| File | ▶ runs | Debugger |
|---|---|---|
| Python | the project's `.venv` Python, else `python3` | yes |
| JavaScript, TypeScript | `node` (TypeScript needs Node 22.6+, or `tsx` in the project) | yes |
| C, C++ | see below | yes (not for Makefile projects) |
| C# | `dotnet run` in a project; a single file needs .NET 10 | yes, in a project (on Linux: Ubuntu 24.04, Debian 13, Fedora 39 or newer) |
| Rust | `cargo run` in a project, else `rustc` | yes |
| Java | `java File.java`, or `mvn compile exec:java` beside a `pom.xml` | yes (needs a JDK) |
| R, shell | `Rscript`, `bash` | no |

The debuggers download themselves the first time. For anything ▶ does not cover, write a task or a
`.zed/debug.json`.

### C and C++

▶ picks how to build from what is in your project:

1. **`CMakeLists.txt`:** configures and builds with `cmake`, then runs the program (the one named
   like your file, if there are several).
2. **`Makefile`:** runs `make`, then `make run` if there is a `run` target, otherwise the program
   `make` built.
3. **Neither:** compiles the file with `main` together with the other `.c` (or `.cpp`) files
   beside it that have no `main`, so a program split over several files works, and a folder of
   separate exercises does too.

For a CMake project, ▶ also leaves `build/compile_commands.json` so completion understands your
include folders (not on Windows). Without CMake, if the editor underlines C++20 features that build
fine, add a file called `compile_flags.txt` containing `-std=c++20` to the folder.

### C#

▶ needs the .NET SDK. In a folder with a `.csproj` it runs the project; a single `.cs` file runs on
its own with .NET 10 or newer.

## LaTeX

In a `.tex` file press **▶** (or **Ctrl+Shift+V**, **⌘+Shift+V** on macOS). The PDF opens beside
the source and is rebuilt each time you save; errors appear above it with their line. Editing a
chapter file previews the whole document: semi-colon finds the main file, or you can name it with
`% !TEX root = ../main.tex` on the first line.

Papers that use `fontspec` or system fonts are built with XeLaTeX (`% !TEX program = lualatex`
or a `latexmkrc` overrides the choice).

A `latexmkrc` is a program, so it runs only once you have trusted the folder (the editor asks); until
then the document is built without it.

It uses your own LaTeX (`latexmk`, or `tectonic`) and poppler to draw the pages; see
[Tools for running your code](#tools-for-running-your-code).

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
| C# | the .NET SDK |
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

## Credits

- **JetBrains icon style:** 29 of these file icons are JetBrains' own, from the
  [IntelliJ Community](https://github.com/JetBrains/intellij-community) project
  (`platform/icons/src/expui`, Copyright 2000-2026 JetBrains s.r.o. and contributors, Apache
  License 2.0). The licence, the notice and the originals are in `build/brand/icons-src/jetbrains`.
  The rest are drawn for semi-colon in the same style.
- **Language and tool logos** belong to their owners. The icons that refer to them are redrawn for
  semi-colon, not copied, and do not imply any endorsement.
  semi-colon is not affiliated with or endorsed by JetBrains.
