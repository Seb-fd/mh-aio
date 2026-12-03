import { readFileSync } from 'node:fs'

const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'))
const tauri = JSON.parse(
  readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'),
)
const cargo = readFileSync(new URL('../src-tauri/Cargo.toml', import.meta.url), 'utf8')
const cargoVer = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1]

let ok = true
if (pkg.version !== tauri.version) {
  console.error(`Version mismatch: package.json ${pkg.version} != tauri.conf.json ${tauri.version}`)
  ok = false
}
if (cargoVer && pkg.version !== cargoVer) {
  console.error(`Version mismatch: package.json ${pkg.version} != Cargo.toml ${cargoVer}`)
  ok = false
}
// Tauri release gate: `tauri build` aborts when the Rust `tauri` crate and the
// NPM `@tauri-apps/api` disagree on major.minor. CI never runs `tauri build`,
// so without this the mismatch only surfaces in the Release workflow (as v0.3.0
// did: crate 2.11.5 vs api 2.12.5). Both sides are pinned to the same `~2.12` range.
const minor = (v) => v?.split('.').slice(0, 2).join('.')
const npmLock = JSON.parse(readFileSync(new URL('../package-lock.json', import.meta.url), 'utf8'))
const apiVer = npmLock.packages?.['node_modules/@tauri-apps/api']?.version
const cargoLock = readFileSync(new URL('../src-tauri/Cargo.lock', import.meta.url), 'utf8')
const rustTauriVer = cargoLock.match(/^name = "tauri"\nversion = "([^"]+)"/m)?.[1]
if (!apiVer || !rustTauriVer) {
  console.error('Tauri check: could not find @tauri-apps/api or tauri crate version')
  ok = false
} else if (minor(apiVer) !== minor(rustTauriVer)) {
  console.error(
    `Tauri minor mismatch: @tauri-apps/api ${apiVer} != tauri crate ${rustTauriVer} (tauri build requires same major.minor)`,
  )
  ok = false
}
if (ok) console.log(`Version sync OK: ${pkg.version}`)
process.exit(ok ? 0 : 1)
