// A story with a time of its own: who is Ann at each chapter, before and after the author corrects a fact.

import { dna } from '@cyberuni/dna'

const [store] = process.argv.slice(2)
if (!store) {
	console.error('Say where the store is: node examples/fiction.mjs <store>')
	process.exit(1)
}
const { ask } = dna({ store })
if ((await ask({ do: 'views' })).views.length) {
	console.error('This story is written into a new store. Name another place.')
	process.exit(1)
}

const { by: author } = await ask({ do: 'new-view', name: 'novel', by: 'the author', include: ['the author'] })
const chapters = Array.from({ length: 12 }, (_, at) => at + 1)

/** A fact about Ann that belongs to the story, from a chapter on. */
const inStory = (field, content, chapter) => ({
	content,
	connects: { subject: '#ann', field, 'claimed in': '#story', 'starts at': `#c${chapter}` },
})

const { keys } = await ask({
	do: 'capture',
	by: author,
	view: 'novel',
	datums: [
		{ key: 'story' },
		{ content: 'The long night', connects: { subject: '#story', field: 'dna:name' } },
		{ key: 'timeline' },
		{ connects: { subject: '#story', timeline: '#timeline' } },
		...chapters.flatMap((at) => [
			{ key: `c${at}`, content: `chapter ${at}` },
			{ content: at, connects: { member: `#c${at}`, set: '#timeline' } },
		]),
		{ key: 'ann' },
		{ key: 'trade', content: 'trade' },
		{ key: 'arms', content: 'arms' },
		{ content: 'Ann', connects: { subject: '#ann', field: 'dna:name', 'claimed in': '#story' } },
		inStory('#trade', 'smith', 1),
		{ key: 'captain', ...inStory('#trade', 'captain', 6) },
		inStory('#arms', 2, 1),
		{ key: 'battle', content: 'the battle at the bridge', connects: { 'claimed in': '#story', 'starts at': '#c8' } },
		{ key: 'lost', content: 1, connects: { ...inStory('#arms', 1, 8).connects, because: '#battle' } },
	],
})

/** The names of DNA itself begin with `dna:`, which says little to a reader here. */
const called = (field) => field.replace(/^dna:/, '')

async function ann(chapter, settings = {}) {
	const { state, names } = await ask({
		do: 'state',
		thing: keys.ann,
		asked: { view: 'novel', scopes: [keys.story], at: keys[`c${chapter}`], ...settings },
	})
	return state
		.map(({ field, facts }) => `${called(names[field] ?? field)} ${facts.map((fact) => fact.content).join(' or ')}`)
		.join(', ')
}

console.log('Who is Ann?')
for (const chapter of [1, 7, 10]) console.log(`  at chapter ${chapter}: ${await ann(chapter)}`)

// The author never meant "captain". This was a mistake in the telling, and nothing that happened to Ann.
const { point: before } = await ask({ do: 'changes', after: 'now' })
await ask({
	do: 'edit',
	fact: keys.captain,
	content: 'spy',
	meaning: 'recorded wrongly',
	by: author,
	view: 'novel',
})

console.log('After the author corrected her trade:')
for (const chapter of [1, 7, 10]) console.log(`  at chapter ${chapter}: ${await ann(chapter)}`)
console.log(`  at chapter 10, as the story was told before: ${await ann(10, { recorded_by: before })}`)

// The story stays inside the story.
const { state } = await ask({ do: 'state', thing: keys.ann, asked: { view: 'novel' } })
console.log(`Outside the story, ${state.length ? 'something' : 'nothing'} is known of Ann.`)
