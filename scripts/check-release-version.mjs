import fs from 'node:fs'

const read = (file) => fs.readFileSync(file, 'utf8')
const version = JSON.parse(read('package.json')).version
const tag = process.argv[2]
if (tag && tag !== `v${version}` && tag !== `v${version}-pre-release`) throw new Error(`Tag ${tag} does not match v${version}`)

for (const file of ['apps/app/package.json', 'apps/app-frontend/package.json', 'apps/app/tauri.conf.json']) {
	if (JSON.parse(read(file)).version !== version) throw new Error(`${file} has a different version`)
}
for (const file of ['apps/app/Cargo.toml']) {
	if (read(file).match(/^version = "([^"]+)"/m)?.[1] !== version) throw new Error(`${file} has a different version`)
}
const lock = read('Cargo.lock')
for (const crate of ['urod-launcher']) {
	if (!lock.includes(`name = "${crate}"\nversion = "${version}"`)) throw new Error(`Cargo.lock has a different ${crate} version`)
}
if (read('packaging/arch/PKGBUILD').match(/^pkgver=(.+)$/m)?.[1] !== version) {
	throw new Error('Arch PKGBUILD has a different version')
}
console.log(`Application and packaging versions agree on ${version}; internal libraries retain independent versions`)
