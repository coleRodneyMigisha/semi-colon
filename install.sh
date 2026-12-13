#!/bin/sh
# Install semi-colon for the current user, on any x86_64 Linux with glibc 2.35 or newer.
# No root needed.   install.sh            install or update
#                   install.sh --uninstall   remove (your settings are kept)
set -eu
base=${SEMI_COLON_URL:-https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download}
name=semi-colon-linux-x86_64.tar.gz
id=io.github.coleRodneyMigisha.semicolon
app=$HOME/.local/lib/semi-colon.app
bin=$HOME/.local/bin/semi-colon
share=${XDG_DATA_HOME:-$HOME/.local/share}
desktop=$share/applications/$id.desktop

if [ "${1:-}" = --uninstall ]; then
  rm -rf "$app" "$bin" "$desktop"
  echo "semi-colon removed. Settings are still in ~/.config/semi-colon."
  exit 0
fi
[ "$(uname -m)" = x86_64 ] || { echo "semi-colon is built for x86_64 only, for now." >&2; exit 1; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# a slow or unsteady connection can break a download off part way: carry on from where it stopped
for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
  curl -fL --progress-bar -C - -o "$tmp/$name" "$base/$name" && break
  [ "$attempt" = 12 ] && { echo "could not download semi-colon; check the connection and try again" >&2; exit 1; }
  echo "the connection dropped; carrying on..." >&2
  sleep 3
done
curl -fsSL -o "$tmp/SHA256SUMS" "$base/SHA256SUMS"
(cd "$tmp" && grep " $name\$" SHA256SUMS | sha256sum -c - >/dev/null) || { echo "download is damaged; try again" >&2; exit 1; }

mkdir -p "$HOME/.local/lib" "$HOME/.local/bin" "$share/applications"
rm -rf "$app"
tar xzf "$tmp/$name" -C "$HOME/.local/lib"
ln -sf "$app/bin/semi-colon" "$bin"

# sound library: not installed on every desktop (a clean Fedora or Arch lacks it); use our copy only if the system has none
if ldd "$app/libexec/semi-colon-editor" 2>/dev/null | grep -q 'libasound.so.2 => not found'; then
  cp "$app/lib-fallback/libasound.so.2" "$app/lib/" 2>/dev/null || true
fi
rm -rf "$app/lib-fallback"
sed -e '/^#/d' \
    -e "s|^TryExec=.*|TryExec=$bin|" \
    -e "s|^Exec=semi-colon|Exec=$bin|" \
    -e "s|^Icon=.*|Icon=$app/share/icons/hicolor/512x512/apps/semi-colon.png|" \
    "$app/share/applications/$id.desktop" > "$desktop"

# anything still missing: say exactly what to install on this distribution
distro=$(. /etc/os-release 2>/dev/null; echo "${ID:-} ${ID_LIKE:-}")
case " $distro " in
  *" fedora "*|*" rhel "*|*" centos "*) vk="sudo dnf install vulkan-loader mesa-vulkan-drivers" ;;
  *" arch "*|*" cachyos "*|*" manjaro "*|*" endeavouros "*) vk="sudo pacman -S vulkan-icd-loader   (and your GPU driver: vulkan-radeon, vulkan-intel or nvidia-utils)" ;;
  *" suse "*|*" opensuse "*) vk="sudo zypper install libvulkan1 Mesa-vulkan-device-select" ;;
  *" debian "*|*" ubuntu "*) vk="sudo apt install mesa-vulkan-drivers libvulkan1" ;;
  *) vk="install your distribution's Vulkan loader and your GPU's Vulkan driver" ;;
esac
missing=$(ldd "$app/libexec/semi-colon-editor" 2>/dev/null | awk '/not found/{print $1}' | tr '\n' ' ')
[ -n "$missing" ] && echo "Missing system libraries: $missing" >&2
have_icd=
for f in /usr/share/vulkan/icd.d/*.json /etc/vulkan/icd.d/*.json /usr/local/share/vulkan/icd.d/*.json; do
  [ -e "$f" ] && have_icd=1
done
if [ -z "$have_icd" ]; then
  echo "No Vulkan graphics driver found, and semi-colon needs one to draw its window. On this system: $vk" >&2
fi

echo "semi-colon installed. Start it with: semi-colon"
case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) echo "Add ~/.local/bin to your PATH first." ;; esac
