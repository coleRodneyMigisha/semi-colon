#!/bin/sh
# Turn the built tarball into the release files: .deb, portable tarball, apt index, checksums.
# Run on Debian or Ubuntu with apt-utils:  package.sh <tarball> <version> <outdir>
set -eu
tarball=$1 version=$2 out=$(mkdir -p "$3" && cd "$3" && pwd)
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
root=$work/root
trap 'rm -rf "$work"' EXIT

mkdir -p "$root/usr/lib" "$root/usr/bin" "$root/usr/share/doc/semi-colon" "$root/DEBIAN"
tar xzf "$tarball" -C "$root/usr/lib"
app=$root/usr/lib/semi-colon
mv "$root/usr/lib/semi-colon.app" "$app"
cp -r "$app/share/." "$root/usr/share/"
rm -rf "$app/share"
sed -i '/^#/d' "$root"/usr/share/applications/*.desktop
ln -s ../lib/semi-colon/bin/semi-colon "$root/usr/bin/semi-colon"
gzip -9nc "$app/licenses.md" > "$root/usr/share/doc/semi-colon/third-party-licenses.md.gz"
rm "$app/licenses.md"
cp "$here/LICENSE" "$root/usr/share/doc/semi-colon/copyright"

cat > "$root/DEBIAN/control" <<EOF
Package: semi-colon
Version: $version
Architecture: amd64
Maintainer: coleRodneyMigisha <coleRodneyMigisha@users.noreply.github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libglib2.0-0t64 | libglib2.0-0, libasound2t64 | libasound2, zlib1g, libvulkan1
Recommends: mesa-vulkan-drivers, git, fontconfig
Section: editors
Priority: optional
Homepage: https://github.com/coleRodneyMigisha/semi-colon
Description: lightweight code editor with a JetBrains feel, built on Zed
 semi-colon is a fork of the Zed editor with its own layout, theme, file icons,
 defaults and small animations. It is not affiliated with Zed Industries.
EOF

dpkg-deb --root-owner-group -Zxz --build "$root" "$out/semi-colon_${version}_amd64.deb"
cp "$tarball" "$out/semi-colon-linux-x86_64.tar.gz"
cp "$here/install.sh" "$out/install.sh"

cd "$out"
apt-ftparchive packages . > Packages
gzip -9nkf Packages
apt-ftparchive -o APT::FTPArchive::Release::Origin=semi-colon \
  -o APT::FTPArchive::Release::Label=semi-colon release . > "$work/Release"
mv "$work/Release" Release
sha256sum "semi-colon_${version}_amd64.deb" semi-colon-linux-x86_64.tar.gz install.sh > SHA256SUMS
