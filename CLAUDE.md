# Onda

Onda is a personal music player for Windows. It plays a local library of legally owned music (Bandcamp, Qobuz, ripped CDs), has a cel-shaded look, and will later serve the same library to an iPhone through a Subsonic-compatible server over Tailscale. It is a personal project in a public repo, so code, commits and docs should read well to someone browsing the portfolio.

Owner: Yassin Farkhani (github.com/yassin-farkhani). Final-year Computer Engineering student, security-minded.

## Environment

- Windows, **PowerShell 5.1**. Do not chain commands with `&&` or `||` (not supported in 5.1). Use separate commands, or `;` plus `if ($?) { ... }`. Environment variables are `$env:NAME`.
- Installed: VS Code, Git, Python. Needed for this project (check, and install only with an OK): Node.js LTS + npm, Rust stable with the MSVC toolchain (rustup), Microsoft C++ Build Tools ("Desktop development with C++"), WebView2 (built into Windows 10/11).
- Repo: `C:\dev\projects\onda`.
- Before running a long or system-wide install, say what and why, and wait for an OK.

## Stack

Versions were current in December 2026. Install the latest release within the same major version and check the docs if an API differs from what you expect.

| Area | Choice |
| --- | --- |
| Shell | Tauri 2 |
| Frontend | SvelteKit + Svelte 5 + TypeScript, `@sveltejs/adapter-static` in SPA mode (`ssr = false`, `fallback: 'index.html'`), Vite |
| Styling | Plain CSS on the design tokens in `design/`. No CSS or component framework. |
| Fonts | Archivo, Space Grotesk and JetBrains Mono, bundled locally via `@fontsource-variable/*` (OFL). Never load fonts from the web. |
| Database | SQLite via `rusqlite` with the `bundled` feature, WAL mode, FTS5 for search |
| Tags and covers | `lofty` (read only) |
| Folder watching | `notify` + `notify-debouncer-full` |
| Audio | `rodio` with only the `playback`, `symphonia-flac` and `symphonia-mp3` features (no default features) |
| Images | `image` (cover thumbnails now, cel filter in phase 2) |
| Tauri plugins | `dialog` (folder picker), `single-instance`, `window-state`. Later: `global-shortcut` (phase 3) |
| Later | `souvlaki` for Windows media controls (phase 3); HTTP server for Subsonic (phase 4, to be decided) |

Ask before adding any dependency that is not listed here. Prefer the standard library and small, well-maintained crates.

## Architecture

- **Rust owns state and I/O**: library database, scanning, watching, playback and queue. The frontend renders state and sends commands.
- **IPC**: thin `#[tauri::command]` functions that call into modules and return typed, serde-serialisable DTOs. Errors are one `thiserror` enum serialised to a message. Mirror every DTO as a TypeScript type in `src/lib/api/`, and only call `invoke()` from there.
- **Events** from Rust to the UI: `player://state` (track, playing, position about 4 times a second), `library://scan-progress`, `library://changed`, `queue://changed`.
- **Audio engine** runs on its own thread and receives commands over a channel. The UI never blocks on audio.
- **The music files are read-only.** Never write, rename, move or retag a user's file.
- **Identity**: a track is its absolute path. Store size and mtime to detect changes. When the same release exists as FLAC and MP3, prefer FLAC (setting, on by default).
- **One music folder, read one level deep**: files right in it are unassigned tracks, and each direct subfolder is one album. Deeper folders are not read. An album's title is its tracks' album tag when they all share one, otherwise the folder name.
- **Edits stay in Onda**: track and album details (and an album's cover) can be edited in the app. Edits are stored in the database by path, applied on top of the tags, and never written to the files.
- **Covers**: use the embedded picture first, then `cover.jpg`, `folder.jpg` or `front.jpg` in the album folder. Cache resized thumbnails (300 px and 600 px) in the app cache dir and load them through Tauri's asset protocol, with its scope limited to that dir.
- **Data locations**: database, cache and settings under Tauri's app data, cache and config dirs. Never next to the music.
- **Long lists** use a small virtual-list component written for the project, so libraries of any size scroll smoothly.

Target layout:

```
onda/
├─ CLAUDE.md  README.md  LICENSE
├─ design/                 source of truth for the look (tokens, components, screens)
├─ docs/                   decisions, phase prompts
├─ src/                    SvelteKit app
│  ├─ lib/styles/          tokens.css, components.css (copied from design/), app.css
│  ├─ lib/components/      Svelte components (Sidebar, PlayerBar, AlbumGrid, TrackList, VirtualList…)
│  ├─ lib/api/             typed invoke wrappers + event listeners
│  ├─ lib/stores/          Svelte 5 state modules (player, library, queue)
│  └─ routes/              screens
└─ src-tauri/src/
   ├─ lib.rs  main.rs  error.rs
   ├─ commands/            Tauri commands, thin
   ├─ db/                  schema, migrations (PRAGMA user_version), queries
   ├─ library/             scanner, tags, covers, watcher
   └─ player/              engine thread, queue
```

## Design system

Everything visual comes from `design/`. Read `design/README.md` before touching UI.

- `design/tokens.json` is the source of truth. `design/tokens.css` is generated from it, and `design/components.css` holds the component classes (prefix `onda-`). Copy both into `src/lib/styles/`; if the design changes, update `design/` first and copy again.
- Use CSS variables only. No hard-coded colours, sizes or shadows in components.
- `<html data-theme="dark">` is the default; light comes in phase 2. Animations follow `<html data-motion="system|on|off">` (default `system`), as described in `design/README.md`.
- Match the mockups in `design/screens/*.png` and read `design/components/*.md` for each component's rules.
- Icons: inline SVG, 24 px grid, 2.4 px stroke, square caps, `currentColor`. Filled shapes only for transport controls.
- Accessibility: 4.5:1 text contrast, 44 px minimum targets, visible focus ring (`--focus`), native `<button>`, `<input>` and `<input type="range">` under the cel skin, `aria-label` on icon-only buttons.
- UI copy is English, sentence case. UPPERCASE only for display titles and section labels.
- Tonearm angle on Now playing (360 px deck), for track progress `p` from 0 to 1: `r = 180 × (0.9 − 0.4p)`, `angle = 35.27° − acos((294.2² + 262.8² − r²) / (2 × 294.2 × 262.8))`. Paused: `−26°`.

## Conventions

- Code, comments, docs, commit messages and UI text in English.
- Comments only where the reason is not obvious from the code.
- Commits are small and imperative: `Add library scanner`, `Fix FLAC tags being skipped`. One logical change per commit. Author rules: see Authorship.
- Rust: `cargo fmt`; `cargo clippy -- -D warnings` must be clean. No `unwrap()` or `expect()` on fallible paths outside tests.
- TypeScript: strict mode; `npm run check` (svelte-check) must be clean.
- Tests: unit-test pure logic (tag mapping, scanner diffing, queue operations, DB queries) with Rust tests. Audio fixtures are generated in the test (short silent FLAC/MP3), never copyrighted files.
- A step is done when it builds, checks and tests are clean, it has been tried in `npm run tauri dev`, and it is committed.

## Authorship

Yassin is the only author and contributor of this repo. Every commit must show him, and only him, on GitHub.

- Commit with the git identity already configured (`git config user.name` / `user.email`). Never pass `--author`, never change the git config, never use `-c user.*`.
- No AI attribution in commits, tags or PRs: no `Co-Authored-By: Claude …` trailer, no "Generated with Claude Code" line. `.claude/settings.json` turns attribution off (`"attribution": {"commit": "", "pr": ""}`), and the `commit-msg` hook in `.githooks/` strips those lines as a safety net. Keep both, and never commit with `--no-verify`.
- Before the first commit, check that `git config core.hooksPath` is `.githooks`, and that `user.name` and `user.email` are set. If they are not, stop and ask.

AI assistance is mentioned in the README instead (next section).

## README

Mention AI assistance in exactly two places, and nowhere else in the README:

1. The badge under the title: `![Built with AI assistance](https://img.shields.io/badge/built%20with-AI%20assistance-c2ec3a?labelColor=0f1f1b)`.
2. A short "AI assistance" section near the end, kept to this text:

> The visual design and logo were made with AI tools, mainly Claude, and the code is written with Claude Code. Design direction, decisions and the review of every change are by Yassin Farkhani.

## Hard rules

- Music only from legal sources the owner bought or ripped. Never add code that downloads audio from YouTube, Spotify, SoundCloud or any other service, and never cache third-party audio.
- No paid services, no special hardware.
- Remote access only through Tailscale. The server binds to localhost or the Tailscale interface, never `0.0.0.0`. No UPnP, no port forwarding.
- No telemetry and no network calls the user did not ask for.
- Secrets (API client IDs, tokens) never go in the repo. Store them with the OS keyring or in the app config dir, and keep `.env*` ignored.
- Before stating a current fact about a tool, API or service (version, limit, price, policy), check it in the official docs. Knowledge from training may be stale.

## Roadmap

1. **Local player (current):** scaffold, design foundation, database, scanner, watcher, library views, album page, playback, queue, playlists, search, first-run and settings basics.
2. **Visual system:** light theme and switcher, intensity setting (Clean / Mid / Loud), cel cover filter, Now playing with sleeve, vinyl and tonearm, Animations setting.
3. **Extras:** equalizer, crossfade, gapless, global shortcuts, Windows media controls (SMTC), tray icon and run in background.
4. **iPhone access:** Subsonic/OpenSubsonic-compatible server (scope it to what Amperfy uses), Opus transcoding for mobile, Tailscale setup, tested with Amperfy (downloads for offline listening).
5. **Integrations (online only):** Spotify (import playlists as data, control the official Spotify app; developer-mode limits apply, verify them first), SoundCloud and YouTube through their official embedded players.
6. **Onda web for mobile:** the same frontend served over Tailscale in Onda's style, for browsing and controlling the PC. Background playback stays with Amperfy because iOS limits it for web apps.
