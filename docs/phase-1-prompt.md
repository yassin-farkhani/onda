# Phase 1 kickoff prompt

Paste everything below the line into Claude Code, opened in `C:\dev\projects\onda`.

---

We are starting phase 1 of Onda: the local player. Read `CLAUDE.md`, `design/README.md`, `design/components/*.md` and look at every image in `design/screens/` before doing anything. They are the spec.

How we work:

- Go one step at a time, in the order below.
- Before each step, tell me in a few lines what you will do and which files you will touch.
- At the end of each step, make sure `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` and `npm run check` are clean. Then tell me exactly how to try it in `npm run tauri dev`, commit with a short imperative message, and **stop and wait for my OK** before the next step.
- If something in the spec is unclear or contradictory, ask instead of guessing. If a library behaves differently from what `CLAUDE.md` assumes, check its current docs and tell me.
- Remember PowerShell 5.1: no `&&`.
- Commits carry only my git identity: no Co-Authored-By or "Generated with" lines (see Authorship in `CLAUDE.md`).

## Steps

0. **Toolchain check.** Check `node -v`, `npm -v`, `rustc -V`, `cargo -V` and that the MSVC build tools are available. List what is missing and how to install it. Do not install anything system-wide without my OK. Also check the git setup from the Authorship section of `CLAUDE.md`: `git config user.name`, `git config user.email` and `git config core.hooksPath` (set the last one to `.githooks` in this repo if it is missing). Show me the name and email so I can confirm them before the first commit.

1. **Scaffold.** Run `npm create tauri-app@latest -- --help` to see the current options. Then scaffold a SvelteKit + TypeScript app (template `svelte-ts` or the current SvelteKit equivalent) with npm, product name `Onda`, identifier `io.github.yassinfarkhani.onda`, into a temporary folder, and move it into the repo root without overwriting `CLAUDE.md`, `LICENSE`, `design/` or `docs/`. Configure `adapter-static` in SPA mode (`fallback: 'index.html'` in the `sveltekit()` plugin options in `vite.config.js`, since SvelteKit 3 has no `svelte.config.js`; root `+layout.ts` with `ssr = false`) and set `frontendDist`/`devUrl` to match. Main window: title "Onda", 1280 × 800 by default (it has to fit a 1080p screen at 125 % scaling), minimum 960 × 600, resizable, native title bar. Add `single-instance` and `window-state`. Remove the template demo code. Add a `.gitignore` covering Node, Rust/Tauri build output and `.env*`.

2. **Design foundation.** Copy `design/tokens.css` and `design/components.css` into `src/lib/styles/`, add `app.css` for the base (fonts, `body`, `.onda-root`). Bundle the fonts with `@fontsource-variable/archivo`, `@fontsource-variable/space-grotesk` and `@fontsource-variable/jetbrains-mono`. Archivo is used with `font-stretch`, so import the variant that includes its width axis, not only weight. Build the app shell to match the mockups (sidebar, main area with halftone, bottom player bar) with static placeholder data, `data-theme="dark"`, `data-motion="system"`. Set up routes for Library, Album, Playlist, Queue, Search and Settings. Every page renders its layout with placeholder data so I can compare it side by side with `design/screens/`.

3. **Database.** SQLite in the app data dir with WAL. Schema with migrations via `PRAGMA user_version`: folders, artists, albums, tracks (path unique, title, artist, album artist, album, track/disc number, year, duration, format, sample rate, bit depth, bitrate, size, mtime, added_at), covers, playlists, playlist_tracks (ordered), settings, plus an FTS5 index for search. Tests for the queries.

4. **Scanner and first run.** "Add folder" through the dialog plugin, folders stored in the DB. Walk folders in a background task, read tags with `lofty` (read only), pick covers (embedded, then `cover.jpg`, `folder.jpg`, `front.jpg`), cache 300 px and 600 px thumbnails, and emit `library://scan-progress`. Collect unreadable files with the reason. Apply the "prefer FLAC over MP3" rule. Wire the first-run screen (`first-run.png`): drop zone, folder list, progress bar, skipped files. It shows when there are no folders. Tests for tag mapping and change detection with generated fixtures.

5. **Watcher.** `notify` + `notify-debouncer-full` on the saved folders. Incremental add, update and remove. Emit `library://changed`. The sidebar status shows "Watching N folders" or "Scanning…".

6. **Library views.** Albums grid with the virtual list component (cover, title, artist, year · format, NEW sticker for 7 days after import), sort by recently added / title / artist / year, A–Z rail. Artists, Tracks and Folders tabs. Album page (`album.png`) with the details panel. Real covers through the asset protocol (scope limited to the cache dir).

7. **Playback.** Audio engine on its own thread with `rodio` (FLAC and MP3 only): play, pause, seek, next, previous, volume. Emit `player://state` about 4 times a second. Wire the player bar (seek bar on a native range input under the skin, format chip from the real file). Double-click or Enter on a track plays it in its context (album, playlist, search results).

8. **Queue.** Play album or playlist, Play next, Add to queue, reorder by drag and drop, remove, clear, save as playlist. Queue screen (`queue.png`). Persist the queue and position across restarts. Unit tests for queue operations.

9. **Playlists.** Create, rename, delete, add tracks (from context menus and drag and drop), reorder, remove. Playlist screen (`playlist.png`) with the cover mosaic. Sidebar list with counts.

10. **Search.** FTS5 across tracks, albums, artists and playlists, with prefix matching and highlighted matches. Search screen (`search.png`) with filter tabs. Ctrl+K focuses the search box from anywhere.

11. **Settings (phase-1 subset).** Library section (folders, rescan, watch toggle, prefer FLAC) and the theme/motion attributes wired in code, even though only dark is offered for now. The sections for later phases show as disabled with "Coming in phase N".

12. **Wrap-up.** Update `README.md`: what Onda is, the "Built with AI assistance" badge and the "AI assistance" section exactly as `CLAUDE.md` describes, a screenshots section (placeholders), how to build and run on Windows, roadmap, license. Tag the commit `v0.1.0`.
