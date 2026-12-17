<p align="center">
  <img src="design/logo/onda-logo.svg" alt="Onda logo" width="160" height="160">
</p>

<h1 align="center">Onda</h1>

<p align="center">
  <img src="https://img.shields.io/badge/built%20with-AI%20assistance-c2ec3a?labelColor=0f1f1b" alt="Built with AI assistance">
</p>

<p align="center">A personal music player for Windows with a cel-shaded look. · <a href="#ai-assistance">AI assistance</a></p>

Onda plays a local library of legally owned music (Bandcamp, Qobuz, ripped CDs). Later it will serve the same library to an iPhone through a Subsonic-compatible server over Tailscale.

## Status

Phase 1, local player: in progress.

## Stack

Tauri 2 (Rust) with a SvelteKit + Svelte 5 + TypeScript frontend. SQLite for the library, `lofty` for tags, `rodio` for playback. Plain CSS on the design tokens in [`design/`](design/).

## Development

Requires Node.js LTS, Rust stable (MSVC) and the Microsoft C++ Build Tools.

```powershell
npm install
npm run tauri dev
```

## AI assistance

Onda is designed and directed by Yassin Farkhani Erroussi, and built with the help of AI.

- **Visual design**: the cel-shaded visual identity, the design system (colours, type, components) and the mockups of every screen were created with Claude (Anthropic) in claude.ai, through iteration and review by Yassin.
- **Code**: written with the assistance of Claude Code. Every change is reviewed, tested and committed by Yassin.
- **Decisions**: architecture, scope, features and trade-offs are Yassin's; see [`docs/decisions.md`](docs/decisions.md).

## License

[MIT](LICENSE)
