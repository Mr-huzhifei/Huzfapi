import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const read = (relative) => fs.readFileSync(path.join(root, relative), 'utf8')
const fail = (message) => {
  throw new Error(`打包配置校验失败：${message}`)
}
const assert = (condition, message) => {
  if (!condition) fail(message)
}

const build = read('.github/workflows/build.yml')
const mobile = read('.github/workflows/mobile-packages.yml')
const release = read('scripts/release.sh')
const workflow = read('.github/workflows/release.yml')
const dockerfile = read('Dockerfile')

for (const job of ['macos:', 'windows:', 'linux-desktop:', 'linux-server:', 'windows-server:', 'publish:']) {
  assert(build.includes(`\n  ${job}`), `build.yml 缺少 ${job} 作业`)
}
for (const artifact of [
  'name: macos-universal',
  'name: windows-nsis',
  'name: linux-desktop',
  'name: linux-server-${{ matrix.arch }}',
  'name: windows-server-amd64',
]) {
  assert(build.includes(artifact), `build.yml 缺少 artifact ${artifact}`)
}
for (const artifact of ['name: android-apk', 'name: ios-ipa']) {
  assert(mobile.includes(artifact), `mobile-packages.yml 缺少 artifact ${artifact}`)
}
for (const file of [
  'install.sh',
  'install-linux.sh',
  'install-docker.sh',
  'install-proxy.sh',
  'docker-compose.yml',
  'docker-compose.proxy.yml',
  'docker-compose.https.yml',
  'packaging/docker/Dockerfile.release',
  'packaging/docker/Caddyfile',
  'scripts/build-windows.mjs',
  'scripts/deploy-baota.sh',
  'packaging/linux/install.sh',
  'packaging/linux/huzfapi.service',
  'packaging/linux/huzfapi.env.example',
  'packaging/windows/install-service.ps1',
]) {
  assert(fs.existsSync(path.join(root, file)), `缺少打包依赖 ${file}`)
}
for (const locale of ['', '.en', '.zh-Hant', '.ja', '.ko', '.pt-BR']) {
  const doc = read(`docs/install${locale}.md`)
  for (const script of ['install.sh', 'install-linux.sh', 'install-docker.sh', 'install-proxy.sh']) {
    assert(doc.includes(`/Mr-huzhifei/Huzfapi/main/${script})`), `install${locale}.md 缺少 ${script} 入口`)
  }
}
assert(build.includes('huzfapi-server-linux-${{ matrix.arch }}.tar.gz'), 'Linux 服务端包名未统一')
assert(build.includes('huzfapi-server-windows-amd64'), 'Windows 服务端包名未统一')
assert(build.includes('out/bundle/huzfapi-server'), 'Docker bundle 导出路径未校验')
assert(dockerfile.includes('COPY --from=builder /build/huzfapi-server /bundle/huzfapi-server'), 'Dockerfile bundle 二进制名不一致')
assert(!build.includes('repository_dispatch'), 'build.yml 仍在使用失效的跨仓库派发')
assert(release.includes('--workflow=build'), 'release.sh 未查找 build 工作流')
assert(workflow.includes('workflow_call:') && !workflow.includes('\n  push:'), '禁止在打包成功前单独创建 Release')
assert(workflow.includes("github.event_name == 'push'") && workflow.includes('refs/tags/v'), '发布作业必须限制为 tag 推送')

const versions = [
  ['package.json', JSON.parse(read('package.json')).version],
  ['desktop-tauri/package.json', JSON.parse(read('desktop-tauri/package.json')).version],
  ['desktop-tauri/mobile/package.json', JSON.parse(read('desktop-tauri/mobile/package.json')).version],
]
const cargoVersion = read('desktop-tauri/src-tauri/Cargo.toml').match(/^version\s*=\s*"([^"]+)"/m)?.[1]
const tauriVersion = JSON.parse(read('desktop-tauri/src-tauri/tauri.conf.json')).version
const serverVersion = read('desktop-tauri/src-tauri/server/Cargo.toml').match(/^version\s*=\s*"([^"]+)"/m)?.[1]
versions.push(['desktop-tauri/src-tauri/Cargo.toml', cargoVersion])
versions.push(['desktop-tauri/src-tauri/tauri.conf.json', tauriVersion])
versions.push(['desktop-tauri/src-tauri/server/Cargo.toml', serverVersion])
const mobileLock = JSON.parse(read('desktop-tauri/mobile/package-lock.json'))
versions.push(['mobile lock', mobileLock.version], ['mobile lock root', mobileLock.packages[''].version])
const uniqueVersions = new Set(versions.map(([, version]) => version))
assert(!uniqueVersions.has(undefined) && uniqueVersions.size === 1, `版本号不一致：${versions.map(([file, version]) => `${file}=${version}`).join(', ')}`)

const version = versions[0][1]
if (process.env.GITHUB_REF_TYPE === 'tag') {
  assert(process.env.GITHUB_REF_NAME === `v${version}`, `标签 ${process.env.GITHUB_REF_NAME} 与 v${version} 不一致`)
}
// 打包直接使用入库图片，不能让旧的浏览器图标或某个平台的启动图随包发布。
execFileSync(process.execPath, [path.join(root, 'build/make-icon.mjs'), '--check'], { stdio: 'inherit' })
console.log(`打包配置通过：${version}，桌面及服务端 5 类作业，手机端 2 个手动作业。`)
