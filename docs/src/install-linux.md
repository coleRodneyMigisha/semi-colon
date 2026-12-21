# Install on Linux

> semi-colon runs on x86_64 Linux with glibc 2.35 or newer: Ubuntu 22.04+, Debian 12+, Fedora 37+, Arch, CachyOS, Manjaro, openSUSE and similar.

## Debian, Ubuntu and relatives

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

5. Start it from your application menu, or type `semi-colon`. To open a project: `semi-colon path/to/project`.

**Update:** `sudo apt update && sudo apt upgrade`

**Remove:**

```sh
sudo apt remove semi-colon
sudo rm /etc/apt/sources.list.d/semi-colon.list /etc/apt/keyrings/semi-colon.asc
```

## Any Linux distribution, without root

This installs into your home folder (`~/.local`).

1. Open a terminal. You need `curl`.
2. Install:

```sh
curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/install.sh | sh
```

3. Start it from your application menu, or type `semi-colon`. If the command is not found, add `~/.local/bin` to your `PATH` (for bash: `echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc`, then open a new terminal).

**Update:** click the **Update** button in the bottom bar when it lights up. Or, in a terminal, `semi-colon update` says whether a new version is out and `semi-colon update --apply` installs it. Running the install command again also works.

**Remove:**

```sh
curl -fsSL https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/install.sh | sh -s -- --uninstall
```

**Fedora, Arch, CachyOS and other non-Debian systems:** the script is the way to install. You do not need a package for sound or the C++ runtime; semi-colon brings what it needs, and the script tells you if anything is still missing.

## If the window does not open

semi-colon draws with Vulkan, so it needs your graphics card's Vulkan driver. The install script prints the exact command for your system if the driver is missing. For reference:

| System | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install mesa-vulkan-drivers libvulkan1` |
| Fedora | `sudo dnf install mesa-vulkan-drivers vulkan-loader` |
| Arch, CachyOS, Manjaro | `sudo pacman -S vulkan-icd-loader` plus your card's driver: `vulkan-radeon` (AMD), `vulkan-intel` (Intel) or `nvidia-utils` (NVIDIA) |
| openSUSE | `sudo zypper install libvulkan1 Mesa-vulkan-device-select` |

Then run `semi-colon --foreground` in a terminal to see any error, and [open an issue](https://github.com/coleRodneyMigisha/semi-colon/issues) with what it prints.
