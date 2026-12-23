// Builds the program that a release offers for this system and processor, and runs every test against that very file.
// Then it puts the program and its checksum in `target/offer`. Linux needs `musl-gcc` and the Rust target for musl.

import { execFileSync } from 'node:child_process'
import { copyFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { checksum } from './offer.mjs'

const root = fileURLToPath(new URL('..', import.meta.url))
const targets = {
	'linux-x64': 'x86_64-unknown-linux-musl',
	'linux-arm64': 'aarch64-unknown-linux-musl',
	'macos-x64': 'x86_64-apple-darwin',
	'macos-arm64': 'aarch64-apple-darwin',
}
/** The oldest macOS that DNA supports (D116). */
const oldestMacos = '15.0'

/** Whether a program needs no library, and no loader, of the system it runs on. It reads what `readelf` tells. */
export function isStatic(told) {
	return /\bLOAD\b/.test(told) && !/\bINTERP\b|\(NEEDED\)/.test(told)
}

/** Whether a program runs on the oldest macOS with what macOS brings. It reads what `otool -L` and `otool -l` tell. */
export function isForMacos(libraries, commands) {
	const needed = libraries.split('\n').filter((line) => line.startsWith('\t'))
	const isOwn = needed.length > 0 && needed.every((line) => /^\t(\/usr\/lib\/|\/System\/Library\/)/.test(line))
	return isOwn && /^\s*minos (\S+)$/m.exec(commands)?.[1] === oldestMacos
}

function main() {
	const system = `${process.platform === 'darwin' ? 'macos' : process.platform}-${process.arch}`
	const target = targets[system]
	if (!target) throw new Error(`DNA is not offered for ${system}`)
	const isMacos = process.platform === 'darwin'
	const env = {
		...process.env,
		...(isMacos ? { MACOSX_DEPLOYMENT_TARGET: oldestMacos } : { [`CC_${target.replaceAll('-', '_')}`]: 'musl-gcc' }),
	}
	const cargo = (...given) =>
		execFileSync(
			'cargo',
			[...given, '--release', '--locked', '--target', target, '--message-format=json-render-diagnostics'],
			{
				cwd: root,
				env,
				encoding: 'utf8',
				maxBuffer: 2 ** 28,
				stdio: ['ignore', 'pipe', 'inherit'],
			},
		)
			.split('\n')
			.filter((line) => line.startsWith('{'))
			.map((line) => JSON.parse(line))
			.filter((one) => one.executable)

	const tests = cargo('test', '--no-run').filter((one) => one.profile.test)
	if (tests.length === 0) throw new Error('cargo built no tests')
	// The program is built last. Cargo builds one for the tests too, at the same place, with parts that only tests need.
	const program = cargo('build').find((one) => one.target.name === 'dna').executable
	const told = (command, ...given) => execFileSync(command, [...given, program], { encoding: 'utf8' })
	const isAlone = isMacos
		? isForMacos(told('otool', '-L'), told('otool', '-l'))
		: isStatic(told('readelf', '--wide', '--program-headers', '--dynamic'))
	if (!isAlone) throw new Error(`${program} needs more than each supported system has`)
	const built = checksum(program)

	// From here on cargo is not called, because it could put another program at that place. Nothing else may change the
	// file either: macOS runs no program that was changed after it was signed, and the linker signs it.
	const run = (command, given) =>
		execFileSync(command, given, {
			cwd: root,
			env: { ...process.env, DNA: program, DNA_PROGRAM: program },
			stdio: ['ignore', 'inherit', 'inherit'],
		})
	for (const test of tests) run(test.executable, [])
	run('pnpm', ['test:node'])
	if (checksum(program) !== built) throw new Error(`${program} is not the one that was built`)

	const offer = join(root, 'target/offer')
	const name = `dna-${system}`
	rmSync(offer, { recursive: true, force: true })
	mkdirSync(offer, { recursive: true })
	copyFileSync(program, join(offer, name))
	writeFileSync(join(offer, `${name}.sha256`), `${built}  ${name}\n`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
