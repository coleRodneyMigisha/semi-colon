# Python

> Completion, errors and running with the project's own environment.

## What you need

Nothing for completion and errors. To run code, install Python:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install python3 python3-venv` |
| Fedora | `sudo dnf install python3` |
| macOS (Homebrew) | `brew install python` |
| Windows | `winget install -e --id Python.Python.3.13` |

## Run and debug

**▶** runs the file with the project's `.venv` Python, else `python3`. The bug button starts the debugger. See [Run and debug](run-debug).

## Notebooks

`.ipynb` files run with a Python kernel. If `ipykernel` is missing, semi-colon asks before installing it, into the project's virtual environment if it has one. See [Notebooks](notebooks).
