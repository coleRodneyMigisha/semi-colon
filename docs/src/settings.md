# Settings and themes

> Open Settings with `Ctrl+Alt+S`.

## Appearance

Under **Appearance**:

- **Theme:** *semi-colon Clay* (warm graphite, coral accent; the default) or *semi-colon Neo* (the original near-black look with a cyan accent and neon terminal colours).
- **Icon Style:** *Clay* (flat two-tone shapes), *Neo* (neon outlines) or *JetBrains* (flat colour).
  Each style has its own icon for about 125 languages and file types. Compiled programs with no
  extension get the program icon, and folders such as `src`, `tests` and `.git` carry three gears.
- **Accent Colour:** leave it empty to use the theme's own, or type a hex colour.
- **Icon Size:** in pixels, 12 to 28.

## The settings file

In the settings file the same options look like this:

```json
{
  "theme": { "mode": "dark", "dark": "semi-colon Neo" },
  "icon_style": "neo",
  "accent_color": "#ff6b57",
  "icon_size": 18,
  "tab_bar": { "position": "top" },
  "reduce_motion": "off"
}
```

`icon_size` is in pixels (12 to 28). `position` is `"top"` or `"bottom"`; right-clicking a file tab moves the bar too.

## Where settings live

Your settings are kept in `~/.config/semi-colon/` (on Windows, `%APPDATA%\semi-colon`), separate from any Zed you have.

## Defaults

semi-colon starts with the JetBrains keymap, autosave on, AI completion off, and no usage data collected.
