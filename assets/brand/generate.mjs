// Turns the SVGs in this folder into PNG and ICO files.
// Run: npm --prefix apps/setup ci && npm --prefix apps/setup run brand
import { createRequire } from 'node:module'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const { Resvg } = createRequire(join(here, '../../apps/setup/'))('@resvg/resvg-js')

const render = (name, size) =>
  new Resvg(readFileSync(join(here, name), 'utf8'), { fitTo: { mode: 'width', value: size } }).render()

/** Small sizes are stored as plain bitmaps because some tools can't read small PNGs in an ICO. */
function bitmapEntry({ width: w, height: h, pixels }) {
  const maskRow = Math.ceil(w / 32) * 4
  const out = Buffer.alloc(40 + w * h * 4 + maskRow * h)
  out.writeUInt32LE(40, 0); out.writeInt32LE(w, 4); out.writeInt32LE(h * 2, 8)
  out.writeUInt16LE(1, 12); out.writeUInt16LE(32, 14); out.writeUInt32LE(w * h * 4, 20)
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const from = (y * w + x) * 4, to = 40 + ((h - 1 - y) * w + x) * 4, a = pixels[from + 3]
    const plain = (c) => (a ? Math.min(255, Math.round((c * 255) / a)) : 0) // resvg premultiplies
    out[to] = plain(pixels[from + 2]); out[to + 1] = plain(pixels[from + 1]); out[to + 2] = plain(pixels[from]); out[to + 3] = a
  }
  return out
}

function ico(file, sizes, source) {
  const images = sizes.map((s) => {
    const r = render(source(s), s)
    return { size: s, data: s >= 256 ? r.asPng() : bitmapEntry(r) }
  })
  const head = Buffer.alloc(6 + 16 * images.length)
  head.writeUInt16LE(1, 2); head.writeUInt16LE(images.length, 4)
  let offset = head.length
  images.forEach(({ size, data }, i) => {
    const e = 6 + 16 * i
    head[e] = head[e + 1] = size % 256
    head.writeUInt16LE(1, e + 4); head.writeUInt16LE(32, e + 6)
    head.writeUInt32LE(data.length, e + 8); head.writeUInt32LE(offset, e + 12)
    offset += data.length
  })
  writeFileSync(join(here, file), Buffer.concat([head, ...images.map((i) => i.data)]))
}

const logo = (size) => (size <= 24 ? 'logo-small.svg' : 'logo.svg')
const iconSizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]

mkdirSync(join(here, 'png'), { recursive: true })
for (const s of [16, 32, 48, 64, 128, 256, 512, 1024]) writeFileSync(join(here, `png/logo-${s}.png`), render(logo(s), s).asPng())
writeFileSync(join(here, 'png/theme-file-256.png'), render('theme-file.svg', 256).asPng())
ico('winthemr.ico', iconSizes, logo)
ico('theme-file.ico', iconSizes, () => 'theme-file.svg')
