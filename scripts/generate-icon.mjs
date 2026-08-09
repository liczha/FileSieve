/**
 * Renders the FileSieve app icon to `assets/icon.png`.
 *
 * The icon is generated rather than committed as a binary blob so that the
 * palette and geometry stay reviewable in a diff. Run it, then feed the output
 * to `npx tauri icon assets/icon.png` to produce every platform variant.
 *
 * Usage: node scripts/generate-icon.mjs [size]
 */

import { deflateSync } from "node:zlib";
import { writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const SIZE = Number(process.argv[2] ?? 1024);
const SS = 3; // supersampling factor, for anti-aliased edges

const TOP = [99, 102, 241]; // indigo
const BOTTOM = [20, 184, 166]; // teal
const INK = [255, 255, 255];

const lerp = (a, b, t) => a + (b - a) * t;
const clamp01 = (t) => Math.min(1, Math.max(0, t));

/** Signed distance to a rounded rectangle centred on (cx, cy). */
function roundedRect(px, py, cx, cy, halfW, halfH, radius) {
  const dx = Math.abs(px - cx) - (halfW - radius);
  const dy = Math.abs(py - cy) - (halfH - radius);
  const outside = Math.hypot(Math.max(dx, 0), Math.max(dy, 0));
  return outside + Math.min(Math.max(dx, dy), 0) - radius;
}

/** Signed distance to a line segment. */
function segment(px, py, ax, ay, bx, by) {
  const vx = bx - ax;
  const vy = by - ay;
  const t = clamp01(((px - ax) * vx + (py - ay) * vy) / (vx * vx + vy * vy));
  return Math.hypot(px - (ax + vx * t), py - (ay + vy * t));
}

/**
 * The mark: a funnel (the sieve) with three grains falling out of the neck --
 * many things go in, one comes out.
 */
function markDistance(x, y, s) {
  const stroke = 0.052 * s;

  // Funnel walls converging from the rim down to the neck.
  const rimY = 0.24 * s;
  const neckY = 0.55 * s;
  const left = segment(x, y, 0.23 * s, rimY, 0.45 * s, neckY);
  const right = segment(x, y, 0.77 * s, rimY, 0.55 * s, neckY);
  const rim = segment(x, y, 0.23 * s, rimY, 0.77 * s, rimY);
  const neck = segment(x, y, 0.45 * s, neckY, 0.55 * s, neckY);

  let d = Math.min(left, right, rim, neck) - stroke / 2;

  // Grains below the neck, shrinking as they fall.
  const grains = [
    [0.5, 0.665, 0.05],
    [0.5, 0.775, 0.036],
    [0.5, 0.865, 0.024],
  ];
  for (const [gx, gy, r] of grains) {
    d = Math.min(d, Math.hypot(x - gx * s, y - gy * s) - r * s);
  }
  return d;
}

function render(size) {
  const w = size * SS;
  const pixels = Buffer.alloc(size * size * 4);

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let r = 0;
      let g = 0;
      let b = 0;
      let a = 0;

      for (let sy = 0; sy < SS; sy++) {
        for (let sx = 0; sx < SS; sx++) {
          const px = (x * SS + sx + 0.5) / SS;
          const py = (y * SS + sy + 0.5) / SS;

          // Squircle-ish background, matching platform icon conventions.
          const bg = roundedRect(px, py, size / 2, size / 2, size * 0.46, size * 0.46, size * 0.22);
          const bgAlpha = clamp01(0.5 - bg);
          if (bgAlpha <= 0) continue;

          const t = py / size;
          let cr = lerp(TOP[0], BOTTOM[0], t);
          let cg = lerp(TOP[1], BOTTOM[1], t);
          let cb = lerp(TOP[2], BOTTOM[2], t);

          const markAlpha = clamp01(0.5 - markDistance(px, py, size));
          if (markAlpha > 0) {
            cr = lerp(cr, INK[0], markAlpha);
            cg = lerp(cg, INK[1], markAlpha);
            cb = lerp(cb, INK[2], markAlpha);
          }

          r += cr * bgAlpha;
          g += cg * bgAlpha;
          b += cb * bgAlpha;
          a += bgAlpha;
        }
      }

      const samples = SS * SS;
      const alpha = a / samples;
      const i = (y * size + x) * 4;
      // Straight (non-premultiplied) alpha, which is what PNG expects.
      pixels[i] = alpha > 0 ? Math.round(r / a) : 0;
      pixels[i + 1] = alpha > 0 ? Math.round(g / a) : 0;
      pixels[i + 2] = alpha > 0 ? Math.round(b / a) : 0;
      pixels[i + 3] = Math.round(alpha * 255);
    }
  }

  void w;
  return pixels;
}

const CRC_TABLE = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c;
  }
  return table;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (const byte of buf) c = CRC_TABLE[(c ^ byte) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, crc]);
}

function encodePng(pixels, size) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // colour type: RGBA
  // 10..12 stay zero: deflate, adaptive filtering, no interlace.

  // One filter byte (0 = None) per scanline.
  const raw = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y++) {
    raw[y * (size * 4 + 1)] = 0;
    pixels.copy(raw, y * (size * 4 + 1) + 1, y * size * 4, (y + 1) * size * 4);
  }

  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

const outPath = resolve(dirname(fileURLToPath(import.meta.url)), "..", "assets", "icon.png");
mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, encodePng(render(SIZE), SIZE));
console.log(`wrote ${outPath} (${SIZE}x${SIZE})`);
