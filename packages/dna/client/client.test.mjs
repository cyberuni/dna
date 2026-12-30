// The client against a real store. Run it after `cargo build`.

import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { createRequire } from 'node:module'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { dna } from './index.js'

const here = dirname(fileURLToPath(import.meta.url))
const program = process.env.DNA ?? join(here, '../target/debug/dna')
const folder = mkdtempSync(join(tmpdir(), 'dna-client-'))
// Nothing of the person who runs the tests is found or changed.
process.env.HOME = folder
let count = 0
const places = []
function opened() {
	const store = join(folder, `${count++}.dna`)
	places.push(store)
	const door = () => JSON.parse(readFileSync(`${store}.door`, 'utf8'))
	return { store, ...dna({ store, program }), stop: () => process.kill(door().process, 'SIGKILL') }
}
after(() => {
	for (const store of places) {
		try {
			process.kill(JSON.parse(readFileSync(`${store}.door`, 'utf8')).process)
		} catch {}
	}
	rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
})

/** The answers of a removal of what one person recorded, for their types. */
const takenBack = {}

/** Bot adds a thing, and says another name of Ann. Then all of that is taken back, and comes back. */
async function takeBack(ask, by, ann, anna) {
	const [bot] = (await ask({ do: 'capture', by, view: 'x', datums: [{ content: 'Bot' }] })).ids
	const [milk] = (await ask({ do: 'capture', by: bot, view: 'x', datums: [{ content: 'Milk' }] })).ids
	const edit = { do: 'edit', fact: anna, content: 'Anne', meaning: 'recorded_wrongly' }
	const { fact: anne } = await ask({ ...edit, by: bot, view: 'x' })
	const request = { do: 'remove', recorded_by: bot, by, view: 'x' }
	takenBack.WouldTakeBack = await ask({ ...request, only_tell: true })
	const { goes, changes } = takenBack.WouldTakeBack
	assert.deepEqual(
		goes.map((one) => one.datum),
		[anne, milk],
		'capture#R1342',
	)
	assert.deepEqual([changes[0].kind, changes[0].about, changes[0].now[0].content], ['value', ann, 'Anne'])
	takenBack.TakenBack = await ask(request)
	const { removal } = takenBack.TakenBack
	const back = await ask({ do: 'remove', datum: removal, by, view: 'x' })
	assert.deepEqual([back.brought_back, back.brought_back_count], [[milk, anne], 2], 'R1132')
	await ask({ do: 'remove', datum: back.removal, by, view: 'x' })
}

/** Sends every request there is, and gives each answer. */
async function everything({ ask }) {
	const answers = {}
	const keep = async (request) => (answers[request.do] = await ask(request))
	const asked = { view: 'x' }
	await keep({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
	const { by } = answers['new-view']
	await ask({ do: 'about' })
	const { keys } = await keep({
		do: 'capture',
		by,
		view: 'x',
		datums: [
			{ key: 'ann' },
			{ key: 'fact', content: 'Ann', connects: { subject: '#ann', field: 'dna:name' } },
			{ key: 'thread' },
			{ key: 'alias', content: 'people/ann' },
			{ connects: { alias: '#alias', of: '#ann' } },
			{ key: 'line' },
			{ connects: { subject: '#thread', timeline: '#line' } },
			{ content: 1, connects: { member: '#ann', set: '#line' } },
			{ key: 'gone', content: 'gone' },
			{ key: 'tea', content: 'tea', connects: { subject: '#ann', field: 'dna:text' } },
			{ key: 'milk', content: 'milk', connects: { subject: '#ann', field: 'dna:text', added_beside: 'dna:text' } },
			{ key: 'kept', content: 'She is called Ann.', connects: { derived_from: '#fact' } },
		],
	})
	await keep({ do: 'about' })
	await keep({ do: 'check' })
	await keep({ do: 'views', built_in_too: true })
	await keep({ do: 'view', view: 'x' })
	await ask({ do: 'capture', by, view: 'x', datums: [{ content: 'Bo' }] })
	await keep({ do: 'change-view', view: 'x', by, include: ['Bo'] })
	await assert.rejects(ask({ do: 'change-view', view: 'x', by, include: ['Tomm', 'Bo', 'Kim'] }), {
		cause: 'not-found',
		missing: ['Tomm', 'Kim'],
	})
	await ask({ do: 'change-view', view: 'x', by: 'me', exclude: ['bo'], any_case: true })
	await keep({ do: 'post', thread: keys.thread, text: 'hello', by, view: 'x', direction: true })
	await keep({
		do: 'edit',
		fact: keys.fact,
		content: 'Anna',
		meaning: 'recorded_wrongly',
		derived_from: [keys.ann],
		by,
		view: 'x',
	})
	await keep({ do: 'holding', datums: [keys.fact], asked })
	await keep({ do: 'fresh', answers: [keys.kept], asked })
	await keep({ do: 'derived', from: [keys.fact], states: ['stale'], asked })
	await keep({ do: 'get', ids: [keys.ann, 'dna:subject'], view: 'x' })
	await keep({ do: 'get', ids: [keys.ann, 'dna:subject'], view: 'x', views_too: true })
	await ask({ do: 'capture', by, view: 'x', datums: [{ connects: { removes: keys.tea, starts_at: '#recording' } }] })
	await keep({ do: 'state', thing: keys.ann, others_too: true, asked })
	await keep({ do: 'members', set: keys.thread, fields: ['dna:text'], part: { from: 'last', most: 5 }, asked })
	const list = await keep({ do: 'change-list', name: 'groceries', by, view: 'x' })
	const told = { list: list.list, by, view: 'x', add: [{ new: 'Milk' }, keys.ann], place: 'first' }
	assert.equal((await ask({ do: 'change-list', ...told, only_tell: true })).only_told, true)
	answers['change-list'] = await ask({ do: 'change-list', ...told })
	const lists = await keep({ do: 'lists', part: { most: 5 }, asked })
	assert.ok(
		lists.lists.some((one) => one.id === list.list && one.items === 2),
		'R1360',
	)
	await keep({ do: 'timeline', scope: keys.thread, asked })
	await keep({ do: 'threads', asked })
	await keep({ do: 'alias', alias: 'people/ann', asked })
	await keep({ do: 'named', name: 'Ann', asked })
	await keep({ do: 'aliases', of: keys.ann, asked })
	await keep({ do: 'words', words: 'call ann', corrected_too: true, part: { most: 1 }, asked })
	await keep({ do: 'search', words: 'call ann', history_too: true, most: 5, asked })
	const kept = await ask({ do: 'search', derived_from: [keys.fact], asked: { view: 'x' } })
	assert.ok(kept.answers[0].datums[0].fits[0].state, 'R1066')
	await keep({ do: 'connecting', connects: [{ to: keys.ann }], corrected_too: true, part: { most: 1 }, asked })
	const counted = { do: 'connecting', connects: [{ to: keys.ann, role: 'subject' }], count_to: 100, asked }
	assert.equal((await ask(counted)).answers[0].counted_all, true)
	assert.equal((await ask({ ...counted, not_kind: 'fact', merged_too: true, part: {} })).answers[0].count, 0)
	assert.deepEqual((await ask({ do: 'state', thing: keys.ann, scopes_too: true, asked })).also_holds_in, [])
	await keep({ do: 'newest', most: 1, fields: ['dna:name'], asked: { view: 'x' } })
	await keep({ do: 'steps', from: keys.thread, ways: [{ pair: ['set', 'member'] }], asked })
	const made = await ask({
		do: 'capture',
		by,
		view: 'x',
		datums: [
			{ key: 'job', content: 'job' },
			{ key: 'text', content: 'field:job' },
			{ connects: { alias: '#text', of: '#job' } },
			{ content: 'What someone does', connects: { subject: '#job', field: 'dna:description' } },
			{ key: 'work', content: 'nurse', connects: { subject: keys.thread, field: '#job' } },
		],
	})
	const all = await ask({ do: 'fields', most: 5, asked })
	assert.deepEqual(
		all.fields.map((one) => [one.id, one.name, one.description, one.used]),
		[[made.keys.job, 'job', 'What someone does', 1]],
		'R1331, R1332',
	)
	// Both kinds of answer, so that the types of both are looked at.
	answers.fields = { ...all, ...(await ask({ do: 'fields', field: made.keys.job, asked })) }
	assert.equal(answers.fields.field.newest[0].content, 'nurse', 'R1333')
	// What is captured with an edit, and only when nothing was found (`unless`).
	const none = { do: 'connecting', connects: [{ to: made.keys.job, role: 'of' }], asked }
	const also = {
		do: 'edit',
		fact: made.keys.work,
		content: 'cook',
		meaning: 'happened',
		by,
		view: 'x',
		datums: [{ content: 'beside' }],
	}
	await assert.rejects(ask({ ...also, unless: [none] }), { cause: 'already-there' })
	await ask(also)
	await keep({ do: 'copy', place: join(folder, `copy-${count++}.dna`), by })
	const would = await ask({ do: 'remove', datum: keys.ann, only_tell: true, by, view: 'x' })
	assert.deepEqual([would.only_told, would.removes], [true, [keys.ann]])
	const { removals } = await ask({ do: 'removed', asked })
	assert.ok(!removals.some((one) => one.removes.includes(keys.ann)), 'nothing is removed')
	const { removal } = await keep({ do: 'remove', datum: keys.ann, by, view: 'x' })
	const removed = await keep({ do: 'removed', most: 1, asked })
	assert.deepEqual([removed.removals[0].removal, removed.removed[keys.ann]], [removal, [removal]], 'R1145, R1150')
	const back = await ask({ do: 'remove', datum: removal, by, view: 'x' })
	assert.deepEqual(back.brought_back, [keys.ann], 'R1132')
	const only_told = await ask({ do: 'erase', datums: [keys.ann], what: 'whole', only_tell: true, by, view: 'x' })
	assert.equal(only_told.parts.names, 1, 'R1164, R1175')
	await takeBack(ask, by, keys.ann, answers.edit.fact)
	await keep({ do: 'erase', datums: [keys.gone], by })
	await keep({ do: 'drop', by, view: 'x' }).catch((error) => {
		assert.equal(error.cause, 'nothing-may-drop')
		answers.drop = { dropped: [], record: null, only_told: false }
	})
	await keep({ do: 'recent', view: 'x' })
	await keep({ do: 'changes', after: 'beginning', view: 'x' })
	const log = await keep({ do: 'log', since: 'beginning', part: { most: 500 }, asked })
	assert.ok(log.steps.some((one) => one.did === 'erased') === false && log.not_in_view > 0, 'R1378')
	assert.ok(
		log.steps.some((one) => one.about === keys.ann),
		'R1376',
	)
	return answers
}

test('it sends every request, starts the service, and its types are what DNA says (R539, R540, R543)', async () => {
	const answers = await everything(opened())
	const [name, text] = ['dna:name', 'dna:text'].map((field) => answers.state.state.find((one) => one.field === field))
	assert.equal(name.facts[0].content, 'Anna')
	assert.equal(name.others[0].corrected_by[0], name.facts[0].id)
	assert.deepEqual([text.facts[0].content, text.others[0].content], ['milk', 'tea'])
	assert.equal(text.others[0].removed_by.length, 1)
	assert.equal(answers.fresh.answers[0].because[0].cause, 'corrected')
	assert.deepEqual(answers.derived.answers, answers.fresh.answers)
	assert.equal(answers.erase.copies[0].record, answers.copy.record)
	assert.equal(answers.members.sets[0].members[0].types[0], 'dna:direction')
	// TypeScript refuses an answer that lacks a part, or has one that the types do not know.
	const lines = Object.entries(answers).map(
		([name, answer]) => `export const ${wordOf(name)}: Answers['${name}'] = ${JSON.stringify(answer)}`,
	)
	for (const [type, answer] of Object.entries(takenBack)) {
		lines.push(`export const of_${type}: import('./index.js').${type} = ${JSON.stringify(answer)}`)
	}
	const every = `type Left = Exclude<keyof Requests, ${Object.keys(answers)
		.map((name) => `'${name}'`)
		.join(' | ')}>\nexport const left: [Left] extends [never] ? true : Left = true`
	const checked = join(here, 'checked.gen.ts')
	writeFileSync(checked, `import type { Answers, Requests } from './index.js'\n${lines.join('\n')}\n${every}\n`)
	try {
		const compiler = join(dirname(createRequire(import.meta.url).resolve('typescript/package.json')), 'bin/tsc')
		const types = [
			'--noEmit',
			'--strict',
			'--target',
			'es2022',
			'--module',
			'nodenext',
			'--lib',
			'es2023,dom,dom.asynciterable',
		]
		execFileSync(process.execPath, [compiler, ...types, checked, join(here, 'types.check.ts')], {
			encoding: 'utf8',
			stdio: 'pipe',
		})
	} catch (error) {
		assert.fail(error.stdout || String(error))
	} finally {
		rmSync(checked)
	}
})
const wordOf = (name) => `of_${name.replaceAll('-', '_')}`

test('a refusal has its cause, and a missing program is told apart (R542)', async () => {
	const { ask, store } = opened()
	await assert.rejects(ask({ do: 'get', ids: ['nothing/1'] }), { name: 'DnaError', cause: 'another-store' })
	await assert.rejects(ask({ do: 'fly' }), { cause: 'not-understood' })
	const absent = join(folder, 'dna')
	await assert.rejects(dna({ store, program: absent }).ask({ do: 'about' }), (error) => {
		assert.equal(error.cause, 'no-dna', 'R542')
		for (const said of [absent, '/install.sh | sh', 'DNA_PROGRAM', 'dna({ program })'])
			assert.ok(error.message.includes(said), `R960: ${said}`)
		return true
	})
	await assert.rejects(
		dna({ store: '/proc/nowhere/a.dna', program }).ask({ do: 'about' }),
		(error) => error.cause !== 'no-dna' && error.message.length > 0,
	)
})

test('it goes on when the service stopped, and nothing is done twice (R540)', async () => {
	const { ask, stop } = opened()
	const { by } = await ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
	for (let at = 0; at < 5; at++) {
		stop()
		await Promise.all(
			[0, 1, 2].map((one) => ask({ do: 'capture', by, view: 'x', datums: [{ content: at * 3 + one }] })),
		)
	}
	const { changes } = await ask({ do: 'changes' })
	const said = changes.slice(1).map((change) => change.datums[0].content)
	assert.deepEqual(
		said.toSorted((a, b) => a - b),
		Array.from({ length: 15 }, (_, at) => at),
	)
})

test('it follows changes from now, each once, also when the service is killed (R547)', async () => {
	const { ask, follow, stop } = opened()
	const { by } = await ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
	const ending = new AbortController()
	const heard = []
	const following = (async () => {
		for await (const change of follow({ signal: ending.signal })) {
			heard.push(change.datums[0].content)
			if (heard.length === 6) ending.abort()
		}
	})()
	await new Promise((soon) => setTimeout(soon, 500))
	for (let at = 0; at < 6; at++) {
		// Killed once before it was given anything, and once after.
		if (at === 0 || at === 3) stop()
		await ask({ do: 'capture', by, view: 'x', datums: [{ content: at }] })
	}
	await following
	assert.deepEqual(heard, [0, 1, 2, 3, 4, 5])
})

test('a wait can be given up', async () => {
	const { ask } = opened()
	await ask({ do: 'about' })
	const since = Date.now()
	await assert.rejects(ask({ do: 'changes', after: 'now' }, { wait: 30_000, signal: AbortSignal.timeout(300) }), {
		name: 'TimeoutError',
	})
	assert.ok(Date.now() - since < 2000)
})

test('a program says in which view it records, and is told it (capture#R1250)', async () => {
	const { ask, stop } = opened()
	const { by, view } = await ask({ do: 'new-view', name: 'main', by: 'Ada', include: ['Ada'] })
	const other = await ask({ do: 'new-view', name: 'mission', by, include: [by], view: 'main' })
	const { keys } = await ask({ do: 'capture', by, datums: [{ key: 'talk' }], view: 'mission' })
	const last = async () => (await ask({ do: 'recent', most: 1 })).changes[0].recording.view
	assert.equal(await last(), other.view)
	await ask({ do: 'post', thread: keys.talk, text: 'hi', by, view })
	assert.equal(await last(), view)
	await assert.rejects(ask({ do: 'post', thread: keys.talk, text: 'hi', by }), { cause: 'no-view' }, 'store#R1256')
	await assert.rejects(ask({ do: 'capture', by, datums: [{}], view: 'nothing' }), { cause: 'not-a-view' })
	await stop?.()
})

test('it installs nothing else (R541)', () => {
	const about = JSON.parse(readFileSync(join(here, '../package.json'), 'utf8'))
	assert.deepEqual(
		[about.dependencies, about.peerDependencies, about.optionalDependencies],
		[undefined, undefined, undefined],
	)
})

test('a change whose answer is lost is not known, and is not sent again (R508, R509)', async () => {
	// A stand-in for the service: it answers the program that looks for it, and loses every other answer.
	let taken = 0
	const service = createServer((request, answer) => {
		let body = ''
		request.on('data', (part) => (body += part))
		request.on('end', () => {
			if (JSON.parse(body).do === 'about') return answer.end('{}')
			taken++
			request.socket.destroy()
		})
	})
	await new Promise((listening) => service.listen(0, '127.0.0.1', listening))
	const store = join(folder, 'stand-in.dna')
	// No process can have this number, and it can work with every program, so nothing takes its place.
	writeFileSync(
		`${store}.door`,
		JSON.stringify({ port: service.address().port, key: 'k', process: 999_999_999, version: '999.0.0', speaks: 15 }),
	)
	const { ask } = dna({ store, program })
	try {
		for (const request of [
			{ do: 'edit', fact: 'a/1', content: 1, by: 'a/1' },
			{ do: 'new-view', name: 'x', by: 'me', include: ['me'] },
			{ do: 'erase', datums: ['a/1'], by: 'a/1' },
			{ do: 'copy', place: '/a.dna', by: 'a/1' },
			{ do: 'drop', by: 'a/1', view: 'x' },
			{ do: 'capture', by: 'a/1', datums: [] },
		]) {
			taken = 0
			await assert.rejects(ask(request), { cause: 'result-not-known' }, `R508: ${request.do}`)
			await new Promise((soon) => setTimeout(soon, 200))
			assert.equal(taken, 1, `R509: ${request.do}`)
		}
	} finally {
		service.close()
	}
})

test('an application is told in time when the service stops taking requests (R549)', async () => {
	let asked = 0
	const service = createServer()
	// It answers the program that looks for it, and takes nothing after that.
	service.on('checkContinue', (request, answer) => {
		if (asked++ > 0) return
		answer.writeContinue()
		request.resume().on('end', () => answer.end('{}'))
	})
	await new Promise((listening) => service.listen(0, '127.0.0.1', listening))
	const store = join(folder, 'silent.dna')
	writeFileSync(
		`${store}.door`,
		JSON.stringify({ port: service.address().port, key: 'k', process: 999_999_999, version: '999.0.0', speaks: 15 }),
	)
	const since = Date.now()
	try {
		await assert.rejects(dna({ store, program }).ask({ do: 'about' }), { cause: 'not-reached' })
		assert.ok(Date.now() - since < 20_000)
	} finally {
		service.closeAllConnections()
		service.close()
	}
})

test('a wait that is cut off is not known, and gives every change when sent again (R550)', async () => {
	const { ask, stop } = opened()
	const { by, point } = await ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
	const cut = assert.rejects(ask({ do: 'changes', after: point }, { wait: 30_000 }), { cause: 'result-not-known' })
	await new Promise((soon) => setTimeout(soon, 500))
	stop()
	await cut
	for (const content of [1, 2]) await ask({ do: 'capture', by, view: 'x', datums: [{ content }] })
	const { changes } = await ask({ do: 'changes', after: point }, { wait: 30_000 })
	assert.deepEqual(
		changes.map((change) => change.datums[0].content),
		[1, 2],
	)
})

test('with no store named, every way in uses the own store of the person (R522)', async () => {
	const [mine, theirs, here, there] = ['mine', 'theirs', 'here', 'there'].map((name) =>
		mkdtempSync(join(folder, `${name}-`)),
	)
	const own = (home) => join(home, '.local/share/dna/store.dna')
	const before = { ...process.env }
	const from = process.cwd()
	const as = (home) => {
		delete process.env.DNA_STORE
		delete process.env.XDG_DATA_HOME
		Object.assign(process.env, { HOME: home, LOCALAPPDATA: join(home, '.local/share') })
	}
	try {
		as(mine)
		assert.equal(existsSync(own(mine)), false)
		process.chdir(here)
		const { store } = await dna({ program }).ask({ do: 'about' })
		assert.ok(existsSync(own(mine)), 'it is made on first use')
		process.chdir(there)
		const typed = JSON.parse(execFileSync(program, ['store', 'show', '--format', 'json'], { encoding: 'utf8' }))
		assert.equal(typed.store, store)
		const call = { jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name: 'dna_about' } }
		const agent = spawnSync(program, ['mcp'], { input: `${JSON.stringify(call)}\n`, encoding: 'utf8' })
		assert.equal(JSON.parse(agent.stdout).result.structuredContent.store, store)
		as(theirs)
		assert.notEqual((await dna({ program }).ask({ do: 'about' })).store, store)
	} finally {
		process.chdir(from)
		for (const name of ['HOME', 'LOCALAPPDATA', 'XDG_DATA_HOME', 'DNA_STORE']) {
			if (before[name] === undefined) delete process.env[name]
			else process.env[name] = before[name]
		}
		for (const home of [mine, theirs]) {
			try {
				process.kill(JSON.parse(readFileSync(`${own(home)}.door`, 'utf8')).process)
			} catch {}
		}
	}
})

test('what must not be there yet is named, and what is left can be asked for', async () => {
	const { ask } = opened()
	const { by } = await ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
	const asked = { view: 'x' }
	const { keys } = await ask({ do: 'capture', by, view: 'x', datums: [{ key: 'thread' }] })
	const first = await ask({ do: 'post', thread: keys.thread, text: 'one', by, view: 'x' })
	const second = await ask({ do: 'post', thread: keys.thread, text: 'two', by, view: 'x' })
	const answer = {
		do: 'post',
		view: 'x',
		thread: keys.thread,
		text: 'yes',
		by,
		answers: first.message,
		unless: [{ do: 'connecting', connects: [{ to: first.message, role: 'answers' }], asked }],
	}
	const { message } = await ask(answer)
	await assert.rejects(ask(answer), { cause: 'already-there', found: [message] })
	const left = async (more) =>
		(await ask({ do: 'members', set: keys.thread, asked, ...more })).sets[0].members.map((one) => one.id)
	assert.deepEqual(await left({ without: [{ role: 'answers' }] }), [second.message, message])
	assert.deepEqual(await left({ after: second.message }), [message])
	assert.equal((await ask({ do: 'check' })).whole, true)
})

/** A place whose service tells something else of itself, as one of another DNA would. */
function told() {
	const place = opened()
	const door = () => JSON.parse(readFileSync(`${place.store}.door`, 'utf8'))
	const tell = (parts) => writeFileSync(`${place.store}.door`, JSON.stringify({ ...door(), ...parts }))
	// Each one finds the service anew.
	return { ...place, door, tell, ask: (request) => dna({ store: place.store, program }).ask(request) }
}

test('numbers decide whether the client and the service work together (R506, R507, R554, R556, R567)', async () => {
	const { ask, door, tell } = told()
	const { by } = await ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
	const first = door().process
	for (const version of ['0.0.1', '999.0.0']) {
		tell({ version })
		await ask({ do: 'about' })
		assert.equal(door().process, first, `R507, R554: ${version}`)
	}
	tell({ oldest_program: 999 })
	await assert.rejects(ask({ do: 'capture', by, view: 'x', datums: [{ content: 'refused' }] }), (error) => {
		assert.equal(error.cause, 'program-too-old', 'R556')
		assert.match(error.message, /Start the program again, or update it/, 'R556')
		return true
	})
	assert.equal(door().process, first, 'R556: the service goes on')
	tell({ oldest_program: 0, speaks: 0 })
	const { changes } = await ask({ do: 'changes' })
	assert.notEqual(door().process, first, 'R506')
	assert.equal(changes.length, 1, 'R500, R556: nothing was done')
})

test('a DNA that is too old for the client is named (R555, R567)', async () => {
	const { ask, door, store } = told()
	await ask({ do: 'about' })
	const first = door().process
	// A client of a later time, which needs more than the service and the program have.
	const env = { ...process.env, DNA_CLIENT_SPEAKS: 999, DNA_CLIENT_OLDEST_SERVICE: 999 }
	const { status, stderr } = spawnSync(program, ['--store', store, 'door'], { env, encoding: 'utf8' })
	assert.equal(status, 1, 'R555')
	assert.equal(JSON.parse(stderr).cause, 'dna-too-old', 'R555')
	assert.equal(door().process, first, 'R555: the service goes on')
	// A program from before the numbers gives a door that tells none.
	const old = join(folder, 'old-dna')
	writeFileSync(old, `#!/bin/sh\necho '{"port":1,"key":"k","process":1,"version":"0.1.0"}'\n`, { mode: 0o755 })
	// What DNA 0.1.0 says, and what a newer one says.
	const refusing = join(folder, 'refusing-dna')
	for (const [said, heard] of [
		['Update DNA', `Update DNA. Run \`${refusing} update\``],
		['Update DNA with `dna update`', 'Update DNA with `dna update`'],
	]) {
		const refusal = JSON.stringify({ cause: 'dna-too-old', message: said })
		writeFileSync(refusing, `#!/bin/sh\ncat >&2 <<'END'\n${refusal}\nEND\nexit 1\n`, { mode: 0o755 })
		await assert.rejects(dna({ store, program: refusing }).ask({ do: 'about' }), (error) => {
			assert.deepEqual([error.cause, error.message], ['dna-too-old', heard], 'R961')
			return true
		})
	}
	await assert.rejects(dna({ store, program: old }).ask({ do: 'about' }), (error) => {
		assert.equal(error.cause, 'dna-too-old', 'R555')
		assert.ok(error.message.includes(`\`${old} update\``), 'R961')
		return true
	})
})

test('what a service does not have is named, and what may bring it (R557, R567)', async () => {
	let why = 'unknown variant `threads`, expected `about`'
	const service = createServer((request, answer) => {
		let body = ''
		request.on('data', (part) => (body += part))
		request.on('end', () => {
			if (request.url === '/open' || JSON.parse(body).do === 'about') return answer.end('{}')
			answer.writeHead(400).end(JSON.stringify({ cause: 'not-understood', message: why }))
		})
	})
	await new Promise((listening) => service.listen(0, '127.0.0.1', listening))
	const store = join(folder, 'lacking.dna')
	const refusal = async (version) => {
		const door = { port: service.address().port, key: 'k', process: 999_999_999, version, speaks: 15 }
		writeFileSync(`${store}.door`, JSON.stringify(door))
		const error = await dna({ store, program })
			.ask({ do: 'threads' })
			.catch((error) => error)
		assert.equal(error.cause, 'not-understood', 'R557')
		return error.message
	}
	try {
		assert.equal(
			await refusal('0.0.1'),
			`${why}. The DNA that is on the machine now is newer and may have it: after \`dna service stop\`, the next command starts it`,
		)
		const newer = `${why}. If that part is spelled right, a newer DNA may have it: run \`${program} update\``
		assert.equal(await refusal('999.0.0'), newer, 'R557, R962: a newer service would not have it')
		for (const mistake of ['missing field `by`', 'invalid type: integer `1`, expected a string']) {
			why = mistake
			assert.equal(await refusal('0.0.1'), mistake, 'R962: a plain mistake does not blame the version')
		}
	} finally {
		service.close()
	}
})

test('an unknown part inside a connection is named, and what may bring it (R557, R962)', async () => {
	const { ask } = opened()
	const datums = [{ connects: { subject: { idd: 'a/1' } } }]
	const { cause, message } = await ask({ do: 'capture', by: 'a/1', datums }).catch((error) => error)
	assert.equal(cause, 'not-understood')
	assert.match(message, /^unknown field `idd`, .* for the role `subject`\. If that part is spelled right, a newer DNA/)
})

test('a service whose store is gone is not replaced', async () => {
	const { store, ask } = opened()
	await ask({ do: 'about' })
	const door = JSON.parse(readFileSync(`${store}.door`, 'utf8'))
	rmSync(store)
	const refused = async (client, id) => {
		await assert.rejects(client.ask({ do: 'about' }), { cause: 'store-gone' }, id)
		assert.equal(existsSync(store), false, id)
		process.kill(door.process, 0)
	}
	await refused({ ask }, 'R572')
	// Also when it is too old for the program, which another client learns from its door.
	writeFileSync(`${store}.door`, JSON.stringify({ ...door, speaks: 0 }))
	await refused(dna({ store, program }), 'R506, R572')
})

test('a stranger takes no note away by calling it a view', async () => {
	const { ask } = opened()
	const { by } = await ask({ do: 'new-view', name: 'main', by: 'Ada', include: ['Ada'] })
	const datums = [{ key: 'bo', content: 'Bo' }]
	const [bo] = (await ask({ do: 'capture', by: '#bo', view: 'main', datums })).ids
	for (const typedFirst of [false, true]) {
		const [note] = (await ask({ do: 'capture', by, view: 'main', datums: [{ content: 'tea' }] })).ids
		const said = [{ connects: { removes: note } }, { connects: { typed: note, type: 'dna:view' } }]
		const taking = ask({ do: 'capture', by: bo, view: 'main', datums: typedFirst ? said.reverse() : said })
		await assert.rejects(taking, { cause: 'typed-as-view' })
		const newest = await ask({ do: 'newest', asked: { view: 'main' } })
		assert.ok(JSON.stringify(newest).includes(note))
	}
})
