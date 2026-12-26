import { createHash } from 'node:crypto'
import { createReadStream } from 'node:fs'
import { lstat, readFile, readdir, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { execFileSync } from 'node:child_process'

const directory = process.argv[2]
if (!directory) throw new Error('用法: node scripts/verify-packages.mjs <产物目录>')
const { version } = JSON.parse(await readFile(new URL('../package.json', import.meta.url), 'utf8'))
const commit = process.env.GITHUB_SHA || execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim()
const packages = [
  `Huzfapi_${version}_universal.dmg`,
  `Huzfapi_${version}_x64-setup.exe`,
  `Huzfapi_${version}_amd64.deb`,
  `Huzfapi_${version}_amd64.AppImage`,
  'huzfapi-server-linux-amd64.tar.gz',
  'huzfapi-server-linux-arm64.tar.gz',
  'huzfapi-server-windows-amd64.zip',
]
const expected = new Set(packages.flatMap((name) => [name, `${name}.sha256`]))
const manifest = `Huzfapi-${version}-manifest.md`
for (const entry of await readdir(directory, { withFileTypes: true })) {
  if (!entry.isFile() || (!expected.delete(entry.name) && entry.name !== manifest)) {
    throw new Error(`非预期产物：${entry.name}`)
  }
}
if (expected.size) throw new Error(`缺少产物：${[...expected].join(', ')}`)

const lines = [`Huzfapi ${version}`, `commit: ${commit}`, '', '| 文件 | 字节 | SHA-256 |', '| --- | ---: | --- |']
for (const name of packages) {
  const file = path.join(directory, name)
  const { size } = await lstat(file)
  if (!size) throw new Error(`空文件：${name}`)
  const hash = createHash('sha256')
  for await (const chunk of createReadStream(file)) hash.update(chunk)
  const digest = hash.digest('hex')
  const checksum = await readFile(`${file}.sha256`, 'utf8')
  if (checksum.trimEnd() !== `${digest}  ${name}`) throw new Error(`校验和或文件名不匹配：${name}`)
  lines.push(`| \`${name}\` | ${size} | \`${digest}\` |`)
}
await writeFile(path.join(directory, manifest), `${lines.join('\n')}\n`)
console.log(`已核对 ${packages.length} 个包及其 SHA-256：${manifest}`)
