# Run and debug

> ▶ runs the file you are in; the bug button debugs it.

## Run and debug a file

**▶** (**Shift+F10**) saves the file you are in and runs it in the terminal. The **bug** button (**Shift+F9**) starts the debugger on it; set breakpoints by clicking left of a line number, or with **Ctrl+F8**. The arrow beside them lists every task in the project.

## What each language does

| File | ▶ runs | Debugger |
|---|---|---|
| Python | the project's `.venv` Python, else `python3` | yes |
| JavaScript, TypeScript | `node` (TypeScript needs Node 22.6+, or `tsx` in the project) | yes |
| C, C++ | see [C and C++](cpp) | yes (not for Makefile projects) |
| C# | `dotnet run` in a project; a single file needs .NET 10 | yes, in a project (on Linux: Ubuntu 24.04, Debian 13, Fedora 39 or newer) |
| Rust | `cargo run` in a project, else `rustc` | yes |
| Java | `java File.java`, or `mvn compile exec:java` beside a `pom.xml` | yes (needs a JDK) |
| R, shell | `Rscript`, `bash` | no |

The debuggers download themselves the first time. For anything ▶ does not cover, write a task or a `.zed/debug.json`.

## The language pages

Each language has its own page with what to install and how it runs: [Python](python), [JavaScript and TypeScript](javascript), [C and C++](cpp), [C#](csharp), [Java](java), [Rust](rust), [R](r) and [SQL](sql).
