# TrackRow
A row in track lists: playlists, album pages, queue, Tracks tab and search results.

- Columns: number, title + artist, album, format, time. Number, format and time are mono `text-muted`.
- Playing row: `surface` with ink outline and `shadow-1`; title and number in `accent`.
- 56px rows; virtualize long lists. Double-click or Enter plays; right-click opens the context menu.
- Below 720px wide, drop the album and format columns.
