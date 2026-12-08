#!/usr/bin/env bash
# Build semi-colon.app and a .dmg on an Apple Silicon Mac with Xcode.   mac.sh <version> <outdir>
# Signed ad hoc (no Apple developer account), so the first launch needs the user's approval.
set -euo pipefail
version=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
repo=$(cd "$(dirname "$0")/.." && pwd)
src=${SEMI_COLON_SRC:-$repo/build/zed-src}

[ -d "$src" ] || git clone --depth 1 --branch v1.31.0 https://github.com/zed-industries/zed.git "$src"
python3 "$repo/build/brand/apply.py" "$src"
cd "$src"

export ZED_RELEASE_CHANNEL=$(<crates/zed/RELEASE_CHANNEL)
export ZED_BUNDLE=true
export ZED_UPDATE_EXPLANATION="Download the new version from github.com/coleRodneyMigisha/semi-colon/releases"
export MACOSX_DEPLOYMENT_TARGET=12.0
export CXXFLAGS="-stdlib=libc++"
# the free GitHub Mac runner has 7 GB of memory: trade a little speed for a build that fits
export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_NET_GIT_FETCH_WITH_CLI=true CARGO_NET_RETRY=10

rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install
script/generate-licenses
cargo build --release --package zed --bin semi-colon
cargo build --release --package cli

app=$out/semi-colon.app
rm -rf "$app" && mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/semi-colon target/release/cli "$app/Contents/MacOS/"
strip -x "$app/Contents/MacOS/semi-colon" "$app/Contents/MacOS/cli"

icons=$(mktemp -d)/semi-colon.iconset
mkdir -p "$icons"
for size in 16 32 128 256 512; do
  sips -z $size $size "$repo/build/brand/app-icon@2x.png" --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) "$repo/build/brand/app-icon@2x.png" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/semi-colon.icns"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>io.github.coleRodneyMigisha.semicolon</string>
  <key>CFBundleName</key><string>semi-colon</string>
  <key>CFBundleDisplayName</key><string>semi-colon</string>
  <key>CFBundleExecutable</key><string>semi-colon</string>
  <key>CFBundleIconFile</key><string>semi-colon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key><array><dict>
    <key>CFBundleTypeRole</key><string>Editor</string>
    <key>LSHandlerRank</key><string>Alternate</string>
    <key>LSItemContentTypes</key><array><string>public.text</string><string>public.source-code</string><string>public.folder</string></array>
  </dict></array>
</dict></plist>
PLIST

codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

dmg=$(mktemp -d)
cp -R "$app" "$dmg/"
ln -s /Applications "$dmg/Applications"
hdiutil create -volname semi-colon -srcfolder "$dmg" -ov -format UDZO "$out/semi-colon-macos-arm64.dmg"
(cd "$out" && shasum -a 256 semi-colon-macos-arm64.dmg > semi-colon-macos-arm64.dmg.sha256)
