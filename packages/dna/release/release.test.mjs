// What decides whether a version may be offered. The workflow itself runs only on GitHub.

import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { isForMacos, isStatic } from './build.mjs'
import { hasNotes, notes, reasons } from './check.mjs'
import { checksum, leftToDo, pages, programs } from './offer.mjs'

const asked = { name: 'release', protection_rules: [{ type: 'required_reviewers', reviewers: [{ type: 'User' }] }] }
const good = {
	ref: 'refs/heads/main',
	version: '0.10.0',
	tags: ['2014', 'v0.9.1', 'v0.2.0'],
	environments: [asked],
	isNoted: true,
}

test('a newer version on main, with a reviewer, may be offered', () => {
	assert.deepEqual(reasons(good), [])
	assert.deepEqual(reasons({ ...good, tags: [] }), [])
})

test('R868: a version is refused when nobody would be asked for a yes', () => {
	const without = [
		[],
		[{ ...asked, name: 'github-pages' }],
		[{ name: 'release', protection_rules: [] }],
		[{ name: 'release', protection_rules: [{ type: 'branch_policy' }, { type: 'wait_timer', wait_timer: 30 }] }],
		[{ name: 'release', protection_rules: [{ type: 'required_reviewers', reviewers: [] }] }],
	]
	for (const environments of without) assert.match(reasons({ ...good, environments }).join(), /no required reviewer/)
})

test('R875: a version that has a tag, or is older than one that has, is refused', () => {
	for (const tag of ['v0.10.0', 'v0.10.1', 'v0.11.0', 'v1.0.0'])
		assert.match(reasons({ ...good, tags: ['v0.9.1', tag] }).join(), /not newer than/)
})

test('a version that is not three numbers, or not on main, is refused', () => {
	assert.match(reasons({ ...good, version: '0.10.0-rc.1' }).join(), /not three numbers/)
	assert.match(reasons({ ...good, ref: 'refs/heads/feat/x' }).join(), /released from main/)
	assert.match(reasons({ ...good, ref: 'refs/tags/main' }).join(), /released from main/)
})

test('a version without notes is refused, and the file to write is named', () => {
	assert.equal(hasNotes('0.2.0'), true)
	assert.equal(hasNotes('0.0.9'), false)
	const [refused, ...others] = reasons({ ...good, isNoted: false })
	assert.deepEqual(others, [])
	const named = /packages\/dna\/release\/notes\/0\.10\.0\.md/
	assert.match(refused, named)
	assert.match(notes('0.10.0'), named, 'the file that is read')
})

/** Runs a script of this folder with a `gh` that stands in for GitHub, and gives what the script asked it to change. */
function run(script, { environments = [asked], given = [] }) {
	const folder = mkdtempSync(join(tmpdir(), 'dna-release-'))
	try {
		const answer = environments ? `echo '${JSON.stringify({ environments })}'` : 'exit 1'
		writeFileSync(
			join(folder, 'gh'),
			`#!/bin/sh
case "$*" in
*DELETE* | release*) echo "$*" >>"$0.log" ;;
*repos/a/b/git/matching-refs/tags/v*) echo refs/tags/v0.0.1 ;;
*repos/a/b/environments*) ${answer} ;;
*repos/a/b/releases?*) printf '7\\n8\\n' ;;
*) exit 1 ;;
esac
`,
			{ mode: 0o755 },
		)
		writeFileSync(join(folder, 'gh.log'), '')
		const env = {
			...process.env,
			PATH: `${folder}:${process.env.PATH}`,
			GITHUB_REF: 'refs/heads/main',
			GITHUB_REPOSITORY: 'a/b',
			GITHUB_SHA: 'abc',
		}
		const ended = spawnSync(process.execPath, [fileURLToPath(new URL(script, import.meta.url)), ...given], {
			env,
			encoding: 'utf8',
		})
		return { ...ended, changed: readFileSync(join(folder, 'gh.log'), 'utf8').split('\n').slice(0, -1) }
	} finally {
		rmSync(folder, { recursive: true, force: true })
	}
}

test('the check asks GitHub, prints the version, and refuses when GitHub does not answer', () => {
	const manifest = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8')
	const yes = run('check.mjs', {})
	assert.equal(yes.status, 0, yes.stderr)
	assert.ok(manifest.includes(`\nversion = "${yes.stdout.trim()}"\n`))
	for (const environments of [[], null]) {
		const refused = run('check.mjs', { environments })
		assert.notEqual(refused.status, 0)
		assert.equal(refused.stdout, '')
	}
})

test('R867, R877: every program that was tested is offered in one step, or none', () => {
	const folder = mkdtempSync(join(tmpdir(), 'dna-offer-'))
	const offer = (more) => run('offer.mjs', { given: [folder], ...more })
	const isRefused = (more) => {
		const { status, changed } = offer(more)
		assert.notEqual(status, 0)
		assert.deepEqual(changed, [])
	}
	try {
		const last = join(folder, programs.at(-1))
		for (const name of programs) {
			isRefused()
			writeFileSync(join(folder, name), name)
			isRefused()
			writeFileSync(join(folder, `${name}.sha256`), `${checksum(join(folder, name))}  ${name}\n`)
		}
		isRefused({ environments: [] })
		writeFileSync(last, 'changed')
		isRefused()
		writeFileSync(last, programs.at(-1))

		const { status, stdout, stderr, changed } = offer()
		assert.equal(status, 0, stderr)
		const root = new URL('../../../', import.meta.url)
		const left = leftToDo((page) => readFileSync(new URL(page, root), 'utf8'))
		assert.equal(stdout.trim(), left, 'R869')
		// What a stopped release left goes first.
		assert.match(changed[0], /DELETE repos\/a\/b\/releases\/7$/)
		assert.match(changed[1], /DELETE repos\/a\/b\/releases\/8$/)
		assert.equal(changed.length, 3)
		assert.match(changed[2], /^release create v\d+\.\d+\.\d+ .*--target abc .*--latest/)
		const [, version] = changed[2].split(' create v')[1].match(/^(\S+)/)
		assert.ok(changed[2].includes(` --notes-file ${notes(version)} --generate-notes `), changed[2])
		for (const name of [...programs, 'SHA256SUMS']) assert.ok(changed[2].includes(` ${join(folder, name)} `), name)
		const sums = readFileSync(join(folder, 'SHA256SUMS'), 'utf8')
		assert.match(sums, /^([0-9a-f]{64} {2}dna-(linux|macos)-(x64|arm64)\n){4}$/)
		for (const name of programs) assert.ok(sums.includes(`${checksum(join(folder, name))}  ${name}\n`))
	} finally {
		rmSync(folder, { recursive: true, force: true })
	}
})

test('R869: after a release, each page that does not name the install command is named', () => {
	const names = 'Run `curl -fsSL https://cyberuni.github.io/dna/install.sh | sh`.'
	assert.equal(
		leftToDo(() => names),
		'',
	)
	for (const page of pages) {
		const left = leftToDo((one) => (one === page ? 'Build it with cargo.' : names))
		for (const one of pages) assert.equal(left.includes(one), one === page, one)
		assert.match(left, /install\.sh \| sh/)
	}
})

test('a program that needs a library of the system is not static', { skip: process.platform !== 'linux' }, () => {
	const told = execFileSync('readelf', ['--wide', '--program-headers', '--dynamic', '/bin/sh'], { encoding: 'utf8' })
	assert.equal(isStatic(told), false)
	assert.equal(isStatic(told.replaceAll(/INTERP|\(NEEDED\)/g, '')), true)
	assert.equal(isStatic(''), false)
})

test('R873: a program for macOS needs only what the oldest macOS has', () => {
	const libraries = (...needed) =>
		['dna:', ...needed.map((one) => `\t${one} (compatibility version 1.0.0)`), ''].join('\n')
	const commands = (minos) =>
		`Load command 9\n      cmd LC_BUILD_VERSION\n platform 1\n    minos ${minos}\n      sdk 15.5\n`
	const own = ['/usr/lib/libSystem.B.dylib', '/System/Library/Frameworks/Security.framework/Versions/A/Security']
	assert.equal(isForMacos(libraries(...own), commands('15.0')), true)
	assert.equal(isForMacos(libraries(...own), commands('15.5')), false)
	for (const other of ['/opt/homebrew/lib/libiconv.2.dylib', '/usr/local/lib/libz.1.dylib', '@rpath/libx.dylib'])
		assert.equal(isForMacos(libraries(...own, other), commands('15.0')), false, other)
	assert.equal(isForMacos('', commands('15.0')), false)
})
