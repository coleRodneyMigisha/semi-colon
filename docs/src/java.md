# Java

> Completion and errors need nothing; running code needs a JDK.

## What you need

Nothing for completion and errors: a JDK is fetched for the language server. To run code you need a JDK:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install default-jdk` |
| Fedora | `sudo dnf install java-latest-openjdk-devel` |
| macOS (Homebrew) | `brew install openjdk` |
| Windows | `winget install -e --id Microsoft.OpenJDK.21` |

## Run and debug

**▶** runs `java File.java`, or `mvn compile exec:java` beside a `pom.xml`. The bug button starts the debugger, which needs a JDK. See [Run and debug](run-debug).
