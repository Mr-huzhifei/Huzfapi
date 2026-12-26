import { execFileSync } from 'node:child_process'
import { statSync } from 'node:fs'
import { createRequire } from 'node:module'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const desktop = fileURLToPath(new URL('../desktop-tauri/', import.meta.url))
const cli = createRequire(path.join(desktop, 'package.json')).resolve('@tauri-apps/cli/tauri.js')
const rust = execFileSync('rustc', ['-vV'], { cwd: desktop, encoding: 'utf8' })
const override = process.env.CARGO_BUILD_TARGET
const target = override || rust.match(/^host: (\S+)/m)?.[1]
if (!target?.includes('-windows-')) throw new Error('需要 Windows Rust 工具链')

function tauri(command, ...args) {
  const flags = override ? ['--target', override] : []
  execFileSync(process.execPath, [cli, command, '--ci', ...flags, ...args], { cwd: desktop, stdio: 'inherit' })
}

const cargo = ['--', '--locked', '--package', 'workbuddy-proxy-desktop']
if (target.endsWith('-msvc')) {
  tauri('build', '--bundles', 'nsis', ...cargo)
} else {
  tauri('build', '--no-bundle', ...cargo)
  const loader = path.resolve(desktop, process.env.CARGO_TARGET_DIR || '../target', override || '', 'release', 'WebView2Loader.dll')
  if (!statSync(loader, { throwIfNoEntry: false })?.isFile()) throw new Error(`找不到 WebView2 加载器：${loader}`)
  const resources = { '../../LICENSE': 'LICENSE', '../../licenses/': 'licenses/', [loader.replaceAll('\\', '/')]: 'WebView2Loader.dll' }
  tauri('bundle', '--bundles', 'nsis', '--config', JSON.stringify({ bundle: { resources } }))
}
