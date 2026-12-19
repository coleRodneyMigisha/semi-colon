# Tools for running your code

> semi-colon uses the compilers and runtimes on your computer. Install only what you use.

Your settings are kept in `~/.config/semi-colon/` (on Windows, `%APPDATA%\semi-colon`), separate from any Zed you have.

## Linux and macOS

| For | Debian, Ubuntu | Fedora | macOS (Homebrew) |
|---|---|---|---|
| C, C++ | `sudo apt install build-essential cmake` | `sudo dnf install gcc gcc-c++ make cmake` | `xcode-select --install`, `brew install cmake` |
| C# | `sudo apt install dotnet-sdk-10.0` | `sudo dnf install dotnet-sdk-10.0` | `brew install --cask dotnet-sdk` |
| Go | `sudo apt install golang-go` | `sudo dnf install golang` | `brew install go` |
| Python | `sudo apt install python3 python3-venv` | `sudo dnf install python3` | `brew install python` |
| JavaScript, TypeScript | `sudo apt install nodejs npm` | `sudo dnf install nodejs` | `brew install node` |
| Java | `sudo apt install default-jdk` | `sudo dnf install java-latest-openjdk-devel` | `brew install openjdk` |
| R | `sudo apt install r-base` | `sudo dnf install R` | `brew install --cask r` |
| LaTeX preview | `sudo apt install latexmk texlive-latex-extra texlive-xetex poppler-utils` | `sudo dnf install latexmk texlive-scheme-medium poppler-utils` | `brew install --cask mactex-no-gui`, `brew install poppler` |

## Windows

Run these in PowerShell, then restart semi-colon so it sees the new programs:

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

## Notes

Rust is best installed with [rustup](https://rustup.rs). Where your distribution has no `dotnet-sdk-10.0` package (Debian, older Ubuntu), follow [Microsoft's instructions](https://learn.microsoft.com/dotnet/core/install/linux).
