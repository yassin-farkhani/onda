# AlbumCard
One album in the library grid: cover, title, artist, year and format.

- Cover: square, ink outline `stroke-2`, `shadow-2`, the cel-filtered image (art-1…art-6) with the halftone overlay. Hover lifts it 2px into `shadow-3` (off with Reduce Motion).
- Grid: `repeat(auto-fill, minmax(150px, 1fr))`, gap `space-5`/`space-6`. Virtualize past ~200 albums.
- `.onda-tag` "Now playing" sits bottom-left on the cover; `.onda-sticker` "New" overlaps the top-right corner for 7 days after import.
- Titles truncate to one line; never wrap the artist.
