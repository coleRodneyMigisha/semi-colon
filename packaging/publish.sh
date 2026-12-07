#!/bin/sh
# Sign the draft release's apt index with the local key, then publish it.   publish.sh v0.1.0
# The key lives only in $SEMI_COLON_GNUPGHOME on the maintainer's machine.
set -eu
tag=$1
export GNUPGHOME=${SEMI_COLON_GNUPGHOME:-$HOME/.config/semi-colon-signing}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
gh release download "$tag" --repo coleRodneyMigisha/semi-colon -p Release
gpg --batch --yes --armor --detach-sign -o Release.gpg Release
gpg --batch --yes --clearsign -o InRelease Release
gpg --batch --armor --export > semi-colon.asc
gh release upload "$tag" --repo coleRodneyMigisha/semi-colon --clobber Release.gpg InRelease semi-colon.asc
gh release edit "$tag" --repo coleRodneyMigisha/semi-colon --draft=false --latest
echo "published $tag"
