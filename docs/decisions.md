# Decisions

Short records of the choices behind Onda and why they were made.

## Tauri 2 instead of Electron

A Rust core with the system WebView2 keeps the installer and memory use small, and Rust is a good fit for file scanning, audio and a local server. The UI stays in web tech, so the same frontend can later be served to a phone.

## SvelteKit + Svelte 5 for the UI

It compiles to small JavaScript with no runtime framework layer, which keeps the app light. Components and reactive state keep the library, queue and player views manageable. It runs as a static SPA because Tauri has no server.

## SvelteKit 3 from the start

The Tauri template still scaffolds SvelteKit 2, which had open security advisories whose fix is the major upgrade to 3. The advisories hit server features Onda does not use, but the project was still empty, so upgrading cost almost nothing, while doing it later would mean migrating every screen. SvelteKit 3 keeps Svelte 5, moves the config from `svelte.config.js` into the `sveltekit()` plugin in `vite.config.js`, and replaces `$lib` with the `#lib/*` import alias in `package.json`.

## SQLite for the library

One local file, no service to run, fast enough for very large libraries, with FTS5 for search. Opened in WAL mode so scanning and browsing do not block each other.

## Local files are read-only

Onda never writes to the music. This keeps the library safe from bugs in the app.

## One music folder, read one level deep

The library is one folder chosen by the owner. Files right in it are listed as unassigned, each folder directly inside it is one album, and anything deeper is not read. The folder layout is the owner's own way of grouping releases, so Onda follows it instead of regrouping files by their tags, which differ between stores and rips. An album's title is the album tag when all its tracks share one, otherwise the folder name; its artist is the shared album artist (or track artist), otherwise "Various artists".

The cost: a release split into `CD1` and `CD2` subfolders is not read until it is flattened, with the disc number in the tags. When the same release exists as a FLAC folder and an MP3 folder, "Prefer FLAC over MP3" still hides the MP3 copy, matching albums by title and artist.

## Edits stay in Onda's database

Track details (title, artist, track and disc number, year) and album details (title, artist, year, cover) can be edited in the app. Edits are stored in the database next to what the tags say, keyed by path, and applied on top of the tags; setting a field back to the tag's value removes the edit. The files are never written, so another player still shows the original tags, but no bug in Onda can damage the music. Keying by path means an edit survives rescans and the album or track leaving and coming back, and is lost only when the file or folder is renamed. A picked cover is copied into the cover cache as thumbnails; the picture itself is only read.

## iPhone through Subsonic + Amperfy, not a native app

A native iOS app needs a Mac and Xcode. Free signing expires every 7 days, and keeping it longer means the paid developer program. A home-screen web app cannot reliably keep playing with the screen locked on iOS. Onda instead exposes a Subsonic/OpenSubsonic-compatible API and uses Amperfy (free, open source) on the phone: it streams and downloads for offline use, with lock-screen and background playback. A web version of Onda for the phone (phase 6) covers browsing and remote control in Onda's own style.

## Tailscale for remote access

No router ports are opened. The server is only reachable from the owner's own devices on the tailnet, and Tailscale can issue HTTPS certificates for its `ts.net` names.

## Storage formats

The library keeps FLAC (MP3 320 when FLAC is not available). The server transcodes to Opus for the phone to save space and data.

## Legal sources only

Music comes from purchases (Bandcamp, Qobuz) and ripped CDs. Streaming services are integrated only through their official APIs and players. Their audio is never downloaded or cached.

## A custom title bar

The native Windows title bar is a grey strip that ignores the theme and takes height from a layout already tight at 1280 × 800. Onda turns it off (`decorations: false`) and draws minimize, maximize and close flush in the top-right corner, where the hand expects them, with the empty space of the search row around them and around the sidebar logo as the drag area. Windows still draws the shadow, rounded corners and resize borders, and Alt+F4 still closes the window. window-state is told not to save or restore decorations, so an older saved state cannot bring the native frame back.

The cost is Snap Layouts: on Windows 11 the layout menu appears when hovering the native maximize button, and Onda's own button does not show it.
