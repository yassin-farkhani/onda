# Dialog
Small modal questions, such as naming a playlist.

- A native `<dialog>` opened with `showModal()`, so focus is trapped and Escape closes it. Panel: `surface`, `stroke-2` ink outline, `shadow-3`, at most 440px wide. Backdrop: `bg` at 70%.
- Title: display font, uppercase, 20px. One question per dialog.
- Text input (`.onda-input`): 44px tall, `bg` fill, `stroke-2` ink outline, a visible `.onda-label` above it, and the global focus ring.
- Actions at the bottom right: Cancel (`.onda-btn`), then the confirming action (`.onda-btn--primary`). Enter confirms. Errors show under the input in `danger`.
