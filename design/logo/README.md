# Logo

| File | Use |
| --- | --- |
| `onda-logo.svg` | Master logo. README header, sidebar mark, anything 48 px and up inside the app. |
| `onda-logo-small.svg` | Simplified version for 16–32 px icons (no groove arcs, thicker strokes, one bump per side). Cropped like `onda-icon.svg`. |
| `onda-icon.svg` | The master logo cropped tighter (`viewBox="40 40 944 944"`), so the round mark is as large as other apps' icons on the taskbar. Source for `npm run tauri icon`. |
| `onda-logo-1024.png` | The master logo as a 1024 px PNG, uncropped. |
| `icon.ico` | Windows icon: the small version at 16, 24 and 32 px, `onda-icon.svg` at 48–256 px. Replaces the `icon.ico` that `tauri icon` generates. |
| `build-icon.mjs` | Builds `icon.ico`. |

Colours are the design tokens: lime `#C2EC3A`, teal shadow `#1C8A72`, ink `#06110F`, cream `#E8EFCF`, orange `#EF8A4E`. Transparent background.

## Regenerating the app icons

From the repo root:

```powershell
npm run tauri icon design/logo/onda-icon.svg
node design/logo/build-icon.mjs
Copy-Item design/logo/icon.ico src-tauri/icons/icon.ico
```

Then delete the `android/`, `ios/` and `64x64.png` outputs of `tauri icon`: Onda only ships for Windows.
