#!/bin/sh
# Build semi-colon in Docker. The tarball lands in build/out/.
# Needs about 40 GB of disk and 16 GB of memory.
set -eu
cd "$(dirname "$0")"
mkdir -p out
docker build -t semi-colon-builder .
docker run --rm \
  -e CARGO_NET_GIT_FETCH_WITH_CLI=true -e CARGO_NET_RETRY=10 \
  -e CARGO_PROFILE_RELEASE_DEBUG="${CARGO_PROFILE_RELEASE_DEBUG:-0}" \
  -e ZED_UPDATE_EXPLANATION="semi-colon is updated through your package manager." \
  -v "$PWD/brand:/brand:ro" -v "$PWD/out:/out" \
  semi-colon-builder bash -c \
  'cd /src && python3 /brand/apply.py /src && ./script/bundle-linux --skip-sentry && cp target/release/semi-colon-linux-*.tar.gz /out/'
