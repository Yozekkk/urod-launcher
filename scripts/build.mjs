/** Builds the existing Tauri shell and normalizes public installer filenames. */
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
const repository = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const shell = path.join(repository, 'apps', 'app')
// linuxdeploy's bundled strip cannot read modern Arch/EndeavourOS RELR sections.
// Rust's release profile already strips our binary; keep dependency ELF files intact.
const environment = { ...process.env }
if (process.platform === 'linux') environment.NO_STRIP ??= 'true'
const tauriCli = path.join(shell, 'node_modules', '@tauri-apps', 'cli', 'tauri.js')
const result = spawnSync(process.execPath, [tauriCli, 'build', ...process.argv.slice(2)], { cwd: shell, stdio: 'inherit', env: environment })
if (result.status !== 0) process.exit(result.status ?? 1)
if (process.argv.includes('--no-bundle')) process.exit(0)
const { version } = JSON.parse(fs.readFileSync(path.join(shell, 'tauri.conf.json'), 'utf8'))
const bundleFlag = process.argv.indexOf('--bundles')
const requestedBundles = bundleFlag === -1 ? null : new Set((process.argv[bundleFlag + 1] ?? '').split(','))
for (const [folder, extension, filename] of [
	['nsis', '.exe', `UrodLauncher-Setup-${version}.exe`],
	['msi', '.msi', `UrodLauncher-${version}-x64.msi`],
	['deb', '.deb', `UrodLauncher-${version}-amd64.deb`],
	['rpm', '.rpm', `UrodLauncher-${version}-x86_64.rpm`],
	['appimage', '.AppImage', `UrodLauncher-${version}-x86_64.AppImage`],
]) {
	if (requestedBundles && !requestedBundles.has(folder)) continue
	const directory = path.join(repository, 'target', 'release', 'bundle', folder)
	if (!fs.existsSync(directory)) {
		if (requestedBundles) throw new Error(`Missing ${folder} bundle directory`)
		continue
	}
	// Tauri uses "Name_version_arch"; old bundles must never overwrite this build.
	const artifacts = fs.readdirSync(directory).filter(name => name !== filename && name.endsWith(extension) && (name.includes(`_${version}_`) || name.includes(`-${version}-`)))
	if (artifacts.length !== 1) {
		if (requestedBundles || artifacts.length > 1) throw new Error(`Expected one ${version} ${folder} bundle, found ${artifacts.length}`)
		continue
	}
	const original = path.join(directory, artifacts[0])
	const signature = `${original}.sig`
	const normalized = path.join(directory, filename)
	fs.rmSync(normalized, { force: true })
	fs.renameSync(original, normalized)
	if (fs.existsSync(signature)) {
		fs.rmSync(`${normalized}.sig`, { force: true })
		fs.renameSync(signature, `${normalized}.sig`)
	}
}
