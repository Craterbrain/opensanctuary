# UI icons

One folder per color theme (`orange`, `slate`, `gold`, `white`, `crimson`), each with the
same 135 icons on a 24x24 grid. Each file is self-contained (its colors are in an
inline `<style>`), so it works as a plain `<img src="icons/<color>/<name>.svg">`.

The ribbon in `index.html` uses `icons/orange/`. To switch the ribbon to another
color, change the folder in those `<img>` paths.

**Adding icons: author `crimson/` only.** The other four sets are generated:
write `crimson/<name>.svg`, then run `bun icons/derive_sets.ts` from `web/` (the unit
test fails if the derived sets are stale). Never hand-edit `orange/`, `slate/`,
`gold/` or `white/`.

Icon format (copy an existing crimson icon): `viewBox="0 0 24 24"`, 2px round
strokes, a `<style>` listing only the classes the icon uses -- `stroke-red` /
`fill-red` (main), `stroke-light-red` / `fill-light-red` (highlight, secondary
details) and `stroke-dark-red` / `fill-dark-red` (accent, structural parts) -- with
the `stroke-*` rules before the `fill-*` rules (an element with both needs the
fill to win). Colors: main `#f43f5e`, light `#fda4af`, dark `#e11d48`.

All five sets are two-tone: a main color, a lighter highlight on secondary
details and a darker accent on structural parts. The tone assignment comes from
`crimson` (split from its sheet); the others reuse it with their own colors.
`orange` uses the app brand colors (`--os-brand-primary` `#FF5722`,
`--os-brand-amber` `#FFA726`, `--os-brand-flame` `#D84315`). The sheets in
`docs/icons/` are the original flat designs for slate, gold and white.

The source sheets (all icons in one preview image per color) are in
`docs/icons/`. These per-icon files were split out of them; if you edit a sheet,
re-split rather than editing both.

Packaging: `Cargo.toml` lists each color folder in both asset lists (main and
`no-tv-apk`) -- add a line there when adding a color. The tarball and Windows
installer scripts copy the whole `web/icons` directory.

## Color themes

Each set has a matching interface color theme (`colors` in
`src/core/icon_sets.ts`), applied by overriding the `--os-brand-*` CSS variables
that `tokens.css` defines and every page builds its accents from. In Settings > Theme the two are one
cohesive theme by default (`themeLinked`); turn that off to pick the icon set
(`iconSet`) and the color theme (`colorTheme`) independently. Keep white text
readable on each theme's `primary` (a unit test checks this).

## Emoji in the UI

The console no longer shows emoji where an icon exists: `src/core/emoji_icons.ts`
converts the glyphs listed in `emoji-map.json` into `<img data-icon>` elements as text is
rendered (so every icon follows the Settings > Theme choice). To add or change one:
make the icon (see "Adding icons"), then add the glyph to `emoji-map.json`.

- Where one emoji means different things at different call sites, write
  `{icon:name}` in the string/markup instead of the glyph; list it under the glyph's
  `contexts` in the map so the decision is recorded.
- Glyphs that are also plain text (`×` in "1920×1080", `−`) are not in the map; use the
  `{icon:name}` token on the button.
- Left alone on purpose: inputs, `<option>`s, `[contenteditable]`, anything marked
  `data-no-iconify`, the slide canvases (`.canvas-16-9`) and tree carets. Tooltips
  (`title=`) can't show images, so emoji set there stay text.
- Icons on a solid brand-colored background are drawn white by a block at the end of
  `style.css`; add new "primary background" selectors there.

## Icons in plugin pages

Sandboxed plugin pages (docs/PLUGINS.md) use these same icons: the host serves
`icons/<set>/<name>.svg` to an approved plugin frame as `__os/icons/<set>/<name>.svg` and the map in
`emoji-map.json` as `__os/icons.js`, and the plugin SDK (`plugins/_shared/sdk.js`) swaps emoji for
them the way `emoji_icons.ts` does. `scissors` was added for the Video Downloader's SponsorBlock option.
