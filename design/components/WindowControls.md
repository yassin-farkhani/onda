# Window controls
Minimize, maximize/restore and close, drawn by Onda because the native title bar is off.

- Place: flush with the window's top-right corner, with no gap, like native controls, so moving the pointer into the corner lands on Close. They sit above the top row, whose right padding keeps the screen's own actions clear of them. Same place on first run.
- Buttons: real `<button>`s, 46 × 44 px (`--window-control-width`), transparent, square corners, `text` icons. `aria-label` is "Minimize", "Maximize" or "Restore", and "Close".
- Icons: inline SVG on the 24 px grid, 2.4 px stroke, square caps (`minimize`, `maximize`, `restore`, `close` in `Icon.svelte`). Maximize turns into restore while the window is maximized, updated on every resize.
- Hover: `surface-2`. Close hovers `danger` with an `on-accent` icon (6.8:1 dark, 5.4:1 light). No slant, outline or shadow: these are window chrome, not app actions.
- Focus: the global `focus` ring.
- Drag: only empty space drags the window. Mark the top row, the actions box and the sidebar's logo row with `data-tauri-drag-region` (bare, so it covers the element itself, not its children). Buttons, links and the search box never drag. Double-clicking a drag area maximizes or restores.
