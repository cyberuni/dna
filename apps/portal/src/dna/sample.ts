// Made-up data. No real person, project or address.

export interface RawFact {
	id: string
	field: string
	value: string
	link?: string
	by: string
	at: string
	since?: string
	ended?: { how: 'changed' | 'corrected' | 'removed'; by: string; at: string; now?: string }
	derivedFrom?: string
	erased?: boolean
}

export interface RawDatum {
	id: string
	name: string
	aliases: string[]
	facts: RawFact[]
	by: string
	at: string
	removed?: { id: string; by: string; at: string }
	erased?: { by: string; at: string }
	derivedFrom?: string
	/** Set for a list. */
	items?: string[]
	left?: { item: string; by: string; at: string }[]
}

export interface RawStep {
	seq: number
	at: string
	by: string
	did: string
	about: string
	field?: string
	value?: string
	was?: string
}

export interface RawView {
	name: string
	removed?: { id: string; by: string; at: string }
	by: string
	includes: string[]
	excluded: { who: string; by: string; at: string }[]
}

export interface State {
	datums: Map<string, RawDatum>
	views: RawView[]
	log: RawStep[]
	nextId: number
	nextSeq: number
}

export const emptyState = (): State => ({ datums: new Map(), views: [], log: [], nextId: 1, nextSeq: 1 })

/** `bulk` is the number of items of the long list. */
export function sampleState(bulk: number): State {
	const state = emptyState()
	const start = Date.UTC(2026, 0, 5, 9)
	let tick = 0
	const now = () => new Date(start + tick++ * 60_000).toISOString()

	const step = (by: string, did: string, about: string, more: Partial<RawStep> = {}) => {
		state.log.push({ seq: state.nextSeq++, at: now(), by, did, about, ...more })
		return state.log[state.log.length - 1] as RawStep
	}
	const add = (name: string, by: string, facts: [string, string][] = [], aliases: string[] = []) => {
		const id = `x/${state.nextId++}`
		const who = by || id
		const added = step(who, 'added', id, { value: name })
		const datum: RawDatum = { id, name, aliases, facts: [], by: who, at: added.at }
		state.datums.set(id, datum)
		for (const [field, value] of facts) fact(datum, field, value, who)
		return datum
	}
	const fact = (datum: RawDatum, field: string, value: string, by: string, derivedFrom?: string) => {
		const link = value.startsWith('@') ? value.slice(1) : undefined
		const shown = link ? (state.datums.get(link)?.name ?? link) : value
		const s = step(by, 'added', datum.id, { field, value: shown })
		const made: RawFact = { id: `x/${state.nextId++}`, field, value: shown, link, by, at: s.at, derivedFrom }
		datum.facts.push(made)
		return made
	}
	const change = (datum: RawDatum, field: string, value: string, by: string, how: 'changed' | 'corrected') => {
		const old = datum.facts.find((f) => f.field === field && !f.ended)
		if (!old) return
		const s = step(by, how, datum.id, { field, value, was: old.value })
		old.ended = { how, by, at: s.at, now: value }
		datum.facts.push({ id: `x/${state.nextId++}`, field, value, by, at: s.at })
	}

	const ada = add('Ada', '', [['kind', 'person']], ['ada'])
	const john = add('John', ada.id, [['kind', 'person']])
	const scout = add('Scout', ada.id, [['kind', 'agent']], ['scout'])
	const bob = add('Bob', ada.id, [['kind', 'person']])

	// The long list comes early, so the newest things are the ones a person made.
	const places = ['north', 'south', 'east', 'west']
	const seeds: RawDatum[] = []
	for (let i = 1; i <= bulk; i++) {
		const n = String(i).padStart(6, '0')
		const id = `x/${state.nextId++}`
		const at = now()
		const datum: RawDatum = {
			id,
			name: `Seed ${n}`,
			aliases: [],
			by: scout.id,
			at,
			facts: [{ id: `x/${state.nextId++}`, field: 'shelf', value: places[i % 4] as string, by: scout.id, at }],
		}
		state.datums.set(id, datum)
		state.log.push({ seq: state.nextSeq++, at, by: scout.id, did: 'added', about: id, value: datum.name })
		seeds.push(datum)
	}
	const catalog = add('Seed catalogue', scout.id)
	catalog.items = seeds.map((seed) => seed.id)
	catalog.left = []
	step(scout.id, 'put on', catalog.id, { value: `${seeds.length} items` })

	const ann = add(
		'Ann',
		ada.id,
		[
			['job', 'nurse'],
			['city', 'Rome'],
		],
		['ann'],
	)
	change(ann, 'job', 'head nurse', john.id, 'changed')
	fact(ann, 'likes', 'tea', ada.id)
	fact(ann, 'likes', 'long walks', scout.id)
	fact(ann, 'friend', `@${bob.id}`, ada.id)
	change(ann, 'city', 'Turin', ada.id, 'corrected')
	add('Ann', scout.id, [
		['kind', 'ship'],
		['port', 'Rome'],
	])
	fact(bob, 'note', 'Keeps bees behind the invented house on Nowhere Lane', bob.id)

	const trip = add('Trip to the lake', ada.id, [['hotel', 'Hilton Example']], ['trip'])
	fact(trip, 'summary', 'Fly at 10, stay at the Hilton Example', scout.id, trip.id)
	const plan = add('Spring was our best season', scout.id, [], [])
	plan.derivedFrom = trip.id
	change(trip, 'hotel', 'Ritz Sample', ada.id, 'changed')

	add('Water the plants', ada.id, [
		['assignee', `@${john.id}`],
		['status', 'open'],
	])
	add('Call the plumber', john.id, [
		['assignee', `@${ada.id}`],
		['status', 'open'],
	])

	const list = (name: string, items: RawDatum[]) => {
		const datum = add(name, ada.id)
		datum.items = []
		datum.left = []
		for (const item of items) {
			step(ada.id, 'put on', datum.id, { value: item.name })
			datum.items.push(item.id)
		}
		return datum
	}
	list(
		'Groceries',
		['Milk', 'Eggs', 'Apples', 'Coffee', 'Rice'].map((name) => add(name, ada.id)),
	)
	list('Someday', [add('Learn to sail', ada.id), add('Plant a fig tree', ada.id)])

	add('Idea: a shelf for tools', ada.id, [['text', 'Hooks on the wall beat a box.']])

	add('Look after the beehive', bob.id, [['status', 'open']])

	state.views = [
		{ name: 'main', by: ada.id, includes: [ada.id, john.id, scout.id], excluded: [] },
		{ name: 'family', by: ada.id, includes: [ada.id, john.id], excluded: [] },
		{ name: 'garden', by: bob.id, includes: [bob.id, john.id], excluded: [] },
		// Made by Ada, who is not in it: she reads it, and records nothing in it.
		{ name: 'scouting', by: ada.id, includes: [scout.id], excluded: [] },
	]
	return state
}
