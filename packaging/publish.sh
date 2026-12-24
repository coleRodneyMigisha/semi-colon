#!/bin/sh
# Sign the draft release's apt index with the local key, then publish it.   publish.sh v0.1.0
# The key lives only in $SEMI_COLON_GNUPGHOME on the maintainer's machine.
set -eu
tag=$1
export GNUPGHOME=${SEMI_COLON_GNUPGHOME:-$HOME/.config/semi-colon-signing}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
gh release download "$tag" --repo coleRodneyMigisha/semi-colon -p Release -p SHA256SUMS
# The Windows and macOS builds are added after SHA256SUMS is written, each with its own checksum file.
# List them too: the Windows updater looks there.
if gh release download "$tag" --repo coleRodneyMigisha/semi-colon -p '*.sha256'; then
  for sum in *.sha256; do
    tr -d '\r' < "$sum" | while read -r hash file; do
      grep -qF "  $file" SHA256SUMS || printf '%s  %s\n' "$hash" "$file" >> SHA256SUMS
    done
  done
else
  echo "warning: the Windows and macOS builds are not on the release yet; run this again once they are" >&2
fi
gpg --batch --yes --armor --detach-sign -o Release.gpg Release
gpg --batch --yes --clearsign -o InRelease Release
gpg --batch --armor --export > semi-colon.asc
gh release upload "$tag" --repo coleRodneyMigisha/semi-colon --clobber Release.gpg InRelease semi-colon.asc SHA256SUMS
gh release edit "$tag" --repo coleRodneyMigisha/semi-colon --draft=false --latest
echo "published $tag"
