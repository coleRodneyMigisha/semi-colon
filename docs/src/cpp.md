# C and C++

> ▶ builds with CMake, make, or the file itself, depending on your project.

## What you need

Nothing for completion and errors. To build and run:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install build-essential cmake` |
| Fedora | `sudo dnf install gcc gcc-c++ make cmake` |
| macOS | `xcode-select --install`, `brew install cmake` |
| Windows (with make) | `winget install -e --id BrechtSanders.WinLibs.POSIX.UCRT` |
| Windows (CMake projects) | `winget install -e --id Kitware.CMake` |

## How ▶ builds

▶ picks how to build from what is in your project:

1. **`CMakeLists.txt`:** configures and builds with `cmake`, then runs the program (the one named like your file, if there are several).
2. **`Makefile`:** runs `make`, then `make run` if there is a `run` target, otherwise the program `make` built.
3. **Neither:** compiles the file with `main` together with the other `.c` (or `.cpp`) files beside it that have no `main`, so a program split over several files works, and a folder of separate exercises does too.

## Completion

For a CMake project, ▶ also leaves `build/compile_commands.json` so completion understands your include folders (not on Windows). Without CMake, if the editor underlines C++20 features that build fine, add a file called `compile_flags.txt` containing `-std=c++20` to the folder.

## Debug

The bug button debugs C and C++ (not for Makefile projects). See [Run and debug](run-debug).
