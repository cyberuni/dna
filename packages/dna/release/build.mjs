// Builds the program that a release offers for the processor of this machine, and runs every test against that very file.
// Then it puts the program and its checksum in `target/offer`. It needs `musl-gcc` and the Rust target for musl.

import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('..', import.meta.url))

/** Whether a program needs no library, and no loader, of the system it runs on. */
export function isStatic(program) {
	const parts = execFileSync('readelf', ['--wide', '--program-headers', '--dynamic', program], { encoding: 'utf8' })
	return !/\bINTERP\b|\(NEEDED\)/.test(parts)
}

function main() {
	const target = { x64: 'x86_64-unknown-linux-musl', arm64: 'aarch64-unknown-linux-musl' }[process.arch]
	const name = `dna-linux-${process.arch}`
	const env = { ...process.env, [`CC_${target.replaceAll('-', '_')}`]: 'musl-gcc' }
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
	if (!isStatic(program)) throw new Error(`${program} needs a library of the system`)
	const checksum = () => createHash('sha256').update(readFileSync(program)).digest('hex')
	const built = checksum()

	// From here on cargo is not called, because it could put another program at that place.
	const run = (command, given) =>
		execFileSync(command, given, {
			cwd: root,
			env: { ...process.env, DNA: program, DNA_PROGRAM: program },
			stdio: ['ignore', 'inherit', 'inherit'],
		})
	for (const test of tests) run(test.executable, [])
	run('pnpm', ['test:node'])
	if (checksum() !== built) throw new Error(`${program} is not the one that was built`)

	const offer = join(root, 'target/offer')
	rmSync(offer, { recursive: true, force: true })
	mkdirSync(offer, { recursive: true })
	copyFileSync(program, join(offer, name))
	writeFileSync(join(offer, `${name}.sha256`), `${built}  ${name}\n`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
