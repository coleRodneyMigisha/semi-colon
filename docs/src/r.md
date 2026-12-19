# R

> Completion and linting need two R packages; ▶ runs files with Rscript.

## What you need

R, with the `languageserver` and `lintr` packages:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install r-base` |
| Fedora | `sudo dnf install R` |
| macOS (Homebrew) | `brew install --cask r` |
| Windows | `winget install -e --id RProject.R` |

## Run

**▶** runs the file with `Rscript`. There is no debugger for R. See [Run and debug](run-debug).

## Notebooks

`.ipynb` files can use an R kernel. If `IRkernel` is missing, semi-colon asks before installing it. See [Notebooks](notebooks).
