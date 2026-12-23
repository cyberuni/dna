// What cynapse asks, timed on a store with a million messages, through the TypeScript client and the service.
// Run it after `cargo build --release` in packages/dna: node .research/cynapse-on-dna/at-scale.mjs [messages]
// The store is made up: 1,000 channels, one with a tenth of all messages, and one person who answered 1 in 100 messages.

import { mkdtempSync, readFileSync, rmSync, statSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { dna } from '../../packages/dna/client/index.js'

const MESSAGES = Number(process.argv[2] ?? 1_000_000)
const CHANNELS = 1000
const AT_ONCE = 2000
const TIMES = 100

// On a disk: the folder for temporary files is often kept in memory, where a flush costs nothing.
const folder = mkdtempSync(join(homedir(), '.cache', 'dna-at-scale-'))
const store = join(folder, 'a.dna')
const program = new URL('../../packages/dna/target/release/dna', import.meta.url).pathname
const { ask } = dna({ store, program })
const asked = { instance: 'work' }

/** One after another, so that nothing waits for anything else. */
async function time(name, run, times = TIMES) {
	const took = []
	let said
	for (let at = 0; at < times; at++) {
		const start = performance.now()
		said = await run(at)
		took.push(performance.now() - start)
	}
	took.sort((one, other) => one - other)
	const part = (of) => took[Math.min(times - 1, Math.floor(times * of))].toFixed(1).padStart(8)
	console.log(`${name.padEnd(58)}${part(0.5)}${part(0.99)}   ${said ?? ''}`)
}

try {
	const { by: council } = await ask({
		do: 'set-up',
		name: 'work',
		by: 'council',
		voices: ['council', 'captain', 'worker'],
	})
	const [, captain, worker] = (await ask({ do: 'instances' })).instances[0].voices
	const { keys } = await ask({
		do: 'capture',
		by: captain,
		datums: Array.from({ length: CHANNELS }, (_, at) => [
			{ key: `c${at}` },
			{ content: `channel ${at}`, connects: { subject: `#c${at}`, field: 'name' } },
			{ key: `h${at}`, content: `github:acme/app#${at}` },
			{ connects: { alias: `#h${at}`, of: `#c${at}` } },
		]).flat(),
	})
	const channels = Array.from({ length: CHANNELS }, (_, at) => keys[`c${at}`])
	const [large, inbox] = channels
	const start = performance.now()
	for (let done = 0; done < MESSAGES; done += AT_ONCE) {
		const datums = Array.from({ length: Math.min(AT_ONCE, MESSAGES - done) }, (_, one) => {
			const at = done + one
			const set = at % 10 === 0 ? large : channels[at % CHANNELS]
			const message = [
				// The message after a question answers it.
				{ key: `m${one}`, ...(at % 100 === 1 && one ? { connects: { answers: `#m${one - 1}` } } : {}) },
				{
					content: `message ${at}, about as long as an agent writes`,
					connects: { subject: `#m${one}`, field: 'text' },
				},
				{ content: at, connects: { member: `#m${one}`, set } },
			]
			if (at % 100 === 0) message.push({ connects: { subject: `#m${one}`, field: 'awaits', value: council } })
			return message
		}).flat()
		await ask({ do: 'capture', by: (done / AT_ONCE) % 2 ? captain : worker, datums })
	}
	const seconds = (performance.now() - start) / 1000
	console.log(
		`${MESSAGES} messages written in ${seconds.toFixed(0)} s, ${(statSync(store).size / 1e6).toFixed(0)} MB\n`,
	)
	console.log(`${'milliseconds'.padEnd(58)}${'half'.padStart(8)}${'99%'.padStart(8)}`)

	const channel = (at) => channels[(at * 37) % CHANNELS]
	const post = (thread, by, text, more) => ask({ do: 'post', thread, by, text, ...more }).then((one) => one.message)
	const end = async (set) =>
		(await ask({ do: 'members', set, part: { from: 'last', most: 50 }, asked })).sets[0].members.at(-1).id

	await time('find a channel by its handle', (at) =>
		ask({ do: 'handle', handle: `github:acme/app#${at}`, asked }).then(() => {}),
	)
	await time('post in the large channel', (at) => post(large, captain, `more ${at}`).then(() => {}))
	await time('claim something, unless it is held', (at) =>
		ask({
			do: 'capture',
			by: captain,
			unless: [{ do: 'state', thing: channel(at), field: 'name', asked: { ...asked, voices: [council] } }],
			datums: [{ content: 'held', connects: { subject: channel(at), field: 'type' } }],
		}).then(() => {}),
	)
	await time('brief me: the last 20 messages of the large channel', () =>
		ask({ do: 'members', set: large, fields: ['text'], part: { from: 'last', most: 20 }, asked }).then(
			({ sets }) => `${sets[0].members.length} messages`,
		),
	)
	const without = [{ role: 'recorded', connects: [{ role: 'by', to: worker }] }]
	const unread = (set, after) =>
		ask({ do: 'members', set, after, without, part: { most: 100 }, asked }).then(({ sets }) => sets[0].members.length)
	const mark = await end(large)
	await time('unread in the large channel, read almost to its end', () =>
		unread(large, mark).then((one) => `${one} unread`),
	)
	await time('unread in the large channel, never read', () => unread(large).then((one) => `${one}, the most it counts`))
	await time(
		'unread in 50 channels, asked together',
		async (at) => {
			const some = Array.from({ length: 50 }, (_, one) => channel(at + one))
			return `${(await Promise.all(some.map((one) => unread(one)))).filter(Boolean).length} of 50`
		},
		20,
	)
	await time('list the 50 newest threads', () =>
		ask({ do: 'threads', most: 50, asked }).then(({ answers }) => answers[0].threads.length),
	)

	const over = [
		{ role: 'answers', step: 'subject' },
		{ role: 'subject', connects: [{ role: 'field', to: 'dealt with' }] },
	]
	const waits = (person) =>
		ask({
			do: 'connecting',
			connects: [
				{ role: 'value', to: person },
				{ role: 'field', to: 'awaits' },
			],
			without: over,
			part: { most: 50 },
			asked,
		}).then(({ answers }) => `${answers[0].datums.length} wait`)
	await post(inbox, worker, 'Shall I?', { awaits: [captain, council] })
	await time('what waits for one who was asked once', () => waits(captain))
	await time(`what waits for one who answered ${MESSAGES / 100}`, () => waits(council), 20)

	await time('wait, and hear of a message', async (at) => {
		const { point } = await ask({ do: 'changes', after: 'now' })
		const heard = ask({ do: 'changes', after: point }, { wait: 5000 })
		await post(channel(at), worker, 'ping')
		return `${(await heard).changes.length} change`
	})
	await time(
		'erase a message with its words',
		async (at) => {
			const { sets } = await ask({ do: 'members', set: channel(at), part: { from: 'last', most: 1 }, asked })
			await ask({ do: 'erase', datums: [sets[0].members[0].id], fields: ['text'], by: council })
		},
		20,
	)
	await time(
		'make a copy',
		(at) => ask({ do: 'copy', place: join(folder, `copy${at}.dna`), by: council }).then(() => {}),
		1,
	)
	await time(
		'check the store',
		() => ask({ do: 'check' }).then((one) => `whole: ${one.whole}, ${one.datums} datums`),
		1,
	)
} finally {
	try {
		process.kill(JSON.parse(readFileSync(`${store}.door`, 'utf8')).process)
	} catch {}
	rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
}
