import { execSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { resolve, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
import { Resvg } from '@resvg/resvg-js'

const __dirname = dirname(fileURLToPath(import.meta.url))
const root = resolve(__dirname, '..')
const svgPath = resolve(root, 'assets/gitmach-logo.svg')
const iconsDir = resolve(root, 'src-tauri/icons')
const basePngPath = resolve(root, 'assets/gitmach-icon-1024.png')

const svg = readFileSync(svgPath, 'utf-8')

function renderPng(size) {
  const resvg = new Resvg(svg, {
    fitTo: {
      mode: 'width',
      value: size,
    },
    shapeRendering: 2,
    textRendering: 2,
  })
  return Buffer.from(resvg.render().asPng())
}

function buildMultiResIco(entries) {
  // Vista+ 标准 PNG-in-ICO：ICONDIR (6B) + N * ICONDIRENTRY (16B) + PNG 数据体
  const header = Buffer.alloc(6)
  header.writeUInt16LE(0, 0) // reserved
  header.writeUInt16LE(1, 2) // type: 1 = ICO
  header.writeUInt16LE(entries.length, 4)

  const dirBuffers = []
  const dataBuffers = []
  let offset = 6 + entries.length * 16

  for (const { size, buf } of entries) {
    const entry = Buffer.alloc(16)
    entry.writeUInt8(size >= 256 ? 0 : size, 0) // width (0 means 256)
    entry.writeUInt8(size >= 256 ? 0 : size, 1) // height (0 means 256)
    entry.writeUInt8(0, 2) // color count
    entry.writeUInt8(0, 3) // reserved
    entry.writeUInt16LE(1, 4) // color planes
    entry.writeUInt16LE(32, 6) // bits per pixel
    entry.writeUInt32LE(buf.length, 8) // bytes in resource
    entry.writeUInt32LE(offset, 12) // image offset
    dirBuffers.push(entry)
    dataBuffers.push(buf)
    offset += buf.length
  }

  return Buffer.concat([header, ...dirBuffers, ...dataBuffers])
}

// 1. 生成 1024px 底图供 tauri icon 生成 icns / Appx 图标
const png1024 = renderPng(1024)
writeFileSync(basePngPath, png1024)
console.log(`Generated ${basePngPath} (${png1024.byteLength} bytes)`)

execSync(`pnpm tauri icon "${basePngPath}"`, { cwd: root, stdio: 'inherit' })

// 2. 用矢量逐级直出高清 PNG 覆盖桌面端主图标，彻底避免单图缩放模糊
const icoSizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
const icoEntries = icoSizes.map((size) => ({
  size,
  buf: renderPng(size),
}))

const icoBuffer = buildMultiResIco(icoEntries)
writeFileSync(resolve(iconsDir, 'icon.ico'), icoBuffer)

const pngMap = {
  '32x32.png': icoEntries.find((e) => e.size === 32).buf,
  '64x64.png': icoEntries.find((e) => e.size === 64).buf,
  '128x128.png': icoEntries.find((e) => e.size === 128).buf,
  '128x128@2x.png': icoEntries.find((e) => e.size === 256).buf,
  'icon.png': renderPng(512),
}

for (const [name, buf] of Object.entries(pngMap)) {
  writeFileSync(resolve(iconsDir, name), buf)
}

console.log(
  `Updated crisp multi-resolution icon.ico (${icoSizes.join(', ')}) and PNG icons in ${iconsDir}`,
)
