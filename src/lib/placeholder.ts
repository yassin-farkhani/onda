// Static sample data for the UI before the library exists. Names match the mockups in design/screens/.
// Removed once the scanner and database feed real data.

export interface SampleAlbum {
  id: string;
  title: string;
  artist: string;
  year: number;
  format: string;
  art: number;
  isNew?: boolean;
}

export interface SampleTrack {
  id: string;
  n: number;
  title: string;
  artist: string;
  album: string;
  format: string;
  seconds: number;
  art: number;
}

export interface SamplePlaylist {
  id: string;
  name: string;
  count: number;
}

export const albums: SampleAlbum[] = [
  { id: "concrete-bloom", title: "Concrete Bloom", artist: "Ava Mireles", year: 2023, format: "FLAC", art: 0 },
  { id: "night-bus-theory", title: "Night Bus Theory", artist: "Lowtide Unit", year: 2021, format: "FLAC", art: 1 },
  { id: "static-garden", title: "Static Garden", artist: "Kemi Arroyo", year: 2024, format: "FLAC", art: 2, isNew: true },
  { id: "overpass-hymn", title: "Overpass Hymn", artist: "The Drain Choir", year: 2022, format: "FLAC", art: 3 },
  { id: "paper-lungs", title: "Paper Lungs", artist: "Hollis Reyes", year: 2019, format: "MP3 320", art: 4 },
  { id: "rust-and-signal", title: "Rust and Signal", artist: "Marrow Coast", year: 2020, format: "FLAC", art: 5 },
  { id: "late-shift-saints", title: "Late Shift Saints", artist: "Pila Okafor", year: 2024, format: "FLAC", art: 6 },
  { id: "soft-hazard", title: "Soft Hazard", artist: "Neon Orchard", year: 2018, format: "MP3 320", art: 7 },
  { id: "rooftop-static", title: "Rooftop Static", artist: "Juno Vale", year: 2023, format: "FLAC", art: 8 },
  { id: "gutter-choir", title: "Gutter Choir", artist: "Sable and Finch", year: 2021, format: "FLAC", art: 9 },
  { id: "low-battery-love", title: "Low Battery Love", artist: "Mika Torrens", year: 2025, format: "FLAC", art: 10, isNew: true },
  { id: "bassline-weather", title: "Bassline Weather", artist: "Cardo Ruiz", year: 2022, format: "FLAC", art: 11 },
];

export const nowPlaying = {
  albumId: "overpass-hymn",
  trackId: "oh-2",
  title: "Overpass Hymn",
  artist: "The Drain Choir",
  art: 3,
  format: "FLAC · 16/44.1",
  position: 102,
  duration: 248,
  volume: 0.7,
};

const overpassTitles: [string, number][] = [
  ["Underpass Choir", 231],
  ["Overpass Hymn", 248],
  ["Signal Fires", 312],
  ["Bus Shelter Psalm", 204],
  ["Concrete Weather", 280],
  ["Night Shift Hymn", 255],
  ["Sodium Glow", 238],
  ["Ramps and Railings", 273],
  ["Last Train Home", 362],
];

export const albumTracks: SampleTrack[] = overpassTitles.map(([title, seconds], i) => ({
  id: `oh-${i + 1}`,
  n: i + 1,
  title,
  artist: "The Drain Choir",
  album: "Overpass Hymn",
  format: "FLAC",
  seconds,
  art: 3,
}));

export const albumDetails = {
  format: "FLAC · 16-bit / 44.1 kHz",
  source: "Bandcamp purchase",
  size: "262 MB",
  added: "3 Dec 2026",
  folder: "D:\\Music\\Bandcamp\\The Drain Choir - Overpass Hymn",
};

export const playlists: SamplePlaylist[] = [
  { id: "late-night-drive", name: "Late night drive", count: 38 },
  { id: "focus-no-lyrics", name: "Focus, no lyrics", count: 112 },
  { id: "gym-loud", name: "Gym, loud", count: 54 },
  { id: "ripped-cds", name: "Ripped CDs", count: 207 },
  { id: "bandcamp-fridays", name: "Bandcamp Fridays", count: 76 },
];

export const playlistTracks: SampleTrack[] = [
  { id: "p1", n: 1, title: "Headlights on Wet Asphalt", artist: "Lowtide Unit", album: "Night Bus Theory", format: "FLAC", seconds: 261, art: 1 },
  { id: "oh-2", n: 2, title: "Overpass Hymn", artist: "The Drain Choir", album: "Overpass Hymn", format: "FLAC", seconds: 248, art: 3 },
  { id: "p3", n: 3, title: "Sodium Lamps", artist: "Juno Vale", album: "Rooftop Static", format: "FLAC", seconds: 217, art: 8 },
  { id: "p4", n: 4, title: "Exit 14", artist: "Marrow Coast", album: "Rust and Signal", format: "FLAC", seconds: 302, art: 5 },
  { id: "p5", n: 5, title: "Slow Lane Gospel", artist: "Pila Okafor", album: "Late Shift Saints", format: "FLAC", seconds: 235, art: 6 },
  { id: "p6", n: 6, title: "Tunnel Radio", artist: "Neon Orchard", album: "Soft Hazard", format: "MP3 320", seconds: 284, art: 7 },
  { id: "p7", n: 7, title: "Dashboard Glow", artist: "Mika Torrens", album: "Low Battery Love", format: "FLAC", seconds: 198, art: 10 },
  { id: "p8", n: 8, title: "Long Way Round", artist: "Ava Mireles", album: "Concrete Bloom", format: "FLAC", seconds: 370, art: 0 },
  { id: "p9", n: 9, title: "Last Ferry", artist: "Cardo Ruiz", album: "Bassline Weather", format: "FLAC", seconds: 242, art: 11 },
];

export const queueNext: SampleTrack[] = playlistTracks.slice(2);

export const searchSongs: (SampleTrack & { titleParts: [string, string, string] })[] = [
  { id: "s1", n: 1, title: "Night Bus Theory", titleParts: ["", "Night", " Bus Theory"], artist: "Lowtide Unit", album: "Night Bus Theory", format: "FLAC", seconds: 292, art: 1 },
  { id: "s2", n: 2, title: "Nightline", titleParts: ["", "Night", "line"], artist: "Lowtide Unit", album: "Night Bus Theory", format: "FLAC", seconds: 209, art: 1 },
  { id: "s3", n: 3, title: "Night Shift Hymn", titleParts: ["", "Night", " Shift Hymn"], artist: "The Drain Choir", album: "Overpass Hymn", format: "FLAC", seconds: 255, art: 3 },
  { id: "s4", n: 4, title: "All Night Static", titleParts: ["All ", "Night", " Static"], artist: "Juno Vale", album: "Rooftop Static", format: "FLAC", seconds: 306, art: 8 },
];

export const searchArtists = [
  { name: "Lowtide Unit", initials: "LU", meta: "1 album · 10 tracks", tone: "teal" },
  { name: "Night Ferry Club", initials: "NF", meta: "2 tracks", tone: "yellow", match: "Night" },
] as const;

export const folders = [
  { path: "D:\\Music\\Bandcamp", albums: 96 },
  { path: "D:\\Music\\CD rips", albums: 41 },
];
