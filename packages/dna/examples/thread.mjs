// Two agents hold a conversation, and you can join it.

import { dna } from '@cyberuni/dna'

const [store, times = 'Infinity'] = process.argv.slice(2)
if (!store) {
	console.error('Say where the store is: node examples/thread.mjs <store>')
	process.exit(1)
}
const { ask, follow } = dna({ store })
const asked = { view: 'talk' }

/** The people, the agents and the thread, made once and found again after that. */
async function start() {
	const { views } = await ask({ do: 'views' })
	if (!views.length) {
		const { by } = await ask({ do: 'new-view', name: 'talk', by: 'you', include: ['you'] })
		const agents = [{ content: 'planner' }, { content: 'builder' }]
		const { ids } = await ask({ do: 'capture', by, view: 'talk', datums: agents })
		await ask({ do: 'change-view', view: 'talk', by, include: ids })
	}
	const [{ includes }] = (await ask({ do: 'views' })).views
	const [you, planner, builder] = includes
	const { datums } = await ask({ do: 'alias', alias: 'talk/launch', asked })
	if (datums.length) return { you, planner, builder, thread: datums[0] }
	const { keys } = await ask({
		do: 'capture',
		by: planner,
		view: 'talk',
		datums: [
			{ key: 'thread' },
			{ content: 'Launch', connects: { subject: '#thread', field: 'dna:name' } },
			{ key: 'alias', content: 'talk/launch' },
			{ connects: { alias: '#alias', of: '#thread' } },
		],
	})
	await ask({ do: 'post', thread: keys.thread, by: planner, view: 'talk', text: 'We launch on Friday.' })
	await ask({
		do: 'post',
		thread: keys.thread,
		by: planner,
		view: 'talk',
		text: 'Write the release notes.',
		direction: true,
	})
	return { you, planner, builder, thread: keys.thread }
}

const { builder, thread } = await start()
const place = `${thread.split('/').map(encodeURIComponent).join('/')}`
console.log(`To join, run:\n  dna --store ${store} open "#/thread/${place}"\n`)

/** The builder's whole mind: it answers each direction that it did not answer before. */
async function work() {
	const { sets, names } = await ask({ do: 'members', set: thread, fields: ['dna:text'], asked })
	const messages = sets[0].members
	const says = (message) => message.state[0]?.facts?.[0]?.content
	for (const message of messages) {
		if (!message.types.includes('dna:direction') || message.recording.by === builder) continue
		const isAnswered = messages.some(
			(one) => one.recording.by === builder && one.connects.answers?.includes(message.id),
		)
		if (isAnswered) continue
		console.log(`${names[message.recording.by]}: ${says(message)}`)
		const text = `Done: ${says(message)}`
		await ask({ do: 'post', thread, by: builder, view: 'talk', text, answers: message.id, why: message.id })
		console.log(`builder: ${text}`)
		if (++done >= Number(times)) return
	}
}

let done = 0
// Follow from here before looking at what waits already, so nothing falls between.
const { point } = await ask({ do: 'changes', after: 'now' })
await work()
if (done < Number(times)) {
	for await (const change of follow({ after: point })) {
		if (change.kind === 'captured' && change.recording.by !== builder) await work()
		if (done >= Number(times)) break
	}
}
