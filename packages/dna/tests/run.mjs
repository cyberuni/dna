// Runs every test of the program, the client, the examples and the dashboard, several groups at the same time.
// Each file in `tests/` is a group. Cargo runs them one after another, and most of the time they only wait.

import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync, statfsSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
// Some tests measure time, so a small machine gets one group at a time.
const atOnce = Math.max(1, Math.floor(availableParallelism() / 4))

/** Runs a program to its end. What it prints is kept, so that groups do not mix. */
function run(program, given, errors = 'pipe', env = process.env) {
	return new Promise((done) => {
		const child = spawn(program, given, { cwd: root, stdio: ['ignore', 'pipe', errors], env })
		const printed = []
		child.stdout.on('data', (some) => printed.push(some))
		child.stderr?.on('data', (some) => printed.push(some))
		child.on('error', (error) => done({ passed: false, printed: `${error}\n` }))
		child.on('close', (code) => done({ passed: code === 0, printed: Buffer.concat(printed).toString() }))
	})
}

// Everything is built first, so no group waits for the compiler, and the client finds the program.
const build = await run('cargo', ['test', '--no-run', '--message-format=json-render-diagnostics'], 'inherit')
if (!build.passed) process.exit(1)
const built = build.printed
	.split('\n')
	.filter((line) => line.startsWith('{'))
	.map((line) => JSON.parse(line))
	.filter((one) => one.profile?.test && one.executable)
if (built.length === 0) throw new Error('cargo built no tests')

const groups = [
	...built.map((one) => ({ name: `${one.target.kind[0]} ${one.target.name}`, program: one.executable, given: [] })),
	{ name: 'examples in the documentation of the code', program: 'cargo', given: ['test', '--doc'] },
	{ name: 'client, examples and dashboard', program: 'pnpm', given: ['test:node'] },
]
// The slowest known ones begin first.
const slow = [
	'test stores',
	'test install',
	'test service',
	'client, examples and dashboard',
	'test copy',
	'test crash',
]
const rank = ({ name }) => (slow.includes(name) ? slow.indexOf(name) : slow.length)
const waiting = groups.toSorted((one, other) => rank(one) - rank(other))

// These try what a real disk and its file system do.
const onDisk = ['lib dna', 'test install', 'test service', 'test copy', 'test crash', 'test moved']

/** A folder that Linux keeps in memory, so that a store does not wait for the disk. None where there is little room. */
function folderInMemory() {
	try {
		const { bavail, bsize } = statfsSync('/dev/shm')
		return bavail * bsize > 2 ** 30 ? mkdtempSync('/dev/shm/dna-tests-') : undefined
	} catch {
		return undefined
	}
}
const inMemory = folderInMemory()
if (inMemory) {
	process.on('exit', () => rmSync(inMemory, { recursive: true, force: true }))
	for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => process.exit(1))
}
const envOf = ({ name }) => (inMemory && !onDisk.includes(name) ? { ...process.env, TMPDIR: inMemory } : process.env)

const failed = []
async function work() {
	for (let group = waiting.shift(); group; group = waiting.shift()) {
		const since = performance.now()
		const { passed, printed } = await run(group.program, group.given, 'pipe', envOf(group))
		const took = ((performance.now() - since) / 1000).toFixed(1)
		console.log(`\n${passed ? '✓' : '✗'} ${group.name} (${took} s)`)
		console.log(printed.trim())
		if (!passed) failed.push(group.name)
	}
}
await Promise.all(Array.from({ length: atOnce }, work))
if (failed.length > 0) {
	console.error(`\nFailed: ${failed.join(', ')}`)
	process.exit(1)
}
console.log(`\nAll ${groups.length} groups passed.`)
