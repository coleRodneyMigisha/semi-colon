# Install on Windows

> Windows 10 (1809 or newer) and Windows 11, x86_64. This build is a preview.

## Install

1. Download [`semi-colon-windows-x86_64-setup.exe`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-windows-x86_64-setup.exe).
2. Open it. Windows shows **"Windows protected your PC"** because the installer is not signed with a paid certificate: click **More info**, then **Run anyway**.
3. Accept the licence and choose the extras: a desktop shortcut, and **Open with semi-colon** in the right-click menu. It installs for your account only and needs no administrator rights.
4. For the terminal to open **bash**, install Git for Windows (`winget install -e --id Git.Git`); without it the terminal opens PowerShell. PowerShell is always one click away: open the **New** menu in the terminal panel and choose **New PowerShell**.
5. Start semi-colon from the Start menu. To open folders from a terminal with `semi-colon .`, add `%LOCALAPPDATA%\Programs\semi-colon\bin` to your `PATH`.

**Without installing:** download [`semi-colon-windows-x86_64.zip`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-windows-x86_64.zip), unzip it and run `semi-colon\semi-colon.exe`.

## Update and remove

**Update:** click the **Update** button in the bottom bar when it lights up. semi-colon downloads the new installer, checks it, and restarts itself; your settings are kept. From a terminal, `semi-colon update` checks and `semi-colon update --apply` installs.

**Remove:** **Settings → Apps → Installed apps → semi-colon → Uninstall**. Your settings stay in `%APPDATA%\semi-colon`.

> The Windows build is new. Please [open an issue](https://github.com/coleRodneyMigisha/semi-colon/issues) if something is wrong.
