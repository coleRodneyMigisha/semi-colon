#!/bin/sh
# Type-check the patched editor (no linking, no bundle): catches compile errors in an hour instead of a full release build.
# Run by .github/workflows/check.yml; also works locally with 16 GB of memory and 40 GB of disk.
set -eu
cd "$(dirname "$0")"
docker build -t semi-colon-builder .
docker run --rm \
  -e CARGO_NET_GIT_FETCH_WITH_CLI=true -e CARGO_NET_RETRY=10 \
  -e ZED_UPDATE_EXPLANATION="semi-colon is updated through your package manager." \
  -v "$PWD/brand:/brand:ro" \
  semi-colon-builder bash -c \
  'cd /src && python3 /brand/apply.py /src && cargo check -p zed --release --message-format short 2>&1 | tail -80'
