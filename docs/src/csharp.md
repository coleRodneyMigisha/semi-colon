# C#

> ▶ runs a project with `dotnet run`, or a single file with .NET 10.

## What you need

The .NET SDK for completion and for running:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install dotnet-sdk-10.0` |
| Fedora | `sudo dnf install dotnet-sdk-10.0` |
| macOS (Homebrew) | `brew install --cask dotnet-sdk` |
| Windows | `winget install -e --id Microsoft.DotNet.SDK.10` |

Where your distribution has no `dotnet-sdk-10.0` package (Debian, older Ubuntu), follow [Microsoft's instructions](https://learn.microsoft.com/dotnet/core/install/linux).

## Run and debug

▶ needs the .NET SDK. In a folder with a `.csproj` it runs the project; a single `.cs` file runs on its own with .NET 10 or newer.

The debugger works in a project (on Linux: Ubuntu 24.04, Debian 13, Fedora 39 or newer). See [Run and debug](run-debug).
