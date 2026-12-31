// Inline, locally defined SVG icons. Every icon uses a 24x24 viewBox and
// inherits its stroke color from the surrounding text. Shapes are stored as
// data and rendered with regular Svelte elements (no HTML injection).

export type IconTag = "path" | "circle" | "rect" | "polygon" | "polyline" | "line";

export interface IconShape {
  tag: IconTag;
  attrs: Record<string, string>;
}

function shapes(items: IconShape[]): IconShape[] {
  return items;
}

export const ICONS = {
  mail: shapes([
    { tag: "rect", attrs: { "x": "3", "y": "5", "width": "18", "height": "14", "rx": "2" } },
    { tag: "path", attrs: { "d": "m3.5 7 8.5 6 8.5-6" } },
  ]),
  "mail-open": shapes([
    { tag: "path", attrs: { "d": "M21.2 8.4c.5.38.8.97.8 1.6v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V10a2 2 0 0 1 .8-1.6l8-6a2 2 0 0 1 2.4 0l8 6Z" } },
    { tag: "path", attrs: { "d": "m22 10-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 10" } },
  ]),
  inbox: shapes([
    { tag: "polyline", attrs: { "points": "22 12 16 12 14 15 10 15 8 12 2 12" } },
    { tag: "path", attrs: { "d": "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" } },
  ]),
  star: shapes([
    { tag: "polygon", attrs: { "points": "12 2.5 15.09 8.76 22 9.77 17 14.64 18.18 21.52 12 18.27 5.82 21.52 7 14.64 2 9.77 8.91 8.76 12 2.5" } },
  ]),
  "star-filled": shapes([
    { tag: "polygon", attrs: { "fill": "currentColor", "points": "12 2.5 15.09 8.76 22 9.77 17 14.64 18.18 21.52 12 18.27 5.82 21.52 7 14.64 2 9.77 8.91 8.76 12 2.5" } },
  ]),
  send: shapes([
    { tag: "path", attrs: { "d": "m22 2-7 20-4-9-9-4Z" } },
    { tag: "path", attrs: { "d": "M22 2 11 13" } },
  ]),
  "file-text": shapes([
    { tag: "path", attrs: { "d": "M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" } },
    { tag: "polyline", attrs: { "points": "14 2 14 8 20 8" } },
    { tag: "line", attrs: { "x1": "16", "x2": "8", "y1": "13", "y2": "13" } },
    { tag: "line", attrs: { "x1": "16", "x2": "8", "y1": "17", "y2": "17" } },
    { tag: "line", attrs: { "x1": "10", "x2": "8", "y1": "9", "y2": "9" } },
  ]),
  "alert-octagon": shapes([
    { tag: "polygon", attrs: { "points": "7.86 2 16.14 2 22 7.86 22 16.14 16.14 22 7.86 22 2 16.14 2 7.86 7.86 2" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12", "y1": "8", "y2": "12" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12.01", "y1": "16", "y2": "16" } },
  ]),
  trash: shapes([
    { tag: "path", attrs: { "d": "M3 6h18" } },
    { tag: "path", attrs: { "d": "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" } },
    { tag: "path", attrs: { "d": "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" } },
    { tag: "line", attrs: { "x1": "10", "x2": "10", "y1": "11", "y2": "17" } },
    { tag: "line", attrs: { "x1": "14", "x2": "14", "y1": "11", "y2": "17" } },
  ]),
  archive: shapes([
    { tag: "rect", attrs: { "width": "20", "height": "5", "x": "2", "y": "3", "rx": "1" } },
    { tag: "path", attrs: { "d": "M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8" } },
    { tag: "path", attrs: { "d": "M10 12h4" } },
  ]),
  refresh: shapes([
    { tag: "path", attrs: { "d": "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" } },
    { tag: "path", attrs: { "d": "M21 3v5h-5" } },
    { tag: "path", attrs: { "d": "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" } },
    { tag: "path", attrs: { "d": "M8 16H3v5" } },
  ]),
  search: shapes([
    { tag: "circle", attrs: { "cx": "11", "cy": "11", "r": "7" } },
    { tag: "line", attrs: { "x1": "21", "x2": "16.65", "y1": "21", "y2": "16.65" } },
  ]),
  x: shapes([
    { tag: "path", attrs: { "d": "M18 6 6 18" } },
    { tag: "path", attrs: { "d": "m6 6 12 12" } },
  ]),
  "log-out": shapes([
    { tag: "path", attrs: { "d": "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" } },
    { tag: "polyline", attrs: { "points": "16 17 21 12 16 7" } },
    { tag: "line", attrs: { "x1": "21", "x2": "9", "y1": "12", "y2": "12" } },
  ]),
  pencil: shapes([
    { tag: "path", attrs: { "d": "M12 20h9" } },
    { tag: "path", attrs: { "d": "M16.38 3.62a1 1 0 0 1 3 3L7.37 18.64a2 2 0 0 1-.86.5l-3.2.93a.5.5 0 0 1-.62-.62l.93-3.2a2 2 0 0 1 .5-.86Z" } },
  ]),
  reply: shapes([
    { tag: "polyline", attrs: { "points": "9 17 4 12 9 7" } },
    { tag: "path", attrs: { "d": "M20 18v-2a4 4 0 0 0-4-4H4" } },
  ]),
  paperclip: shapes([
    { tag: "path", attrs: { "d": "m21.44 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48" } },
  ]),
  download: shapes([
    { tag: "path", attrs: { "d": "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" } },
    { tag: "polyline", attrs: { "points": "7 10 12 15 17 10" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12", "y1": "15", "y2": "3" } },
  ]),
  "chevron-down": shapes([
    { tag: "path", attrs: { "d": "m6 9 6 6 6-6" } },
  ]),
  tag: shapes([
    { tag: "path", attrs: { "d": "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z" } },
    { tag: "circle", attrs: { "cx": "7.5", "cy": "7.5", "r": ".9", "fill": "currentColor", "stroke": "none" } },
  ]),
  file: shapes([
    { tag: "path", attrs: { "d": "M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" } },
    { tag: "polyline", attrs: { "points": "14 2 14 8 20 8" } },
  ]),
  "cloud-off": shapes([
    { tag: "path", attrs: { "d": "m2 2 20 20" } },
    { tag: "path", attrs: { "d": "M5.782 5.782A7 7 0 0 0 9 19h8.5a4.5 4.5 0 0 0 1.307-.193" } },
    { tag: "path", attrs: { "d": "M21.532 16.5A4.5 4.5 0 0 0 17.5 10h-1.79A7.008 7.008 0 0 0 10 5.07" } },
  ]),
  "alert-triangle": shapes([
    { tag: "path", attrs: { "d": "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12", "y1": "9", "y2": "13" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12.01", "y1": "17", "y2": "17" } },
  ]),
  "alert-circle": shapes([
    { tag: "circle", attrs: { "cx": "12", "cy": "12", "r": "10" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12", "y1": "8", "y2": "12" } },
    { tag: "line", attrs: { "x1": "12", "x2": "12.01", "y1": "16", "y2": "16" } },
  ]),
  info: shapes([
    { tag: "circle", attrs: { "cx": "12", "cy": "12", "r": "10" } },
    { tag: "path", attrs: { "d": "M12 16v-4" } },
    { tag: "path", attrs: { "d": "M12 8h.01" } },
  ]),
  "check-circle": shapes([
    { tag: "path", attrs: { "d": "M22 11.08V12a10 10 0 1 1-5.93-9.14" } },
    { tag: "polyline", attrs: { "points": "22 4 12 14.01 9 11.01" } },
  ]),
  "x-circle": shapes([
    { tag: "circle", attrs: { "cx": "12", "cy": "12", "r": "10" } },
    { tag: "path", attrs: { "d": "m15 9-6 6" } },
    { tag: "path", attrs: { "d": "m9 9 6 6" } },
  ]),
  check: shapes([
    { tag: "path", attrs: { "d": "M20 6 9 17l-5-5" } },
  ]),
  globe: shapes([
    { tag: "circle", attrs: { "cx": "12", "cy": "12", "r": "10" } },
    { tag: "line", attrs: { "x1": "2", "x2": "22", "y1": "12", "y2": "12" } },
    { tag: "path", attrs: { "d": "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" } },
  ]),
  shield: shapes([
    { tag: "path", attrs: { "d": "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" } },
  ]),
  lock: shapes([
    { tag: "rect", attrs: { "width": "18", "height": "11", "x": "3", "y": "11", "rx": "2", "ry": "2" } },
    { tag: "path", attrs: { "d": "M7 11V7a5 5 0 0 1 10 0v4" } },
  ]),
  zap: shapes([
    { tag: "polygon", attrs: { "points": "13 2 3 14 12 14 11 22 21 10 12 10 13 2" } },
  ]),
  bell: shapes([
    { tag: "path", attrs: { "d": "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" } },
    { tag: "path", attrs: { "d": "M10.3 21a1.94 1.94 0 0 0 3.4 0" } },
  ]),
  user: shapes([
    { tag: "path", attrs: { "d": "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2" } },
    { tag: "circle", attrs: { "cx": "12", "cy": "7", "r": "4" } },
  ]),
  "arrow-right": shapes([
    { tag: "path", attrs: { "d": "M5 12h14" } },
    { tag: "path", attrs: { "d": "m12 5 7 7-7 7" } },
  ]),
} as const;

export type IconName = keyof typeof ICONS;
