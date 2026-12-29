// Mistakes that the types must catch before a program runs (R543). `client.test.mjs` compiles this file.

import { type DnaError, dna } from './index.js'

const { ask, follow } = dna({ store: 'a.dna' })

export async function right(error: DnaError) {
	const { state } = await ask({
		do: 'state',
		thing: 'a/1',
		asked: { view: 'x', only: 'every', scopes: [null, 'a/2'] },
	})
	const said: string | number | boolean | null | undefined = state[0]?.facts?.[0]?.content
	const next = await ask({ do: 'state', thing: 'a/1', others_too: true })
	if (next.state[0]?.others?.[0]?.starts_later) return next.state[0].others[0].removed_by
	const [match] = (await ask({ do: 'connecting', connects: [{ to: 'a/1' }], corrected_too: true })).answers
	const would = await ask({ do: 'remove', datum: 'a/1', only_tell: true, by: 'a/1' })
	const { removal } = await ask({ do: 'remove', datum: 'a/1', by: 'a/1' })
	const back = await ask({ do: 'remove', recorded_by: 'a/2', view: 'x', only_tell: true, by: 'a/1' })
	const taken = await ask({ do: 'remove', recorded_by: 'a/2', view: 'x', by: 'a/1' })
	if (back.changes[0]?.kind === 'rule') return [taken.removal, back.changes_count, back.goes[0]?.says]
	if (would.only_told) return [removal, ...would.removes]
	if (error.cause === 'removed') return match?.datums[0]?.removed_by
	for await (const change of follow({ after: 'beginning' })) if (change.kind === 'erased') return change.gone
	return error.cause === 'result-not-known' ? said : undefined
}

export async function wrong(error: DnaError) {
	// @ts-expect-error: no such request
	await ask({ do: 'stat', thing: 'a/1' })
	// @ts-expect-error: a part of the request is misspelled
	await ask({ do: 'state', thng: 'a/1' })
	// @ts-expect-error: a setting is misspelled
	await ask({ do: 'state', thing: 'a/1', asked: { recordedBy: 'now' } })
	// @ts-expect-error: a part that this request does not have
	await ask({ do: 'state', thing: 'a/1', set: 'a/2' })
	// @ts-expect-error: kept answers are judged each for its own time
	await ask({ do: 'fresh', answers: ['a/1'], asked: { at: '2026-01-01' } })
	// @ts-expect-error: a fact that is searched for names its field
	await ask({ do: 'search', facts: [{ content: 'nurse' }] })
	// @ts-expect-error: a search says why something fitted as `fits`
	;(await ask({ do: 'search', words: 'ann' })).answers[0]?.datums[0]?.why
	// @ts-expect-error: a condition needs a role
	await ask({ do: 'members', set: 'a/1', without: [{ step: 'a/2' }] })
	// @ts-expect-error: no such question for a capture
	await ask({ do: 'capture', by: 'a/1', datums: [], unless: [{ do: 'members', set: 'a/1' }] })
	// @ts-expect-error: a capture needs an author
	await ask({ do: 'capture', datums: [] })
	// @ts-expect-error: what only tells makes no removal
	;(await ask({ do: 'remove', datum: 'a/1', only_tell: true, by: 'a/1' })).removal
	// @ts-expect-error: what was removed does not tell what changed
	;(await ask({ do: 'remove', recorded_by: 'a/2', view: 'x', by: 'a/1' })).changes
	const { state } = await ask({ do: 'state', thing: 'a/1' })
	// @ts-expect-error: a part of the answer is misspelled
	state[0]?.fact
	// @ts-expect-error: no such cause
	return error.cause === 'gone'
}
