// Builds icon.ico for Windows: the simplified logo at 16–32 px and the full
// logo at 48–256 px, rendered by `tauri icon` and packed as PNG entries.
// Run from the repo root: node design/logo/build-icon.mjs

import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const here = import.meta.dirname;
const tauriCli = join(here, "..", "..", "node_modules", "@tauri-apps", "cli", "tauri.js");
const sets = [
  { svg: join(here, "onda-logo-small.svg"), sizes: [16, 24, 32] },
  { svg: join(here, "onda-icon.svg"), sizes: [48, 64, 128, 256] },
];

const tmp = mkdtempSync(join(tmpdir(), "onda-icon-"));
const images = [];
try {
  for (const { svg, sizes } of sets) {
    const out = join(tmp, String(sizes[0]));
    const run = spawnSync(process.execPath, [tauriCli, "icon", svg, "-p", sizes.join(","), "-o", out], {
      stdio: "inherit",
    });
    if (run.status !== 0) throw new Error(`tauri icon failed for ${svg}`);
    for (const size of sizes) images.push({ size, png: readFileSync(join(out, `${size}x${size}.png`)) });
  }
} finally {
  rmSync(tmp, { recursive: true, force: true });
}

// ICONDIR, one ICONDIRENTRY per image, then the PNG data.
const header = Buffer.alloc(6 + 16 * images.length);
header.writeUInt16LE(0, 0);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(images.length, 4);
let offset = header.length;
images.forEach(({ size, png }, i) => {
  const e = 6 + 16 * i;
  header.writeUInt8(size >= 256 ? 0 : size, e); // 0 means 256
  header.writeUInt8(size >= 256 ? 0 : size, e + 1);
  header.writeUInt16LE(1, e + 4); // colour planes
  header.writeUInt16LE(32, e + 6); // bits per pixel
  header.writeUInt32LE(png.length, e + 8);
  header.writeUInt32LE(offset, e + 12);
  offset += png.length;
});

const ico = Buffer.concat([header, ...images.map((i) => i.png)]);
writeFileSync(join(here, "icon.ico"), ico);
console.log(`icon.ico: ${images.map((i) => i.size).join(", ")} px, ${ico.length} bytes`);
