// What decides whether a version may be offered. The workflow itself runs only on GitHub.

import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { isStatic } from './build.mjs'
import { reasons } from './check.mjs'

const asked = { name: 'release', protection_rules: [{ type: 'required_reviewers', reviewers: [{ type: 'User' }] }] }
const good = { ref: 'refs/heads/main', version: '0.10.0', tags: ['2014', 'v0.9.1', 'v0.2.0'], environments: [asked] }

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

test('a version that has a tag, or is older than one that has, is refused', () => {
	for (const tag of ['v0.10.0', 'v0.10.1', 'v0.11.0', 'v1.0.0'])
		assert.match(reasons({ ...good, tags: ['v0.9.1', tag] }).join(), /not newer than/)
})

test('a version that is not three numbers, or not on main, is refused', () => {
	assert.match(reasons({ ...good, version: '0.10.0-rc.1' }).join(), /not three numbers/)
	assert.match(reasons({ ...good, ref: 'refs/heads/feat/x' }).join(), /released from main/)
	assert.match(reasons({ ...good, ref: 'refs/tags/main' }).join(), /released from main/)
})

test('the check asks GitHub, prints the version, and refuses when GitHub does not answer', () => {
	const folder = mkdtempSync(join(tmpdir(), 'dna-release-'))
	try {
		const check = (environments) => {
			const answer = environments ? `echo '${JSON.stringify({ environments })}'` : 'exit 1'
			writeFileSync(
				join(folder, 'gh'),
				`#!/bin/sh\ncase "$*" in *repos/a/b/git/matching-refs/tags/v*) echo refs/tags/v0.0.1 ;; *repos/a/b/environments*) ${answer} ;; esac\n`,
			)
			chmodSync(join(folder, 'gh'), 0o755)
			const env = {
				...process.env,
				PATH: `${folder}:${process.env.PATH}`,
				GITHUB_REF: 'refs/heads/main',
				GITHUB_REPOSITORY: 'a/b',
			}
			return spawnSync(process.execPath, [fileURLToPath(new URL('check.mjs', import.meta.url))], {
				env,
				encoding: 'utf8',
			})
		}
		const manifest = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8')
		const yes = check([asked])
		assert.equal(yes.status, 0, yes.stderr)
		assert.ok(manifest.includes(`\nversion = "${yes.stdout.trim()}"\n`))
		for (const refused of [check([]), check(undefined)]) {
			assert.notEqual(refused.status, 0)
			assert.equal(refused.stdout, '')
		}
	} finally {
		rmSync(folder, { recursive: true, force: true })
	}
})

test('a program that needs a library of the system is not static', { skip: process.platform !== 'linux' }, () => {
	assert.equal(isStatic('/bin/sh'), false)
})
