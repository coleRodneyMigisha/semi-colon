#!/bin/sh
# Checks install.sh against a made-up release in a temporary home folder:  sh packaging/test-install.sh
# Nothing outside that folder is touched, and nothing is downloaded.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "FAIL: $1" >&2; exit 1; }
id=io.github.coleRodneyMigisha.semicolon

pkg=$work/pkg/semi-colon.app
mkdir -p "$pkg/bin" "$pkg/libexec" "$pkg/lib" "$pkg/share/applications" "$work/rel" "$work/stub"
echo new > "$pkg/bin/semi-colon"
cp /bin/true "$pkg/libexec/semi-colon-editor"
printf '[Desktop Entry]\nTryExec=semi-colon\nExec=semi-colon %%U\nIcon=semi-colon\n' > "$pkg/share/applications/$id.desktop"
tar czf "$work/rel/semi-colon-linux-x86_64.tar.gz" -C "$work/pkg" semi-colon.app
(cd "$work/rel" && sha256sum semi-colon-linux-x86_64.tar.gz > SHA256SUMS)

# a home folder with a space, `&` and `|` in its name, and an older version installed
home="$work/a &b|c"
old_install() {
  rm -rf "$home"
  mkdir -p "$home/.local/lib/semi-colon.app/bin"
  echo old > "$home/.local/lib/semi-colon.app/bin/semi-colon"
}
installed() { cat "$home/.local/lib/semi-colon.app/bin/semi-colon" 2>/dev/null || echo nothing; }
install() { HOME="$home" XDG_DATA_HOME= SEMI_COLON_URL="file://$work/rel" sh "$1" >/dev/null 2>&1; }

# the disk fills while unpacking
old_install
printf '#!/bin/sh\nexit 2\n' > "$work/stub/tar"
chmod +x "$work/stub/tar"
if (PATH="$work/stub:$PATH" && install "$here/install.sh"); then fail "a failed unpack counted as success"; fi
[ "$(installed)" = old ] || fail "a failed unpack left $(installed) installed"

# `curl | sh` cut off after any line
lines=$(wc -l < "$here/install.sh")
n=1
while [ "$n" -lt "$lines" ]; do
  old_install
  head -n "$n" "$here/install.sh" > "$work/cut.sh"
  install "$work/cut.sh" || true
  got=$(installed)
  [ "$got" = old ] || [ "$n" -ge "$((lines - 1))" ] || fail "cut after line $n left $got installed"
  n=$((n + 1))
done

# a normal update
old_install
install "$here/install.sh" || fail "the install did not finish"
[ "$(installed)" = new ] || fail "the new version is not in place"
desktop="$home/.local/share/applications/$id.desktop"
grep -qxF "TryExec=$home/.local/bin/semi-colon" "$desktop" || fail "TryExec: $(grep TryExec "$desktop")"
grep -qxF "Exec=\"$home/.local/bin/semi-colon\" %U" "$desktop" || fail "Exec: $(grep '^Exec' "$desktop")"
grep -qxF "Icon=$home/.local/lib/semi-colon.app/share/icons/hicolor/512x512/apps/semi-colon.png" "$desktop" || fail "Icon"
[ ! -e "$home/.local/lib/.semi-colon.new" ] && [ ! -e "$home/.local/lib/.semi-colon.old" ] || fail "temporary folders left behind"
echo "install.sh: ok"
