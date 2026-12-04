export type IconName =
  | "library"
  | "playlists"
  | "download"
  | "settings"
  | "play"
  | "pause"
  | "previous"
  | "next"
  | "shuffle"
  | "repeat"
  | "heart"
  | "volume"
  | "volumeMute"
  | "equalizer"
  | "lyrics"
  | "search"
  | "trash"
  | "minimize"
  | "maximize"
  | "restore"
  | "close"
  | "coffee"
  | "plus"
  | "refresh"
  | "folder"
  | "link"
  | "check"
  | "wave"
  | "home"
  | "edit"
  | "more";

export const ICONS: Record<IconName, string[]> = {
  library: [
    "M9 18V5l12-2v13",
    "M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z",
    "M18 19a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z"
  ],
  playlists: ["M21 15V6", "M18.5 18a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z", "M12 12H3", "M16 6H3", "M12 18H3"],
  download: ["M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", "m7 10 5 5 5-5", "M12 15V3"],
  settings: ["M21 4h-7", "M10 4H3", "M21 12h-9", "M8 12H3", "M21 20h-5", "M12 20H3", "M14 2v4", "M8 10v4", "M16 18v4"],
  play: ["M7 4.5v15a1 1 0 0 0 1.52.85l12-7.5a1 1 0 0 0 0-1.7l-12-7.5A1 1 0 0 0 7 4.5Z"],
  pause: ["M7 4.5h3.5v15H7z", "M13.5 4.5H17v15h-3.5z"],
  previous: ["M19 19.3V4.7a1 1 0 0 0-1.55-.83l-10.9 7.3a1 1 0 0 0 0 1.66l10.9 7.3A1 1 0 0 0 19 19.3Z", "M4 5v14"],
  next: ["M5 4.7v14.6a1 1 0 0 0 1.55.83l10.9-7.3a1 1 0 0 0 0-1.66L6.55 3.87A1 1 0 0 0 5 4.7Z", "M20 5v14"],
  shuffle: [
    "M2 18h1.4c1.3 0 2.5-.6 3.3-1.7l6.1-8.6c.8-1.1 2-1.7 3.3-1.7H22",
    "m18 2 4 4-4 4",
    "M2 6h1.9c1.5 0 2.9.9 3.6 2.2",
    "M22 18h-5.9c-1.3 0-2.6-.7-3.3-1.8l-.5-.8",
    "m18 14 4 4-4 4"
  ],
  repeat: ["m17 2 4 4-4 4", "M3 11v-1a4 4 0 0 1 4-4h14", "m7 22-4-4 4-4", "M21 13v1a4 4 0 0 1-4 4H3"],
  heart: [
    "M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"
  ],
  volume: ["M11 5 6 9H2v6h4l5 4z", "M15.5 8.5a5 5 0 0 1 0 7", "M18.5 5.5a9 9 0 0 1 0 13"],
  volumeMute: ["M11 5 6 9H2v6h4l5 4z", "m17 9 4 6", "m21 9-4 6"],
  equalizer: ["M4 21v-7", "M4 10V3", "M12 21v-9", "M12 8V3", "M20 21v-5", "M20 12V3", "M1 14h6", "M9 8h6", "M17 16h6"],
  lyrics: ["M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z", "M19 10v2a7 7 0 0 1-14 0v-2", "M12 19v3"],
  search: ["M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16Z", "m21 21-4.3-4.3"],
  trash: ["M3 6h18", "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2", "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6", "M10 11v6", "M14 11v6"],
  minimize: ["M5 12h14"],
  maximize: ["M5 5h14v14H5z"],
  restore: ["M8 8h11v11H8z", "M16 8V5H5v11h3"],
  close: ["M18 6 6 18", "m6 6 12 12"],
  coffee: [
    "M5 9h11v6a5 5 0 0 1-5 5H10a5 5 0 0 1-5-5V9Z",
    "M16 10h1.5a2.5 2.5 0 0 1 0 5H16",
    "M8 2v3",
    "M12 2v3"
  ],
  plus: ["M12 5v14", "M5 12h14"],
  refresh: ["M21 12a9 9 0 1 1-2.64-6.36", "M21 3v6h-6"],
  folder: ["M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.5L10 3.5H4a2 2 0 0 0-2 2V18a2 2 0 0 0 2 2Z"],
  link: ["M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7", "M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"],
  check: ["m20 6-11 11-5-5"],
  wave: ["M2 12h3", "M7 7v10", "M12 3v18", "M17 7v10", "M22 12h-3"],
  home: ["M3 10.5 12 3l9 7.5", "M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5", "M9.5 21v-6h5v6"],
  edit: ["M12 20h9", "M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"],
  more: [
    "M12 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z",
    "M19 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z",
    "M5 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
  ]
};

export const FILLED: ReadonlySet<IconName> = new Set<IconName>(["play", "pause", "previous", "next"]);
