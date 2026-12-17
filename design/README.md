# Onda

A personal music player for Windows with a cel-shaded look: thick ink outlines, hard shadows, flat tones and a slight forward lean. It is inspired by early-2000s street and graffiti games in general, and borrows no characters, logos, lettering or art from any of them. Dark is the default theme.

## Principles

1. **Read first, then hit.** The library is used every day, so text and controls are calm. The attitude goes on edges, shadows, titles and the one lime action.
2. **Flat and outlined.** Every box has an ink outline (`stroke-2`) and, if it is raised, a hard shadow (`shadow-1`…`shadow-3`) with no blur. No gradients, no glows, no soft shadows.
3. **One loud thing per screen.** Lime (`lime`) marks the main action: play/pause, the active nav item, the primary button. Never more than one lime slab in a single control group.
4. **Lean forward.** Selected and primary elements lean by `slant` (−6°). Their text is counter-skewed so it stays upright; only display titles stay slanted.
5. **Light on resources.** Everything is drawn with CSS (borders, box-shadow, skew, a radial-gradient halftone). No textures, no image backgrounds, no animation libraries.

## Content

- UI copy is English, sentence case for labels and buttons ("Add folder", "Recently added"), UPPERCASE only for display titles and section labels.
- Short and literal: "Watching 2 folders", "Server stopped", "FLAC · 16/44.1". No exclamation marks, no emoji.
- Numbers, durations, formats and counts use the mono face.

## Colour

Two themes: **dark** (default) and **light**. The light theme is defined but parked for now.

| Role | Tokens |
| --- | --- |
| Grounds | `bg` (main area, carries the halftone), `surface` (sidebar, player bar, inputs), `surface-2` (hover, menus) |
| Lines and shadows | `ink` for every outline; `shade` for every hard shadow (teal in dark so it shows on `bg`) |
| Text | `text`, `text-muted` (both pass 4.5:1 on `bg` and `surface`) |
| Action | `lime` + `on-lime` (play, active nav, primary); `accent` + `on-accent` (selected tab, progress fill) |
| Extras | `title-pop` (title shadow), `sticker` (New), `danger`, `focus` |
| Cover filter | `art-1`…`art-6` |
| Vinyl | `label-1`…`label-7` (random label colour per track), `vinyl`, `vinyl-groove`, `vinyl-rim`, `vinyl-ink`, `arm-metal` |

## Type

All three families are on Google Fonts under the SIL Open Font License 1.1 and are bundled with the app (woff2, Latin subset), not loaded from the web.

- **Archivo** (`display`): titles, wordmark, section labels. Heavy (800–900) and condensed with `font-stretch` 70–80%.
- **Space Grotesk** (`ui`): everything you read and click.
- **JetBrains Mono** (`mono`): durations, counts, formats, years, status.

## Shape and depth

- Outlines: `stroke-2` (3px) on cards, inputs, buttons and panels; `stroke-1` (2px) on chips, sliders and dividers.
- Radius: `radius-1` (3px) everywhere; `radius-0` for chips and stickers.
- Shadows: offset down-right, colour `shade`. `shadow-1` small controls, `shadow-2` cards and covers, `shadow-3` hero cover and Loud intensity.
- Halftone: `radial-gradient(var(--dot) 1.1px, transparent 1.6px)` at 7px on `bg`, 5px over covers.

## Intensity

The same tokens drive three intensities, which can become a user setting:

| | Clean | Mid (default) | Loud |
| --- | --- | --- | --- |
| Outline | `stroke-1` | `stroke-2` | `stroke-2` |
| Shadow | 2px | `shadow-2` | `shadow-3` |
| Slant | 0 | `slant` | `slant-loud` |
| Halftone | off | on | on, plus stickers, tape, stripes and a giant outlined title |

## Cover filter

Album covers are shown cel-shaded so the library looks unified:

1. At import, the Rust side posterizes each cover: map luminance into six bands and replace each band with `art-5`, `art-1`, `art-4`, `art-2`, `art-3`, `art-6` (darkest to lightest) for the active theme.
2. Optionally add ink edges (a Sobel edge pass thresholded into `ink`, 1–2px).
3. Cache the result as a small WebP per theme (e.g. 300px and 600px); keep the original untouched. Switching the filter off shows the original.

## Iconography

Own 24px icons drawn with a 2.4px stroke, square caps and mitred joins, in `currentColor`. Filled shapes only for transport (play, pause, previous, next), plus the like heart, which fills in `accent` once a track is liked. Icon-only buttons are 44×44 with an `aria-label`.

## Motion

Small and quick: 120–180 ms, `ease`, transform and box-shadow only. Buttons move into their shadow when pressed; album covers lift 2px on hover. The only looping animation is the vinyl on Now playing (one turn every 4 s); its tonearm swings off the record in 600 ms on pause.

Settings › Appearance › Animations has three values:

- **Follow Windows** (default): everything stops when Windows "Animation effects" is off (`prefers-reduced-motion: reduce`).
- **Always on**: Onda animates even when that Windows setting is off.
- **Off**: no animation anywhere.

Implement it as `data-motion="system|on|off"` on `<html>`; motion rules apply under `[data-motion="on"]`, or under `[data-motion="system"]` outside the reduced-motion media query.

## Accessibility

Text 4.5:1 in both themes; focus ring is 3px `focus` with a 2px offset; every control is reachable by keyboard; sliders are native range inputs under the skin.

## Using it

Components are CSS classes in `design/components.css` (prefix `onda-`) on top of the token variables in `design/tokens.css`; guidelines per component are in `design/components/`. Put `class="onda-root"` on the app shell and set `data-theme="dark"` or `"light"` on `<html>`.
