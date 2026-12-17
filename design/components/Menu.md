# Menu
Context menus: right-click on a track, album or queue entry, or the keyboard menu key (Shift+F10) on a focused one.

- Panel: `surface`, `stroke-2` ink outline, `shadow-2`, no slant. At least 200px wide; opens at the pointer and stays inside the window.
- Items: 44px tall, `text` 14px semibold, an optional 20px icon. Hover and focus: `surface-2`. Disabled items fade to 45%.
- Built as `role="menu"` with `<button role="menuitem">` items. Opening focuses the first item; arrow keys, Home and End move; Enter runs the item; Escape, Tab, a click outside or scrolling closes it and returns focus to where it was.
- Sentence case labels: "Play next", "Add to queue".
