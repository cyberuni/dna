// What waits for somebody, and what they have not read. All of it is asked, and only `answer`, `dealWith` and `markRead` say anything.

import { ask, Refused } from './ask.js'
import { checkName } from './person.js'

/** A wait ends when the one who is waited for answers, or it is dealt with. An answer by anyone else leaves it. */
const OVER = [
	{ role: 'answers', step: 'subject', author: 'value' },
	{ role: 'subject', connects: [{ role: 'field', to: 'dna:dealt_with' }] },
]
export const MOST = 50
const COUNTED = 100

/** The people a message still waits for. */
export async function waitingFor(message, asked) {
	const connects = [
		{ role: 'subject', to: message },
		{ role: 'field', to: 'dna:awaits' },
	]
	const { answers } = await ask({ do: 'connecting', connects, without: OVER, asked })
	return [...new Set(answers.flatMap((one) => one.datums.flatMap((wait) => wait.connects.value ?? [])))]
}

/** The first messages that wait for a person, the one that waits longest first, and whether there are more. */
export async function waiting(person, asked) {
	const connects = [
		{ role: 'value', to: person },
		{ role: 'field', to: 'dna:awaits' },
	]
	const messages = new Set()
	let from
	do {
		const { answers } = await ask({ do: 'connecting', connects, without: OVER, part: { from, most: 100 }, asked })
		for (const wait of answers[0].datums) messages.add(wait.connects.subject[0])
		from = answers[0].more ? answers[0].next : undefined
		if (messages.size > MOST) break
	} while (from)
	return { messages: [...messages].slice(0, MOST), more: messages.size > MOST }
}

/** A message with what it says, who said it, and the threads it is in. */
export async function whole(id, asked) {
	const [got, state, places] = await Promise.all([
		ask({ do: 'get', ids: [id], view: asked.view }),
		ask({ do: 'state', thing: id, field: 'dna:text', asked }),
		ask({ do: 'connecting', connects: [{ role: 'member', to: id }], asked }),
	])
	const sets = [...new Set(places.answers[0].datums.flatMap((place) => place.connects.set ?? []))]
	const are = await Promise.all(sets.map((set) => isThread(set, asked)))
	return {
		message: got.datums[0],
		facts: state.state[0]?.facts ?? [],
		// Several texts are a disagreement only where an application says that there is one.
		isDisputed: !!(state.state[0]?.disagree && state.state[0]?.rule_set),
		threads: sets.filter((_, at) => are[at]),
		names: { ...got.names, ...state.names, ...places.names },
		removed: { ...got.removed, ...state.removed, ...places.removed },
	}
}

/** Whether a message with a text is among its last hundred members. */
async function isThread(set, asked) {
	const { sets } = await ask({ do: 'members', set, fields: ['dna:text'], part: { from: 'last', most: 100 }, asked })
	return sets[0].members.some((one) => one.state.some((state) => state.facts?.length))
}

/** The mark that a person recorded last in a thread, if any. */
async function markOf(thread, person, asked) {
	const { state } = await ask({
		do: 'state',
		thing: thread,
		field: 'dna:read_to',
		asked: { ...asked, only: [person] },
	})
	const number = (fact) => Number(fact.id.split('/').at(-1))
	return (state[0]?.facts ?? []).sort((one, other) => number(other) - number(one))[0]
}

/**
 * How many messages of a thread a person has not read, and the last message it had before they were counted. With no
 * person it is somebody new, who wrote and read nothing.
 */
export async function unread(thread, person, asked) {
	const last = await ask({ do: 'members', set: thread, part: { from: 'last', most: 1 }, asked })
	const without = person ? [{ role: 'recorded', connects: [{ role: 'by', to: person }] }] : []
	const mark = person && (await markOf(thread, person, asked))
	const count = async (after) => {
		const { sets } = await ask({ do: 'members', set: thread, without, after, part: { most: COUNTED }, asked })
		return sets[0].members.length
	}
	const after = mark?.connects.value?.[0]
	const all = await count(after).catch((error) => {
		// A mark on something that never was in this thread says nothing about it.
		if (error instanceof Refused && error.cause === 'not-a-member') return count()
		throw error
	})
	return { count: all, isMore: all >= COUNTED, last: last.sets[0].members[0]?.id }
}

/** A capture or a post by somebody who may be new to the store. Gives who it was recorded as. */
async function capture(who, datums, view) {
	if (who.by.includes('/')) return ask({ do: 'capture', by: who.by, datums, view })
	// DNA cannot tell that this new datum is meant as a person, so the name is looked at first.
	await checkName(who.name)
	return ask({ do: 'capture', by: '#who', datums: [{ key: 'who', content: who.name }, ...datums], view })
}
const isNow = (who, told) => (who.by.includes('/') ? who : { ...who, by: told.keys.who })

export async function markRead(thread, last, who, asked) {
	const mark = who.by.includes('/') && (await markOf(thread, who.by, asked))
	if (!mark) {
		const datums = [{ connects: { subject: thread, field: 'dna:read_to', value: last } }]
		return isNow(who, await capture(who, datums, asked.view))
	}
	await ask({ do: 'edit', fact: mark.id, value: last, meaning: 'happened', by: who.by, view: asked.view })
	return who
}

/** Ends every wait of one message for one person. */
export async function dealWith(message, who, asked) {
	const connects = [
		{ role: 'subject', to: message },
		{ role: 'value', to: who.by },
		{ role: 'field', to: 'dna:awaits' },
	]
	const { answers } = await ask({ do: 'connecting', connects, without: OVER, asked })
	const datums = answers[0].datums.map((wait) => ({
		content: true,
		connects: { subject: wait.id, field: 'dna:dealt_with' },
	}))
	if (datums.length) await capture(who, datums, asked.view)
}

export async function answer(message, thread, text, who, { view }) {
	if (thread) return ask({ do: 'post', thread, text, by: who.by, answers: message, view })
	// It waits in no thread, so its answer is in none.
	const datums = [
		{ key: 'it', connects: { answers: message } },
		{ content: text, connects: { subject: '#it', field: 'dna:text' } },
	]
	return capture(who, datums, view)
}
