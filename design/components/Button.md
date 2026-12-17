# Button
Buttons trigger actions; the lime play button is the single loudest control on any screen.

- **Play (`.onda-play`)**: lime, `stroke-2`, `shadow-2`, slanted by `slant`. One per screen. `.onda-play--xl` (76px, `shadow-3`) only on Now Playing.
- **Primary (`.onda-btn--primary`)**: lime, slanted, `shadow-1`. One per view, for the main action (Add folder, Save playlist). Wrap the label in a `<span>` so it is counter-skewed upright.
- **Secondary (`.onda-btn`)**: `surface` with an ink outline, no shadow.
- **Icon (`.onda-btn--icon`)**: 44×44, transparent. Always give `aria-label`. Toggles use `aria-pressed`; pressed turns `accent`.
- **Danger (`.onda-btn--danger`)**: secondary with `danger` text; confirm before destroying.
- Press: the box moves into its shadow (translate by the offset, shadow drops a step). No colour flashes.
- Disabled (`:disabled`, `.onda-btn` and `.onda-play`): faded to 45%, no shadow, no press. Only for actions that are not available yet or not now; say why nearby when it is not obvious.
