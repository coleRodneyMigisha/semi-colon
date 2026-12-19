# Build it yourself

> semi-colon is open source: this repository plus an unmodified Zed checkout is the complete source of each release.

## Build

```sh
sh build/compile.sh     # Docker; about 40 GB of disk and 16 GB of memory
```

## How it is made

`build/brand/` holds every change as scripts applied to an unmodified Zed v1.31.0 checkout (commit `d62d34e7670e83f6972ce583a54530bab66e8d9e`). That tag plus this repository is the complete source of each release. Releases are built by GitHub Actions from the tagged commit.

## This manual

The manual is the `docs/` folder. The pages are Markdown files in `docs/src/`; run `python3 docs/build.py` to rebuild the site, which is published with GitHub Pages.
