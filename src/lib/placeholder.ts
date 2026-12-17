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
