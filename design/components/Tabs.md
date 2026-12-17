# Tabs
Slanted tabs switch between views of the same data; the segmented control switches layout (grid/list).

- Selected tab: `accent` fill, `on-accent` text, `shadow-1`. Others: `surface` with the ink outline.
- Tabs lean by `slant`; the label inside a `<span>` is counter-skewed.
- Use `role="tablist"` / `role="tab"` / `aria-selected`. Segmented buttons use `aria-pressed`.
- Max 5 tabs. Labels: one word, Title case.
