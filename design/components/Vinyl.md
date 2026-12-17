# Vinyl
The Now playing hero: the album cover as a sleeve, a spinning vinyl in front of it and a tonearm on top.

- **Sleeve** (`.onda-sleeve`): the cel-filtered cover, 320px, ink outline and a hard shadow.
- **Vinyl** (`.onda-vinyl`): 360px, grooves from `vinyl` / `vinyl-groove`, one turn every 4 s. Add `.is-paused` to stop it where it is.
- **Label** (`.onda-vinyl__label`): set `--label` to one of `label-1`…`label-7`, picked at random on every track change and never the same twice in a row. Title (max 2 lines, 74px wide so it stays inside the circle) above the spindle hole, artist below.
- **Tonearm** (`.onda-arm`): an inline SVG (pivot, counterweight, tube, lime headshell). While playing, `--arm-angle` moves the needle from the outer grooves (0 %) to just outside the label (100 %) as the track progresses. `.is-lifted` swings it off the record on pause (600 ms).
- Motion follows the Animations setting: `html[data-motion="system|on|off"]`.
- The whole block is decorative (`aria-hidden="true"`); title, artist and controls live beside it as real text and buttons.
