// Each goal in the use cases of cynapse's specification, done on DNA as it is, through the TypeScript client.
// Run it after `cargo build` in packages/dna: node .research/cynapse-on-dna/trial.mjs
// It prints what happened. The marks and what they mean are in goals.md.

import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { dna } from '../../packages/dna/client/index.js'

const folder = mkdtempSync(join(tmpdir(), 'dna-trial-'))
const store = join(folder, 'a.dna')
const program = new URL('../../packages/dna/target/debug/dna', import.meta.url).pathname
const { ask: send } = dna({ store, program })
let sent = 0
const ask = (request, how) => (sent++, send(request, how))
const asked = { instance: 'work' }
const goal = async (name, run) => {
	sent = 0
	const said = await run()
	console.log(`${name}\n    ${said}  [${sent} requests]`)
}
const at_once = (count, run) => Promise.all(Array.from({ length: count }, (_, at) => run(at)))
const handle = async (text) => (await ask({ do: 'handle', handle: text, asked })).datums

try {
	const { by: me } = await ask({ do: 'set-up', name: 'work', by: 'council', voices: ['council', 'captain', 'worker'] })
	const [, captain, worker] = (await ask({ do: 'instances' })).instances[0].voices
	const { keys: field } = await ask({
		do: 'capture',
		by: me,
		datums: ['status', 'handled', 'read to', 'awaits', 'published', 'holder'].map((name) => ({
			key: name,
			content: name,
		})),
	})
	/** A thing with a handle and a name. */
	const make = async (text, by = captain, more = []) =>
		(
			await ask({
				do: 'capture',
				by,
				datums: [
					{ key: 'it' },
					{ content: text, connects: { subject: '#it', field: 'name' } },
					{ key: 'handle', content: text },
					{ connects: { alias: '#handle', of: '#it' } },
					...more,
				],
			})
		).keys.it
	const fact = (subject, of, content, by, more = {}) =>
		ask({ do: 'capture', by, datums: [{ key: 'it', content, connects: { subject, field: of, ...more } }] }).then(
			(one) => one.keys.it,
		)
	const post = (thread, by, text, more = {}) =>
		ask({ do: 'post', thread, by, text, ...more }).then((one) => one.message)
	const messages = async (set, fields = ['text']) =>
		(await ask({ do: 'members', set, fields, asked })).sets[0]?.members ?? []

	const [work, inbox] = [await make('github:acme/app#7'), await make('agent/worker')]

	await goal('Runtime: a durable address, kept current', async () => {
		const unit = await make('unit/1', captain)
		await fact(unit, field.status, 'retired', captain)
		await ask({
			do: 'capture',
			by: captain,
			datums: [{ key: 'h', content: 'unit/one' }, { connects: { alias: '#h', of: unit } }],
		})
		assert.deepEqual([await handle('unit/1'), await handle('unit/one')], [[unit], [unit]])
		const find = async () => (await handle('unit/2'))[0] ?? (await make('unit/2', captain))
		const made = new Set(await at_once(8, find))
		return `registers, retires and renames, and both handles lead to it. 8 starts at once registering one address made ${made.size} of them`
	})

	await goal('Runtime: a report about a work item', async () => {
		const [thread] = await handle('github:acme/app#7')
		await post(thread, worker, 'The build is green.')
		return `${(await messages(thread)).length} message in the thread of the item`
	})

	await goal('Runtime: send to a role by name', async () => {
		assert.deepEqual(await handle('agent/nobody'), [])
		await make('agent/twin')
		await make('agent/twin')
		return `no match gives none, and a name of two gives ${(await handle('agent/twin')).length} to choose from`
	})

	await goal('Runtime: notice cheaply that something arrived', async () => {
		const { point } = await ask({ do: 'changes', after: 'now' })
		const waits = ask({ do: 'changes', after: point }, { wait: 5000 })
		await post(work, captain, 'Look at this.')
		const { changes } = await waits
		return `waiting ended with ${changes.length} change, but it is any change of the store, not only mine`
	})

	await goal('Runtime: wait for a reply, in any thread', async () => {
		const asks = await post(work, captain, 'Shall we ship?')
		let { point } = await ask({ do: 'changes', after: 'now' })
		setTimeout(() => post(inbox, worker, 'Not about that.'), 30)
		setTimeout(() => post(inbox, worker, 'Yes, ship.', { answers: asks }), 60)
		for (;;) {
			const { answers } = await ask({ do: 'connecting', connects: [{ to: asks, role: 'answers' }], asked })
			if (answers[0]?.datums.length) return 'a reply in another thread is found, after looking again at each change'
			point = (await ask({ do: 'changes', after: point, most: 1 }, { wait: 5000 })).point
		}
	})

	await goal(
		'Runtime: find the channel of a repository',
		async () => `its handle leads to ${(await handle('github:acme/app#7')).length} datum`,
	)

	await goal('Runtime: an exclusive claim', async () => {
		const service = await make('service/db')
		const held = async () =>
			(await ask({ do: 'state', thing: service, field: field.holder, asked })).state[0]?.facts ?? []
		const got = await at_once(8, async (at) => {
			if ((await held()).length) return false
			await fact(service, field.holder, `unit ${at}`, captain)
			return true
		})
		return `8 units tried at once, and ${got.filter(Boolean).length} believe they hold it`
	})

	await goal('Runtime: bring in the messages of an older store', async () => {
		await post(work, worker, 'Said last month.')
		const { sets } = await ask({ do: 'members', set: work, asked, part: { from: 'last', most: 1 } })
		return `the message says it was recorded at ${sets[0].members[0].recording.at.slice(0, 10)}. The time it was first sent can only be attached`
	})

	await goal('Agent: what is waiting for me', async () => {
		const threads = [inbox, work, ...(await at_once(6, (at) => make(`thread ${at}`)))]
		const seen = new Map()
		for (const thread of threads) {
			for (const text of ['one', 'two', 'three']) seen.set(thread, await post(thread, captain, text))
			await post(thread, captain, 'four')
			await fact(worker, field['read to'], null, worker, { value: seen.get(thread) })
		}
		sent = 0
		let unread = 0
		for (const thread of threads) {
			const all = await messages(thread, [])
			const last = all.findIndex((one) => one.id === seen.get(thread))
			unread += all.slice(last + 1).filter((one) => one.recording.by !== worker).length
		}
		return `${unread} unread in ${threads.length} threads, by reading each thread whole and counting`
	})

	await goal('Agent: mark an inbox message dealt with', async () => {
		const [first] = await messages(inbox)
		await fact(first.id, field.handled, true, worker)
		const open = (await messages(inbox, ['text', field.handled])).filter(
			(one) => !one.state.some((state) => state.field === field.handled && state.facts?.length),
		)
		return `marked, and ${open.length} are left, after reading all of them`
	})

	await goal('Agent: brief myself on a channel in one call', async () => {
		await fact(work, field.status, 'open', captain)
		const [state, last] = await Promise.all([
			ask({ do: 'state', thing: work, asked }),
			ask({ do: 'members', set: work, fields: ['text'], part: { from: 'last', most: 20 }, asked }),
		])
		return `${state.state.length} fields and the last ${last.sets[0].members.length} messages`
	})

	await goal('Agent: record a decision', async () => {
		const { keys } = await ask({ do: 'capture', by: me, datums: [{ key: 'decision', content: 'decision' }] })
		const said = await post(work, captain, 'We ship on Friday.')
		await ask({ do: 'capture', by: captain, datums: [{ connects: { typed: said, type: keys.decision } }] })
		const { answers } = await ask({ do: 'connecting', connects: [{ to: keys.decision, role: 'type' }], asked })
		return `typed, and ${answers[0].datums.length} is found by its type. The message and its type are two captures`
	})

	await goal('Agent: branch a discussion', async () => {
		const [anchor] = await messages(work)
		const side = await make('side talk', captain, [{ connects: { part: '#it', 'derived from': anchor.id } }])
		await post(side, worker, 'Let us talk here.')
		const { answers } = await ask({ do: 'connecting', connects: [{ to: anchor.id, role: 'derived from' }], asked })
		return `the message leads to ${answers[0].datums.length} side thread`
	})

	await goal('Agent: a question open past my own process', async () => {
		const [one, two] = [await post(work, worker, 'Which port?'), await post(work, worker, 'Which host?')]
		for (const question of [one, two]) await fact(question, field.awaits, null, worker, { value: captain })
		await post(work, captain, '5432', { answers: one })
		sent = 0
		const waits = (
			await ask({
				do: 'connecting',
				connects: [
					{ to: captain, role: 'value' },
					{ to: field.awaits, role: 'field' },
				],
				asked,
			})
		).answers[0].datums
		const open = await Promise.all(
			waits.map(
				async ({ connects }) =>
					!(await ask({ do: 'connecting', connects: [{ to: connects.subject[0], role: 'answers' }], asked })).answers[0]
						?.datums.length,
			),
		)
		return `${waits.length} asked, ${open.filter(Boolean).length} still open, after looking for the answers of each`
	})

	await goal('Human: browse and clean up', async () => {
		const wrong = await post(work, worker, 'Posted by mistake.')
		const before = (await messages(work)).length
		const { membership } = (await messages(work)).find((one) => one.id === wrong)
		await ask({ do: 'capture', by: worker, datums: [{ connects: { withdraws: membership } }] })
		const after = (await messages(work)).length
		const threads = (await ask({ do: 'threads', most: 100, asked })).answers[0].threads.length
		const { left } = await ask({ do: 'erase', datums: [wrong], by: me })
		await ask({ do: 'erase', datums: [wrong], fields: ['text'], by: me })
		const { datums } = await ask({ do: 'get', ids: [wrong] })
		const text = (await ask({ do: 'state', thing: wrong, field: 'text', asked })).state[0]?.facts?.[0]?.gone
		const line = await make('a timeline')
		await ask({
			do: 'capture',
			by: me,
			datums: [
				{ key: 'c1', content: 'chapter 1' },
				{ content: 1, connects: { member: '#c1', set: line } },
			],
		})
		const now = (await ask({ do: 'threads', most: 100, asked })).answers[0].threads.length
		return `withdrawn from the thread (${before} to ${after}). Erasing the message alone (${datums[0].gone}) says that its ${left[0]?.field} is left. With the field, the text is ${text}. A timeline counts as a thread (${threads} to ${now})`
	})

	await goal('Human: triage my own inbox', async () => 'the dashboard has no view of what is unread or not handled')

	await goal('Observer: watch without disturbing', async () => {
		const { changes } = await ask({ do: 'changes', after: 'beginning', most: 1000 })
		return `${changes.filter((one) => one.recording.by === worker).length} captures by the worker, and nothing is marked by reading`
	})

	await goal('Consumer: its own types', async () => {
		const { keys } = await ask({
			do: 'capture',
			by: me,
			datums: [
				{ key: 'a', content: 'sdd.decision' },
				{ key: 'b', content: 'sdd.decision' },
			],
		})
		return `a type is any datum. Two called the same are two types: ${keys.a !== keys.b}. Nothing checks a payload`
	})

	await goal('Consumer: write a decision back to GitHub, once', async () => {
		const said = await post(work, captain, 'Write me back.')
		let calls = 0
		await at_once(8, async () => {
			if ((await ask({ do: 'state', thing: said, field: field.published, asked })).state[0]?.facts?.length) return
			calls++
			await fact(said, field.published, 'github:acme/app#7-comment', captain)
		})
		return `8 at once would have written ${calls} comments. The record of it is a fact`
	})

	await goal('Maintainer: healthy, and backed up', async () => {
		const { copy } = await ask({ do: 'copy', place: join(folder, 'copy.dna'), by: me })
		return `copied (${readFileSync(copy).length} bytes). There is no request that checks a store`
	})

	await goal('Any: a request sent twice after its answer was lost', async () => {
		const before = (await messages(work)).length
		await at_once(2, () => post(work, worker, 'Sent once.'))
		return `the thread has ${(await messages(work)).length - before} more messages`
	})

	// The use cases that the owner added on 2026-12-22: cynapse is a network where agents and people communicate.

	await goal('Human: start a conversation', async () => {
		const { point } = await ask({ do: 'changes', after: 'now' })
		const heard = ask({ do: 'changes', after: point, within: 5 })
		const thread = await make('refunds', me, [{ connects: { subject: '#it', field: field.awaits }, content: 'worker' }])
		await post(thread, me, 'Can you look at refunds?')
		const { changes } = await heard
		return `a person opened a channel and wrote. A waiting runtime heard ${changes.length > 0}`
	})

	await goal('Any: join and leave a channel', async () => {
		const place = await fact(worker, field.status, 'member of refunds', me)
		const { point } = await ask({ do: 'changes', after: 'now' })
		await ask({ do: 'capture', by: worker, datums: [{ connects: { withdraws: place } }] })
		const facts = async (more) =>
			(await ask({ do: 'state', thing: worker, field: field.status, asked: { ...asked, ...more } })).state[0]?.facts ??
			[]
		return `members after leaving: ${(await facts({})).length}, and as of before: ${(await facts({ recorded_by: point })).length}`
	})

	await goal(
		'Human: be told',
		async () =>
			'the change feed can drive a notifier. Whether a change is a question for this person takes a reading (G3)',
	)

	await goal('Any: know that it was read', async () => {
		const said = await post(work, me, 'Please read this.')
		await fact(worker, field['read to'], said, worker)
		const { state } = await ask({ do: 'state', thing: worker, field: field['read to'], asked })
		return `the reader's mark is a fact that the sender can ask for: ${state[0].facts.some((one) => one.content === said)}`
	})

	await goal('Any: reach another machine', async () => 'a store belongs to one machine, and no request shares it')
} finally {
	try {
		process.kill(JSON.parse(readFileSync(`${store}.door`, 'utf8')).process)
	} catch {}
	rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
}
