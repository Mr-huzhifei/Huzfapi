#!/usr/bin/env node
/**
 * 由 `desktop-tauri/ui/assets/huzf-512.png`（Huzfvpn 的 huzf 品牌图标）派生全套应用图标。
 *
 * 以前这份脚本手绘上游的苹果蓝 ⇄ 箭头；改名后如果再跑一次 `npm run build:icon`，
 * 旧图标就会被写回来，所以这里改成直接从入库的 huzf 图标缩放合成：
 *   · 桌面端 / PWA 图标：Huzfvpn 主色 #3d5fe0 圆角方底 + 居中的 huzf 图标；
 *   · maskable / Android 自适应前景：留出安全区，图标缩到 60%~62%；
 *   · iOS / Windows / macOS 容器：补齐 .ico（PNG 条目）与 .icns（824/1024 安全区）。
 *
 * 不依赖任何图形库：手写 PNG 解码（含调色板 + tRNS）、双线性采样、PNG 编码，
 * 以及 ICO / ICNS 容器。源图是 8bit RGBA、非隔行；解码器顺手支持 RGB 与索引色，
 * 这样换成另一张 huzf 源图也不会直接崩掉。
 */

import { deflateSync, inflateSync } from 'node:zlib';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..');
const TAURI_ICONS = join(ROOT, 'desktop-tauri', 'src-tauri', 'icons');
const UI_ASSETS = join(ROOT, 'desktop-tauri', 'ui', 'assets');
const MOBILE_RES = join(ROOT, 'desktop-tauri', 'mobile', 'android', 'app', 'src', 'main', 'res');
const SOURCE = join(UI_ASSETS, 'huzf-512.png');

/** Huzfvpn 登录页的 --page-primary，浅色/深色主题下都能托住米白色的 huzf 图形。 */
const ICON_BG = [0x3d, 0x5f, 0xe0];
const LOGO_SCALE = 0.86;
const CORNER_RATIO = 0.225;   // 与旧脚本的圆角方形比例一致
const MASKABLE_SCALE = 0.6;   // 关键内容落在中心 80% 安全圆内
const MACOS_CONTENT_SCALE = 824 / 1024;

// ─── PNG 解码 ──────────────────────────────────────────────

const PNG_MAGIC = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  return pb <= pc ? b : c;
}

function decodePng(buffer) {
  if (!buffer.subarray(0, 8).equals(PNG_MAGIC)) throw new Error('源图不是 PNG');
  let pos = 8;
  let width = 0;
  let height = 0;
  let depth = 0;
  let colorType = 0;
  let interlace = 0;
  let palette = null;
  let transparency = null;
  const idat = [];
  while (pos + 12 <= buffer.length) {
    const length = buffer.readUInt32BE(pos);
    const type = buffer.toString('latin1', pos + 4, pos + 8);
    const data = buffer.subarray(pos + 8, pos + 8 + length);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      depth = data[8];
      colorType = data[9];
      interlace = data[12];
    } else if (type === 'PLTE') palette = data;
    else if (type === 'tRNS') transparency = data;
    else if (type === 'IDAT') idat.push(data);
    else if (type === 'IEND') break;
    pos += 12 + length;
  }
  if (depth !== 8 || interlace !== 0 || ![2, 3, 6].includes(colorType)) {
    throw new Error(`暂不支持的 PNG 格式：depth=${depth} color=${colorType} interlace=${interlace}`);
  }
  if (colorType === 3 && !palette) throw new Error('索引色 PNG 缺少 PLTE');

  const channels = colorType === 6 ? 4 : colorType === 2 ? 3 : 1;
  const stride = width * channels;
  const raw = inflateSync(Buffer.concat(idat));
  if (raw.length !== (stride + 1) * height) throw new Error('PNG 扫描行长度不符');

  const scanlines = Buffer.alloc(stride * height);
  let prev = Buffer.alloc(stride);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    const row = Buffer.from(raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1)));
    for (let i = 0; i < stride; i++) {
      const a = i >= channels ? row[i - channels] : 0;
      const b = prev[i];
      const c = i >= channels ? prev[i - channels] : 0;
      let value = row[i];
      if (filter === 1) value += a;
      else if (filter === 2) value += b;
      else if (filter === 3) value += Math.floor((a + b) / 2);
      else if (filter === 4) value += paeth(a, b, c);
      else if (filter !== 0) throw new Error(`未知的 PNG 滤波器 ${filter}`);
      row[i] = value & 0xff;
    }
    row.copy(scanlines, y * stride);
    prev = row;
  }

  const rgba = Buffer.alloc(width * height * 4);
  for (let i = 0; i < width * height; i++) {
    const o = i * 4;
    if (colorType === 6) {
      rgba[o] = scanlines[o];
      rgba[o + 1] = scanlines[o + 1];
      rgba[o + 2] = scanlines[o + 2];
      rgba[o + 3] = scanlines[o + 3];
    } else if (colorType === 2) {
      rgba[o] = scanlines[i * 3];
      rgba[o + 1] = scanlines[i * 3 + 1];
      rgba[o + 2] = scanlines[i * 3 + 2];
      rgba[o + 3] = 255;
    } else {
      const index = scanlines[i];
      rgba[o] = palette[index * 3];
      rgba[o + 1] = palette[index * 3 + 1];
      rgba[o + 2] = palette[index * 3 + 2];
      rgba[o + 3] = transparency && index < transparency.length ? transparency[index] : 255;
    }
  }
  return { width, height, rgba };
}

// ─── PNG 编码 ──────────────────────────────────────────────

const CRC_TABLE = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c;
  }
  return table;
})();

function crc32(buffer) {
  let c = 0xffffffff;
  for (const byte of buffer) c = CRC_TABLE[(c ^ byte) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, crc]);
}

function encodePng(width, height, rgba) {
  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (stride + 1)] = 0; // filter: none
    rgba.copy(raw, y * (stride + 1) + 1, y * stride, (y + 1) * stride);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;   // bit depth
  ihdr[9] = 6;   // RGBA
  return Buffer.concat([
    PNG_MAGIC,
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

// ─── 缩放与合成 ────────────────────────────────────────────

/** 取源图某点的预乘 RGBA（越界按全透明处理）。 */
function texel(img, x, y) {
  if (x < 0 || y < 0 || x >= img.width || y >= img.height) return [0, 0, 0, 0];
  const o = (y * img.width + x) * 4;
  const a = img.rgba[o + 3] / 255;
  return [img.rgba[o] * a, img.rgba[o + 1] * a, img.rgba[o + 2] * a, a];
}

/** 双线性采样，返回非预乘的 [r,g,b,a(0..1)]；先在预乘空间混合，避免透明边缘发黑。 */
function sample(img, x, y) {
  const x0 = Math.floor(x);
  const y0 = Math.floor(y);
  const fx = x - x0;
  const fy = y - y0;
  const out = [0, 0, 0, 0];
  for (let dy = 0; dy <= 1; dy++) {
    for (let dx = 0; dx <= 1; dx++) {
      const w = (dx ? fx : 1 - fx) * (dy ? fy : 1 - fy);
      const p = texel(img, x0 + dx, y0 + dy);
      for (let k = 0; k < 4; k++) out[k] += p[k] * w;
    }
  }
  if (out[3] <= 0) return [0, 0, 0, 0];
  return [out[0] / out[3], out[1] / out[3], out[2] / out[3], out[3]];
}

/** 圆角方形覆盖率（1px 抗锯齿）。 */
function roundedCoverage(size, x, y) {
  const half = size / 2;
  const radius = size * CORNER_RATIO;
  const dx = Math.abs(x + 0.5 - half) - (half - radius);
  const dy = Math.abs(y + 0.5 - half) - (half - radius);
  const outside = Math.hypot(Math.max(dx, 0), Math.max(dy, 0));
  const d = outside + Math.min(Math.max(dx, dy), 0) - radius;
  return Math.max(0, Math.min(1, 0.5 - d));
}

function circleCoverage(size, x, y) {
  const half = size / 2;
  const d = Math.hypot(x + 0.5 - half, y + 0.5 - half) - half;
  return Math.max(0, Math.min(1, 0.5 - d));
}

/**
 * 把 logo 居中画到 size×size 画布。
 * shape: 'rounded' | 'square' | 'circle' | 'none'；background 为 null 时画布透明。
 */
function compose(img, size, { scale = LOGO_SCALE, background = ICON_BG, shape = 'rounded' } = {}) {
  const content = size * scale;
  const offset = (size - content) / 2;
  const pixels = Buffer.alloc(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let [r, g, b, a] = background ? [...background, 1] : [0, 0, 0, 0];
      const sx = ((x + 0.5 - offset) / content) * img.width - 0.5;
      const sy = ((y + 0.5 - offset) / content) * img.height - 0.5;
      if (sx >= -1 && sx <= img.width && sy >= -1 && sy <= img.height) {
        const [sr, sg, sb, sa] = sample(img, sx, sy);
        r = sr * sa + r * (1 - sa);
        g = sg * sa + g * (1 - sa);
        b = sb * sa + b * (1 - sa);
        a = sa + a * (1 - sa);
      }
      if (shape === 'rounded') a *= roundedCoverage(size, x, y);
      else if (shape === 'circle') a *= circleCoverage(size, x, y);
      const o = (y * size + x) * 4;
      pixels[o] = Math.round(Math.max(0, Math.min(255, r)));
      pixels[o + 1] = Math.round(Math.max(0, Math.min(255, g)));
      pixels[o + 2] = Math.round(Math.max(0, Math.min(255, b)));
      pixels[o + 3] = Math.round(Math.max(0, Math.min(1, a)) * 255);
    }
  }
  return pixels;
}

const pngCache = new Map();
function png(size, opts) {
  const key = `${size}:${opts?.scale ?? LOGO_SCALE}:${opts?.background ?? 'bg'}:${opts?.shape ?? 'rounded'}`;
  if (!pngCache.has(key)) pngCache.set(key, encodePng(size, size, compose(source, size, opts)));
  return pngCache.get(key);
}

function emit(path, buffer) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, buffer);
}

// ─── 各平台产物 ────────────────────────────────────────────

const source = decodePng(readFileSync(SOURCE));
if (source.width !== source.height) throw new Error('huzf 源图必须是正方形');
console.log(`[icon] 源图 ${SOURCE}（${source.width}×${source.height}）`);

// 桌面端 tauri 图标：source.png 是 `tauri icon` 的源图，其余是各平台直接引用的尺寸。
const desktopSizes = [
  ['source.png', 1024], ['icon.png', 512], ['32x32.png', 32], ['64x64.png', 64],
  ['128x128.png', 128], ['128x128@2x.png', 256], ['Square30x30Logo.png', 30],
  ['Square44x44Logo.png', 44], ['Square71x71Logo.png', 71], ['Square89x89Logo.png', 89],
  ['Square107x107Logo.png', 107], ['Square142x142Logo.png', 142], ['Square150x150Logo.png', 150],
  ['Square284x284Logo.png', 284], ['Square310x310Logo.png', 310], ['StoreLogo.png', 50],
];
for (const [name, size] of desktopSizes) emit(join(TAURI_ICONS, name), png(size));

// PWA：普通图标可带圆角与透明边，maskable 必须满铺、不透明且关键内容落在安全圆内。
for (const size of [180, 192, 512]) emit(join(UI_ASSETS, `app-icon-${size}.png`), png(size));
emit(
  join(UI_ASSETS, 'app-icon-maskable-512.png'),
  png(512, { scale: MASKABLE_SCALE, shape: 'square' }),
);

// Android 自适应图标：foreground 是透明底 + 缩小的 logo；普通/圆形启动图标是带底色的图标。
const mipmaps = [
  ['mipmap-mdpi', 48, 108], ['mipmap-hdpi', 72, 162], ['mipmap-xhdpi', 96, 216],
  ['mipmap-xxhdpi', 144, 324], ['mipmap-xxxhdpi', 192, 432],
];
const foreground = { scale: 0.62, background: null, shape: 'none' };
for (const [dir, launcher, fg] of mipmaps) {
  // src-tauri/icons/android 的 hdpi 启动图标历史上是 49×49，保持现有尺寸避免资源名校验变化。
  const tauriLauncher = dir === 'mipmap-hdpi' ? 49 : launcher;
  emit(join(TAURI_ICONS, 'android', dir, 'ic_launcher.png'), png(tauriLauncher));
  emit(join(TAURI_ICONS, 'android', dir, 'ic_launcher_round.png'), png(tauriLauncher, { shape: 'circle' }));
  emit(join(TAURI_ICONS, 'android', dir, 'ic_launcher_foreground.png'), png(fg, foreground));
  emit(join(MOBILE_RES, dir, 'ic_launcher.png'), png(launcher));
  emit(join(MOBILE_RES, dir, 'ic_launcher_round.png'), png(launcher, { shape: 'circle' }));
  emit(join(MOBILE_RES, dir, 'ic_launcher_foreground.png'), png(fg, foreground));
}

// iOS 图标不允许带 alpha，必须是满铺不透明方块，圆角由系统裁。
const iosIcons = [
  ['AppIcon-20x20@1x.png', 20], ['AppIcon-20x20@2x.png', 40], ['AppIcon-20x20@2x-1.png', 40],
  ['AppIcon-20x20@3x.png', 60], ['AppIcon-29x29@1x.png', 29], ['AppIcon-29x29@2x.png', 58],
  ['AppIcon-29x29@2x-1.png', 58], ['AppIcon-29x29@3x.png', 87], ['AppIcon-40x40@1x.png', 40],
  ['AppIcon-40x40@2x.png', 80], ['AppIcon-40x40@2x-1.png', 80], ['AppIcon-40x40@3x.png', 120],
  ['AppIcon-60x60@2x.png', 120], ['AppIcon-60x60@3x.png', 180], ['AppIcon-76x76@1x.png', 76],
  ['AppIcon-76x76@2x.png', 152], ['AppIcon-83.5x83.5@2x.png', 167],
  ['AppIcon-512@2x.png', 1024],
];
const ios = { shape: 'square' };
for (const [name, size] of iosIcons) emit(join(TAURI_ICONS, 'ios', name), png(size, ios));
emit(
  join(ROOT, 'desktop-tauri', 'mobile', 'ios', 'App', 'App', 'Assets.xcassets', 'AppIcon.appiconset', 'AppIcon-512@2x.png'),
  png(1024, ios),
);

// ─── Windows .ico（PNG 条目，Vista 起支持）─────────────────

function encodeIco(entries) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);   // 1 = icon
  header.writeUInt16LE(entries.length, 4);
  const directory = Buffer.alloc(16 * entries.length);
  let offset = 6 + directory.length;
  const blocks = [];
  entries.forEach(([size, data], i) => {
    const o = i * 16;
    directory[o] = size >= 256 ? 0 : size;
    directory[o + 1] = size >= 256 ? 0 : size;
    directory.writeUInt16LE(1, o + 4);    // 色彩平面
    directory.writeUInt16LE(32, o + 6);   // 位深
    directory.writeUInt32LE(data.length, o + 8);
    directory.writeUInt32LE(offset, o + 12);
    offset += data.length;
    blocks.push(data);
  });
  return Buffer.concat([header, directory, ...blocks]);
}

const ico = encodeIco([16, 24, 32, 48, 64, 128, 256].map((size) => [size, png(size)]));
emit(join(TAURI_ICONS, 'icon.ico'), ico);

// ─── macOS .icns（Apple HIG 824/1024 安全区）───────────────
//
// macOS 11–15 的 Dock 不会自动给第三方 .icns 加外边距；可见主体只占中央
// 824×824，四周各留 100px 透明边距，Dock 里才与系统图标一样大。
const ICNS_ENTRIES = [
  ['icp4', 16], ['ic11', 32], ['icp5', 32], ['ic12', 64], ['ic07', 128],
  ['ic13', 256], ['ic08', 256], ['ic14', 512], ['ic09', 512], ['ic10', 1024],
];

function encodeIcns(entries) {
  const blocks = entries.map(([type, data]) => {
    const header = Buffer.alloc(8);
    header.write(type, 0, 4, 'ascii');
    header.writeUInt32BE(8 + data.length, 4);
    return Buffer.concat([header, data]);
  });
  const fileHeader = Buffer.alloc(8);
  fileHeader.write('icns', 0, 4, 'ascii');
  fileHeader.writeUInt32BE(8 + blocks.reduce((sum, b) => sum + b.length, 0), 4);
  return Buffer.concat([fileHeader, ...blocks]);
}

const macos = { scale: MACOS_CONTENT_SCALE, background: null, shape: 'none' };
const icns = encodeIcns(ICNS_ENTRIES.map(([type, size]) => [type, png(size, macos)]));
emit(join(TAURI_ICONS, 'icon.icns'), icns);
console.log(`[icon] 已生成 ${desktopSizes.length + iosIcons.length + mipmaps.length * 6 + 5} 个 PNG/容器文件（icon.ico ${ico.length} bytes，icon.icns ${icns.length} bytes）`);
