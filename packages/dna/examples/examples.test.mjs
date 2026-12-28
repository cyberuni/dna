// Each example does what its instructions say. Run it after `cargo build`.

import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { dna } from '@cyberuni/dna'

const here = dirname(fileURLToPath(import.meta.url))
const program = process.env.DNA_PROGRAM ?? join(here, '../target/debug/dna')
const folder = mkdtempSync(join(tmpdir(), 'dna-examples-'))
// Nothing of the person who runs the tests is found or changed.
process.env.HOME = folder
const env = { ...process.env, DNA_PROGRAM: program }
const run = (name, ...args) => execFileSync(process.execPath, [join(here, name), ...args], { env, encoding: 'utf8' })
after(() => {
	for (const door of readdirSync(folder).filter((one) => one.endsWith('.door'))) {
		try {
			process.kill(JSON.parse(readFileSync(join(folder, door), 'utf8')).process)
		} catch {}
	}
	rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
})

test('two agents talk, the owner joins, and nothing is done twice', async () => {
	const store = join(folder, 'thread.dna')
	const talk = spawn(process.execPath, [join(here, 'thread.mjs'), store, '2'], { env })
	let said = ''
	talk.stdout.on('data', (more) => (said += more))
	talk.stderr.on('data', (more) => (said += more))
	const ended = new Promise((end) => talk.on('exit', end))
	while (!said.includes('builder: Done: Write the release notes.')) {
		assert.equal(talk.exitCode, null, said)
		await new Promise((soon) => setTimeout(soon, 20))
	}
	const { ask } = dna({ store, program })
	const asked = { view: 'talk' }
	const [{ includes }] = (await ask({ do: 'views' })).views
	const [thread] = (await ask({ do: 'alias', alias: 'talk/launch', asked })).datums
	await ask({ do: 'post', thread, view: 'talk', by: includes[0], text: 'Move it to Monday.', direction: true })
	assert.equal(await ended, 0, said)
	assert.match(said, /you: Move it to Monday\.\nbuilder: Done: Move it to Monday\./)
	await ask({ do: 'post', thread, view: 'talk', by: includes[0], text: 'Tell everyone.', direction: true })
	assert.doesNotMatch(run('thread.mjs', store, '1'), /Monday/)
	const { sets } = await ask({ do: 'members', set: thread, asked })
	assert.equal(sets[0].members.length, 7)
})

test('a story tells who Ann is at each chapter, before and after a correction', () => {
	assert.equal(
		run('fiction.mjs', join(folder, 'story.dna')),
		`Who is Ann?
  at chapter 1: name Ann, trade smith, arms 2
  at chapter 7: name Ann, trade captain, arms 2
  at chapter 10: name Ann, trade captain, arms 1
After the author corrected her trade:
  at chapter 1: name Ann, trade smith, arms 2
  at chapter 7: name Ann, trade spy, arms 2
  at chapter 10: name Ann, trade spy, arms 1
  at chapter 10, as the story was told before: name Ann, trade captain, arms 1
Outside the story, nothing is known of Ann.
`,
	)
})

test('issues are read, related, and make a note stale when they change', () => {
	const store = join(folder, 'issues.dna')
	const file = join(folder, 'issues.json')
	const issues = [
		{
			number: 1,
			title: 'The plan',
			state: 'OPEN',
			updatedAt: '2026-01-01T10:00:00Z',
			body: 'Starts with #2, not a/b#1.',
		},
		{ number: 2, title: 'The first step', state: 'OPEN', updatedAt: '2026-01-02T10:00:00Z', body: null },
	]
	const read = () => {
		writeFileSync(file, JSON.stringify(issues))
		return run('github.mjs', store, 'read', 'acme/shop', file)
	}
	assert.equal(read(), '2 issues read, 2 of them new or changed.\n')
	assert.equal(read(), '2 issues read, 0 of them new or changed.\n')
	assert.equal(
		run('github.mjs', store, 'show', 'acme/shop#1'),
		'name: The plan\nstate: open\nmentions: The first step\n',
	)
	run('github.mjs', store, 'note', 'acme/shop#2', 'Nobody', 'works', 'on it.')
	assert.equal(run('github.mjs', store, 'stale'), '0 notes are stale.\n')
	Object.assign(issues[1], { state: 'CLOSED', updatedAt: '2026-01-05T10:00:00Z' })
	assert.equal(read(), '2 issues read, 1 of them new or changed.\n')
	assert.equal(
		run('github.mjs', store, 'stale'),
		'“Nobody works on it.” about “The first step”: it said “open”\n1 note is stale.\n',
	)
	assert.match(run('github.mjs', store, 'show', 'acme/shop#2'), /state: closed\n/)
})
