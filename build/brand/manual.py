"""v0.8.6: Help -> Documentation opens the semi-colon manual (the docs/ folder, published with GitHub Pages)
instead of Zed's own documentation."""

MANUAL_URL = "https://colerodneymigisha.github.io/semi-colon/"


def apply(edit, read, write):
    edit("crates/zed/src/zed/app_menus.rs", 'url: "https://zed.dev/docs".into(),',
         f'url: "{MANUAL_URL}".into(),')
