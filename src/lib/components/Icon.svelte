<script lang="ts" module>
  // 24px grid, 2.4px stroke, square caps, mitred joins. Only transport icons are filled.
  const stroked = {
    library: "M5 4v16 M9.5 4v16 M13.5 4.5l6 15.5",
    queue: "M3 6h15 M3 11h11 M3 16h8 M15 13.5l6 3.5-6 3.5z",
    settings: "M3 7h18 M3 17h18 M7.5 4.5v5h3v-5z M13.5 14.5v5h3v-5z",
    plus: "M12 5v14 M5 12h14",
    search: "M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13 M15.5 15.5l5 5",
    shuffle: "M3 7h4l10 10h3 M3 17h4l2.5-2.5 M14.5 9.5l2.5-2.5h3 M17.5 4l3 3-3 3 M17.5 14l3 3-3 3",
    repeat: "M4 12V8h14 M15 5l3 3-3 3 M20 12v4H6 M9 19l-3-3 3-3",
    "repeat-one": "M4 12V8h14 M15 5l3 3-3 3 M20 12v4H6 M9 19l-3-3 3-3 M10.5 11l1.5-1.5v5",
    heart: "M12 19.5l-7.2-7.2a4.3 4.3 0 0 1 6.1-6.1l1.1 1.1 1.1-1.1a4.3 4.3 0 0 1 6.1 6.1z",
    volume: "M4 9h4l5-4v14l-5-4H4z M16.5 9.5a3.5 3.5 0 0 1 0 5 M19 7a7 7 0 0 1 0 10",
    "volume-off": "M4 9h4l5-4v14l-5-4H4z M16 9.5l5 5 M21 9.5l-5 5",
    grid: "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z",
    list: "M9 6h12 M9 12h12 M9 18h12 M3.5 6h1 M3.5 12h1 M3.5 18h1",
    "chevron-down": "M6 9l6 6 6-6",
    folder: "M3 5.5h6l2 2.5h10v11H3z",
    "folder-plus": "M3 5.5h6l2 2.5h10v11H3z M12 11v5 M9.5 13.5h5",
    trash: "M4 7h16 M9 7V4h6v3 M6 7l1 13h10l1-13 M10 11v5 M14 11v5",
    close: "M6 6l12 12 M18 6L6 18",
    minimize: "M5 12h14",
    maximize: "M5 5h14v14H5z",
    restore: "M4 9h11v11H4z M9 9V4h11v11h-5",
    drag: "M9 6h.01 M15 6h.01 M9 12h.01 M15 12h.01 M9 18h.01 M15 18h.01",
    more: "M5 12h.01 M12 12h.01 M19 12h.01",
    download: "M12 4v11 M7 10l5 5 5-5 M5 20h14",
    disc: "M12 5a7 7 0 1 0 0 14a7 7 0 1 0 0-14 M12 10.5a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3",
    edit: "M4 20l1-5L15.5 4.5l4 4L9 19z M13 7l4 4",
  } as const;

  const filled = {
    play: "M7 4.5v15l12.5-7.5z",
    pause: "M6 5h4.2v14H6z M13.8 5H18v14h-4.2z",
    previous: "M4.5 5h2.6v14H4.5z M20 5v14L8.5 12z",
    next: "M16.9 5h2.6v14h-2.6z M4 5v14l11.5-7z",
  } as const;

  export type IconName = keyof typeof stroked | keyof typeof filled;
</script>

<script lang="ts">
  let { name, size = 24 }: { name: IconName; size?: number } = $props();

  const isFilled = $derived(name in filled);
  const d = $derived(
    isFilled ? filled[name as keyof typeof filled] : stroked[name as keyof typeof stroked],
  );
</script>

<svg
  viewBox="0 0 24 24"
  width={size}
  height={size}
  aria-hidden="true"
  focusable="false"
  fill={isFilled ? "currentColor" : "none"}
  stroke={isFilled ? "none" : "currentColor"}
  stroke-width="2.4"
  stroke-linecap="square"
  stroke-linejoin="miter"
>
  <path {d} />
</svg>
