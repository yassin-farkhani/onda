import type { Format, Track } from "#lib/api/library.ts";

/** Formats a duration in seconds as m:ss ("4:08"). */
export function formatTime(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds));
  const m = Math.floor(total / 60);
  const s = total % 60;
  return `${m}:${s.toString().padStart(2, "0")}`;
}

/** "1 album", "12 albums". */
export const plural = (n: number, word: string) => `${n.toLocaleString("en-GB")} ${word}${n === 1 ? "" : "s"}`;

/** Sizes the way Windows Explorer shows them: 1024-based, one decimal from GB up ("262 MB", "4.1 GB"). */
export function formatBytes(bytes: number): string {
  const units = ["bytes", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = unit >= 3 && value < 100 ? 1 : 0;
  return `${value.toFixed(digits)} ${units[unit]}`;
}

/** Unix seconds as "3 Dec 2026". */
export const formatDate = (unixSeconds: number) =>
  new Date(unixSeconds * 1000).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });

export const formatName = (format: Format) => format.toUpperCase();

/** Short quality for chips and columns: "FLAC", "MP3 320". */
export function formatShort(t: Pick<Track, "format" | "bitrate">): string {
  return t.format === "mp3" && t.bitrate ? `MP3 ${t.bitrate}` : formatName(t.format);
}

/** Full quality: "FLAC · 16-bit / 44.1 kHz", "MP3 · 320 kbps". */
export function formatQuality(t: Pick<Track, "format" | "bitDepth" | "sampleRate" | "bitrate">): string {
  if (t.format === "mp3") return t.bitrate ? `MP3 · ${t.bitrate} kbps` : "MP3";
  const parts = [t.bitDepth ? `${t.bitDepth}-bit` : null, t.sampleRate ? `${t.sampleRate / 1000} kHz` : null].filter(Boolean);
  return parts.length ? `FLAC · ${parts.join(" / ")}` : "FLAC";
}

/** Albums count as new for a week after they are added. */
export const isNew = (addedAt: number, now = Date.now()) => now / 1000 - addedAt < 7 * 24 * 60 * 60;

/** The folder holding all of `paths` ("D:\Music\Artist - Album"). */
export function commonFolder(paths: string[]): string | null {
  if (paths.length === 0) return null;
  const split = (p: string) => p.split(/[\\/]/).slice(0, -1);
  let common = split(paths[0]);
  for (const p of paths.slice(1)) {
    const parts = split(p);
    let i = 0;
    while (i < common.length && i < parts.length && common[i].toLowerCase() === parts[i].toLowerCase()) i += 1;
    common = common.slice(0, i);
  }
  return common.length ? common.join("\\") : null;
}

/** First letter for the A–Z rail: A–Z, or "#" for anything else. Accents are ignored. */
export function railLetter(text: string): string {
  const c = text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").charAt(0).toUpperCase();
  return c >= "A" && c <= "Z" ? c : "#";
}

/** Short quality for the player bar chip: "FLAC · 16/44.1", "MP3 · 320". */
export function formatChip(t: Pick<Track, "format" | "bitDepth" | "sampleRate" | "bitrate">): string {
  if (t.format === "mp3") return t.bitrate ? `MP3 · ${t.bitrate}` : "MP3";
  return t.bitDepth && t.sampleRate ? `FLAC · ${t.bitDepth}/${t.sampleRate / 1000}` : "FLAC";
}

/** A total length: "41 min", "2 h 41 min". */
export function formatDuration(ms: number): string {
  const minutes = Math.round(ms / 60000);
  if (minutes < 60) return `${minutes} min`;
  return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}

/** When something was last changed: "today", "yesterday", or a date. */
export function formatEdited(unixSeconds: number, now = new Date()): string {
  const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const days = Math.round((day(now) - day(new Date(unixSeconds * 1000))) / 86_400_000);
  if (days === 0) return "today";
  if (days === 1) return "yesterday";
  return formatDate(unixSeconds);
}

/** What a track shows as its album: files right in the library folder have none. */
export function albumLabel(t: Pick<Track, "album">): string {
  return t.album ?? "Unassigned";
}

/** Seed for a track's placeholder art: its album's, or its own when unassigned. */
export function artSeed(t: Pick<Track, "albumId" | "id">): number {
  return t.albumId ?? t.id;
}
