// The only way the portal gets and changes data. One function for each command of DNA (issue 100).
// Today it holds sample data in memory. Later, each function asks DNA through the TypeScript client,
// and nothing outside this folder changes.

import { emptyState, type RawDatum, type RawFact, type RawStep, type State, sampleState } from './sample.ts'
import type {
	Acting,
	Backup,
	Datum,
	Ending,
	ErasePlan,
	Fact,
	Id,
	ListItem,
	ListSummary,
	LogQuery,
	Page,
	Paging,
	Place,
	Reading,
	Ref,
	RestorePlan,
	SearchQuery,
	Service,
	ShownList,
	Step,
	StoreInfo,
	Summary,
	ViewSummary,
} from './types.ts'

export type * from './types.ts'

export const BULK = 100_000
export const PAGE = 50

/** A command that DNA refused. The message says why and what to do. */
export class Refused extends Error {}

let state: State = emptyState()
let backups: { info: Backup; state: State }[] = []
let version = 0
const listeners = new Set<() => void>()
const sorted = new Map<string, Id[]>()

function changed() {
	version++
	sorted.clear()
	for (const listener of listeners) listener()
}

/** Like `log --follow`: tells the portal that something was recorded. */
export function follow(listener: () => void): () => void {
	listeners.add(listener)
	return () => listeners.delete(listener)
}

export const followed = () => version

/** Only for the draft and its tests: starts again with sample data, or with an empty store. */
export function loadSample(options: { bulk?: number; empty?: boolean } = {}) {
	state = options.empty ? emptyState() : sampleState(options.bulk ?? BULK)
	backups = []
	pending = undefined
	if (!options.empty) {
		keep('dna-2026-12-01.dna', false, '2026-12-01T08:00:00.000Z')
		// Something recorded after that backup, so a restore has something to lose.
		const by = state.views[0]?.includes[0] as Id
		makeDatum('Buy stamps', [{ field: 'status', value: 'open' }], [], { by, view: 'main' })
	}
	changed()
}

// The code of the terminal (Q57). DNA makes one for one action, and only the terminal shows it.
// It holds for 5 minutes, works once, and ends after 3 wrong tries. No answer to a page carries it.

const CODE_LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'
let pending: { action: string; what: string; code: string; until: number; tries: number } | undefined

/** Six letters, each as likely as any other: a number past the last whole round of letters is drawn again. */
function newCode() {
	const even = 256 - (256 % CODE_LETTERS.length)
	let code = ''
	while (code.length < 6) {
		const [n = even] = crypto.getRandomValues(new Uint8Array(1))
		if (n < even) code += CODE_LETTERS.charAt(n % CODE_LETTERS.length)
	}
	return code
}

function challenge(action: string, what: string) {
	if (pending?.action === action && Date.now() < pending.until) return
	pending = { action, what, code: newCode(), until: Date.now() + 5 * 60_000, tries: 3 }
}

function confirmed(action: string, code: string | undefined) {
	if (!pending || pending.action !== action || Date.now() >= pending.until)
		throw new Refused('That code no longer holds. Close this and start again.')
	if (code?.trim().toUpperCase() !== pending.code) {
		pending.tries--
		if (!pending.tries) pending = undefined
		throw new Refused(
			pending ? 'That is not the code. Nothing was changed.' : 'Three wrong codes. Close this and start again.',
		)
	}
	pending = undefined
}

/** Only for the draft, which has no terminal: a sample of what the terminal would print. */
export const draftTerminal = () =>
	pending &&
	`$ dna open --code\nTo ${pending.what}, type this in the portal: ${pending.code}\nIt works once, for 5 minutes.`

// Reading

const now = () => new Date().toISOString()

function raw(id: Id): RawDatum {
	const datum = state.datums.get(id)
	if (!datum) throw new Refused(`No datum has the id ${id}.`)
	return datum
}

const nameOf = (datum: RawDatum) => (datum.erased ? `erased (${datum.id})` : datum.name)
const ref = (id: Id): Ref => {
	const datum = state.datums.get(id)
	return { id, name: datum ? nameOf(datum) : id }
}

function view(name: string) {
	const found = state.views.find((v) => v.name === name && !v.removed)
	if (!found) throw new Refused(`No view is called ${name}.`)
	return found
}

/** Whose records count. `undefined` means anyone's. */
function counted(reading: Reading): Set<Id> | undefined {
	if (reading.all) return undefined
	if (reading.only) return new Set([resolve(reading.only)])
	return new Set(view(reading.view).includes)
}

const holding = (datum: RawDatum, who?: Set<Id>) => datum.facts.filter((f) => !f.ended && (!who || who.has(f.by)))

/** A datum is read when somebody who counts added it or said something about it. */
const visible = (datum: RawDatum, who?: Set<Id>) => !who || who.has(datum.by) || datum.facts.some((f) => who.has(f.by))

function summary(datum: RawDatum, who?: Set<Id>): Summary {
	return {
		id: datum.id,
		name: nameOf(datum),
		about: holding(datum, who)
			.slice(0, 3)
			.map((f) => `${f.field}: ${f.value}`)
			.join(', '),
		addedAt: datum.at,
		removed: !!datum.removed,
		erased: !!datum.erased,
		isList: !!datum.items,
	}
}

function page<T>(all: T[], paging: Paging): Page<T> {
	const limit = paging.limit ?? PAGE
	const rows = paging.reverse ? all.slice().reverse() : all
	const from = Math.max(0, Math.min(Number(paging.cursor ?? 0), Math.max(0, rows.length - 1)))
	return {
		rows: rows.slice(from, from + limit),
		total: rows.length,
		from,
		next: from + limit < rows.length ? String(from + limit) : undefined,
		previous: from > 0 ? String(Math.max(0, from - limit)) : undefined,
	}
}

/** A datum by its id, alias or name. An alias wins over a name, and an exact match over one that ignores case. */
function resolve(text: string): Id {
	const id = known(text)
	if (!id) throw new Refused(`Nothing is called ${text.trim()}.`)
	return id
}

/** Like `resolve`, and nothing when nobody is called that. Several that fit are refused. */
function known(text: string): Id | undefined {
	const wanted = text.trim()
	if (state.datums.has(wanted)) return wanted
	const lower = wanted.toLowerCase()
	const tries: ((d: RawDatum) => boolean)[] = [
		(d) => d.aliases.includes(wanted),
		(d) => d.aliases.some((a) => a.toLowerCase() === lower),
		(d) => d.name === wanted,
		(d) => d.name.toLowerCase() === lower,
	]
	const all = [...state.datums.values()].filter((d) => !d.removed && !d.erased)
	for (const fits of tries) {
		const found = all.filter(fits)
		if (found.length === 1) return (found[0] as RawDatum).id
		if (found.length > 1) {
			throw new Refused(
				`${found.length} are called ${wanted}: ${found.map((d) => `${d.name} (${d.id})`).join(', ')}. Choose one, or use its id.`,
			)
		}
	}
	return undefined
}

/** Why something worked out from `source` at `since` needs another look. */
function staleness(source: Id | undefined, since: string): string | undefined {
	const datum = source ? state.datums.get(source) : undefined
	if (!datum) return undefined
	const later = datum.facts.filter((f) => f.ended && f.ended.at > since && !f.derivedFrom)
	if (!later.length) return datum.erased ? `${datum.id} was erased` : undefined
	return later
		.map((f) =>
			f.ended?.now === undefined
				? `${f.field} was ${f.value}, now removed`
				: `${f.field} was ${f.value}, now ${f.ended.now}`,
		)
		.join('; ')
}

function shownFact(f: RawFact): Fact {
	return {
		id: f.id,
		field: f.field,
		value: f.value,
		link: f.link ? ref(f.link) : undefined,
		by: ref(f.by),
		at: f.at,
		since: f.since,
		ended: f.ended && { ...f.ended, by: ref(f.ended.by) },
		derivedFrom: f.derivedFrom ? ref(f.derivedFrom) : undefined,
		stale: f.ended ? undefined : staleness(f.derivedFrom, f.at),
		erased: f.erased,
	}
}

/** `datum`: the newest things and notes. */
export async function datum(reading: Reading, paging: Paging = {}): Promise<Page<Summary>> {
	const who = counted(reading)
	const all = [...state.datums.values()]
		.reverse()
		.filter((d) => !d.items && visible(d, who) && (reading.history || (!d.removed && !d.erased)))
	const shown = page(all, paging)
	return { ...shown, rows: shown.rows.map((d) => summary(d, who)) }
}

/** `datum search [words] [field=value ...] [--stale] [--derived-from]`. Names first, then the newest. */
export async function datumSearch(query: SearchQuery, reading: Reading): Promise<Page<Summary>> {
	const who = counted(reading)
	const terms = (query.words ?? '').trim().split(/\s+/).filter(Boolean)
	const words: string[] = []
	const fields: [string, string][] = []
	for (const term of terms) {
		const at = term.indexOf('=')
		if (at > 0) fields.push([term.slice(0, at).toLowerCase(), term.slice(at + 1).toLowerCase()])
		else words.push(term.toLowerCase())
	}
	const wantedLinks = new Map(fields.filter(([, v]) => v.startsWith('@')).map(([, v]) => [v, resolve(v.slice(1))]))
	const byName: RawDatum[] = []
	const byFact: RawDatum[] = []
	const all = [...state.datums.values()]
	for (let i = all.length - 1; i >= 0; i--) {
		const d = all[i] as RawDatum
		if (d.erased || (d.removed && !reading.history) || !visible(d, who)) continue
		if (
			query.derivedFrom &&
			d.derivedFrom !== query.derivedFrom &&
			!d.facts.some((f) => !f.ended && f.derivedFrom === query.derivedFrom)
		)
			continue
		if (query.stale && !staleness(d.derivedFrom, d.at) && !holding(d, who).some((f) => staleness(f.derivedFrom, f.at)))
			continue
		const facts = d.facts.filter((f) => (reading.history || !f.ended) && (!who || who.has(f.by)))
		const matchesField = ([field, value]: [string, string]) =>
			facts.some(
				(f) =>
					f.field.toLowerCase() === field &&
					(value.startsWith('@') ? f.link === wantedLinks.get(value) : f.value.toLowerCase() === value),
			)
		if (!fields.every(matchesField)) continue
		const names = [d.name, ...d.aliases].join('\n').toLowerCase()
		if (words.every((w) => names.includes(w))) byName.push(d)
		else {
			const text = `${names}\n${facts.map((f) => f.value).join('\n')}`.toLowerCase()
			if (words.every((w) => text.includes(w))) byFact.push(d)
		}
	}
	const shown = page(byName.concat(byFact), query)
	return { ...shown, rows: shown.rows.map((d) => summary(d, who)) }
}

/** `datum show <datum>`. */
export async function datumShow(text: string, reading: Reading, links: Paging = {}): Promise<Datum> {
	const who = counted(reading)
	const d = raw(resolve(text))
	const linking: { from: RawDatum; field: string }[] = []
	let derived = 0
	for (const other of state.datums.values()) {
		if (other.removed || other.erased) continue
		if (other.derivedFrom === d.id) derived++
		for (const f of other.facts) {
			if (f.ended || (who && !who.has(f.by))) continue
			if (f.link === d.id) linking.push({ from: other, field: f.field })
			if (f.derivedFrom === d.id) derived++
		}
		if (other.items?.includes(d.id)) linking.push({ from: other, field: 'on list' })
	}
	const shown = page(linking, links)
	return {
		id: d.id,
		name: nameOf(d),
		isList: !!d.items,
		aliases: d.aliases,
		facts: d.facts.filter((f) => (reading.history || !f.ended) && (!who || who.has(f.by))).map(shownFact),
		addedBy: ref(d.by),
		addedAt: d.at,
		removed: d.removed && { id: d.removed.id, by: ref(d.removed.by), at: d.removed.at },
		erased: d.erased && { by: ref(d.erased.by), at: d.erased.at },
		derivedFrom: d.derivedFrom ? ref(d.derivedFrom) : undefined,
		stale: staleness(d.derivedFrom, d.at),
		derived,
		links: { ...shown, rows: shown.rows.map((l) => ({ from: summary(l.from, who), field: l.field })) },
	}
}

/** `fact show <datum> [field]`: what holds, and with `--history` what became of the rest. */
export async function factShow(text: string, field: string | undefined, reading: Reading): Promise<Fact[]> {
	const shown = await datumShow(text, reading)
	return shown.facts.filter((f) => !field || f.field === field)
}

// Changing

/** A view that does not include somebody can be read by them, and nothing can be recorded in it by them. */
function mayRecord(acting: Acting) {
	if (!view(acting.view).includes.includes(acting.by)) {
		throw new Refused(`${acting.view} does not include you, so you cannot record in it. Include yourself first.`)
	}
}

function record(by: Id, did: string, about: Id, more: Partial<RawStep> = {}) {
	state.log.push({ seq: state.nextSeq++, at: now(), by, did, about, ...more })
}

/** Datums are replaced and never edited in place, so a backup keeps what it had. */
function put(id: Id, change: Partial<RawDatum>) {
	state.datums.set(id, { ...raw(id), ...change })
}

const nextId = () => `x/${state.nextId++}`

function meaning(value: string): { value: string; link?: Id } {
	if (value.startsWith('@@')) return { value: value.slice(1) }
	if (!value.startsWith('@')) return { value }
	const link = resolve(value.slice(1))
	return { value: raw(link).name, link }
}

export interface NewFact {
	field: string
	value: string
}

function checked(facts: NewFact[]) {
	return facts.map(({ field, value }) => {
		if (!field.trim()) throw new Refused('A fact needs a field, such as city.')
		if (field.trim().toLowerCase() === 'name') throw new Refused('A datum has one name. Change it instead.')
		if (!value.trim()) throw new Refused(`The fact ${field} needs a value.`)
		return { field: field.trim(), ...meaning(value.trim()) }
	})
}

function makeDatum(
	name: string,
	facts: ReturnType<typeof checked>,
	aliases: string[],
	acting: Acting,
	derivedFrom?: Id,
): Id {
	const id = nextId()
	record(acting.by, 'added', id, { value: name })
	const at = now()
	const made: RawFact[] = facts.map((f) => {
		record(acting.by, 'added', id, { field: f.field, value: f.value })
		return { id: nextId(), ...f, by: acting.by, at }
	})
	state.datums.set(id, { id, name, aliases, facts: made, by: acting.by, at, derivedFrom })
	return id
}

function freeAlias(alias: string) {
	const lower = alias.toLowerCase()
	const taken = [...state.datums.values()].find((d) => d.aliases.some((a) => a.toLowerCase() === lower))
	if (taken) throw new Refused(`The alias ${alias} already leads to ${taken.name} (${taken.id}).`)
}

/** `datum add <name> [field=value ...] [--alias] [--derived-from]`. All or nothing. */
export async function datumAdd(
	input: { name: string; facts?: NewFact[]; alias?: string; derivedFrom?: string },
	acting: Acting,
): Promise<Ref> {
	mayRecord(acting)
	const name = input.name.trim()
	if (!name) throw new Refused('A name is needed.')
	const facts = checked(input.facts ?? [])
	const alias = input.alias?.trim()
	if (alias) freeAlias(alias)
	const source = input.derivedFrom ? resolve(input.derivedFrom) : undefined
	const id = makeDatum(name, facts, alias ? [alias] : [], acting, source)
	changed()
	return ref(id)
}

/**
 * `datum remove <datum>`: no longer turns up. Everything stays recorded. Removing the removal, by its id,
 * brings the datum back.
 */
export async function datumRemove(target: Id, acting: Acting) {
	mayRecord(acting)
	const removed = [...state.datums.values()].find((d) => d.removed?.id === target)
	const id = removed?.id ?? target
	put(id, { removed: removed ? undefined : { id: nextId(), by: acting.by, at: now() } })
	record(acting.by, removed ? 'brought back' : 'removed', id, { value: raw(id).name })
	changed()
}

/** `datum erase <datum> [--field] --yes`. Without `yes` it deletes nothing and says what it would delete. */
export async function datumErase(
	id: Id,
	options: { field?: string; fact?: Id; yes?: boolean; code?: string },
	acting: Acting,
): Promise<ErasePlan> {
	const d = raw(id)
	const part = options.field !== undefined || options.fact !== undefined
	const hit = (f: RawFact) => !part || f.field === options.field || f.id === options.fact
	const facts = d.facts.filter((f) => hit(f) && !f.erased)
	const deletes = [
		...(part ? [] : [`The name ${d.name}`, ...d.aliases.map((a) => `The alias ${a}`)]),
		...facts.map((f) => `${f.field}: ${f.value}${f.ended ? ` (${f.ended.how})` : ''}`),
	]
	const others = facts.filter((f) => f.by !== acting.by).length
	const leaves = [
		'That it was there, under its id, marked as erased.',
		...(others ? [`${others} of these facts were recorded by others. DNA may refuse to erase those.`] : []),
		...(backups.length
			? [`Copies keep it: ${backups.map((b) => b.info.name).join(', ')}. Restoring one brings it back.`]
			: []),
		'DNA cannot find it in other texts.',
	]
	const what = part ? `${options.field ?? facts[0]?.field} of ${d.name}` : d.name
	// A whole thing needs the code of the terminal. One fact does not.
	mayRecord(acting)
	const action = `erase ${id}`
	if (!options.yes) {
		if (!part) challenge(action, `erase ${d.name} for good`)
		return { what, deletes, leaves, done: false }
	}
	if (!part) confirmed(action, options.code)

	const gone = new Set(facts.map((f) => f.id))
	const texts = new Set(facts.map((f) => f.value))
	const at = now()
	put(id, {
		facts: d.facts.map((f) =>
			gone.has(f.id)
				? {
						...f,
						value: 'erased',
						link: undefined,
						erased: true,
						ended: f.ended ? { ...f.ended, now: undefined } : { how: 'removed', by: acting.by, at },
					}
				: f,
		),
		...(part ? {} : { name: '', aliases: [], erased: { by: acting.by, at } }),
	})
	state.log = state.log.map((s) => {
		const mine =
			s.about === id && (!part || (s.field !== undefined && (texts.has(s.value ?? '') || texts.has(s.was ?? ''))))
		const named = !part && s.value === d.name && (s.did === 'put on' || s.did === 'took off' || s.did === 'moved')
		return mine || named ? { ...s, value: undefined, was: undefined } : s
	})
	record(acting.by, 'erased', id, part ? { field: options.field ?? facts[0]?.field } : {})
	changed()
	return { what, deletes, leaves, done: true }
}

function findFact(factId: Id): { owner: RawDatum; fact: RawFact } {
	for (const owner of state.datums.values()) {
		const fact = owner.facts.find((f) => f.id === factId)
		if (fact) return { owner, fact }
	}
	throw new Refused(`No fact has the id ${factId}.`)
}

/** `fact add <datum> field=value ... [--since] [--derived-from]`: one more value. */
export async function factAdd(id: Id, input: NewFact & { since?: string; derivedFrom?: string }, acting: Acting) {
	mayRecord(acting)
	const [fact] = checked([input]) as [ReturnType<typeof checked>[number]]
	const derivedFrom = input.derivedFrom ? resolve(input.derivedFrom) : undefined
	put(id, {
		facts: [
			...raw(id).facts,
			{ id: nextId(), ...fact, by: acting.by, at: now(), since: input.since || undefined, derivedFrom },
		],
	})
	record(acting.by, 'added', id, { field: fact.field, value: fact.value })
	changed()
}

function replace(factId: Id, how: Ending, value: string | undefined, since: string | undefined, acting: Acting) {
	const { owner, fact } = findFact(factId)
	if (fact.ended) throw new Refused(`${fact.field}: ${fact.value} no longer holds.`)
	const next =
		value === undefined ? undefined : (checked([{ field: fact.field, value }])[0] as ReturnType<typeof checked>[number])
	const at = now()
	const facts = owner.facts.map((f) =>
		f.id === factId ? { ...f, ended: { how, by: acting.by, at, now: next?.value } } : f,
	)
	if (next)
		facts.push({ id: nextId(), ...next, by: acting.by, at, since: since || undefined, derivedFrom: fact.derivedFrom })
	put(owner.id, { facts })
	record(acting.by, how, owner.id, { field: fact.field, value: next?.value, was: fact.value })
	changed()
}

/** `fact change <fact> <value> [--since]`: a new value from now on, or from a date. A name is changed as a fact. */
export async function factChange(
	target: Id | { datum: Id; field: 'name' },
	value: string,
	acting: Acting,
	since?: string,
) {
	mayRecord(acting)
	if (typeof target === 'string') return replace(target, 'changed', value, since, acting)
	const name = value.trim()
	if (!name) throw new Refused('A name is needed.')
	const was = raw(target.datum).name
	put(target.datum, { name })
	record(acting.by, 'changed', target.datum, { field: 'name', value: name, was })
	changed()
}

/** `fact correct <fact> <value> [--since]`: the old value was never right. */
export async function factCorrect(factId: Id, value: string, acting: Acting, since?: string) {
	mayRecord(acting)
	replace(factId, 'corrected', value, since, acting)
}

/** `fact remove <fact>`: no longer holds. Nothing takes its place. */
export async function factRemove(factId: Id, acting: Acting) {
	mayRecord(acting)
	replace(factId, 'removed', undefined, undefined, acting)
}

// Aliases

/** `alias add <datum> <alias>`. An alias leads to one datum. */
export async function aliasAdd(id: Id, alias: string, acting: Acting) {
	mayRecord(acting)
	const next = alias.trim()
	if (!next) throw new Refused('An alias needs some text.')
	freeAlias(next)
	put(id, { aliases: [...raw(id).aliases, next] })
	record(acting.by, 'added', id, { field: 'alias', value: next })
	changed()
}

function aliasOwner(alias: string): RawDatum {
	const owner = [...state.datums.values()].find((d) => d.aliases.includes(alias))
	if (!owner) throw new Refused(`No datum has the alias ${alias}.`)
	return owner
}

/** `alias change <old> <new>`. */
export async function aliasChange(old: string, next: string, acting: Acting) {
	mayRecord(acting)
	const alias = next.trim()
	const owner = aliasOwner(old)
	if (!alias) throw new Refused('An alias needs some text.')
	if (alias.toLowerCase() !== old.toLowerCase()) freeAlias(alias)
	put(owner.id, { aliases: owner.aliases.map((a) => (a === old ? alias : a)) })
	record(acting.by, 'changed', owner.id, { field: 'alias', value: alias, was: old })
	changed()
}

/** `alias remove <alias>`. */
export async function aliasRemove(alias: string, acting: Acting) {
	mayRecord(acting)
	const owner = aliasOwner(alias)
	put(owner.id, { aliases: owner.aliases.filter((a) => a !== alias) })
	record(acting.by, 'removed', owner.id, { field: 'alias', was: alias })
	changed()
}

// Lists

const listRaw = (id: Id) => {
	const d = raw(id)
	if (!d.items) throw new Refused(`${d.name} is not a list.`)
	return d as RawDatum & { items: Id[] }
}

/** `list`: all lists. */
export async function list(reading: Reading): Promise<ListSummary[]> {
	const who = counted(reading)
	return [...state.datums.values()]
		.filter((d) => d.items && !d.removed && !d.erased && visible(d, who))
		.map((d) => ({ id: d.id, name: nameOf(d), count: d.items?.length ?? 0 }))
}

/** `list add <name>`. */
export async function listAdd(name: string, acting: Acting): Promise<Ref> {
	mayRecord(acting)
	if (!name.trim()) throw new Refused('A list needs a name.')
	const id = makeDatum(name.trim(), [], [], acting)
	put(id, { items: [], left: [] })
	changed()
	return ref(id)
}

/** `list remove <list>`: the list itself. Its items stay. */
export async function listRemove(id: Id, acting: Acting) {
	mayRecord(acting)
	listRaw(id)
	await datumRemove(id, acting)
}

/** `list show <list> [--sort <field>]`: in the order added, unless somebody placed them. */
export async function listShow(id: Id, options: Paging & { sort?: string }, reading: Reading): Promise<ShownList> {
	const l = listRaw(id)
	const who = counted(reading)
	const sort = options.sort
	const sortValue = (d: RawDatum) =>
		sort === 'name'
			? nameOf(d)
			: (d.facts.find((f) => !f.ended && f.field === sort && (!who || who.has(f.by)))?.value ?? '')
	const key = `${id} ${sort} ${reading.view} ${reading.only} ${reading.all}`
	let ids = sorted.get(key)
	if (!ids) {
		ids = l.items.filter((item) => {
			const d = raw(item)
			return !d.removed && visible(d, who)
		})
		if (sort) {
			const keys = new Map(ids.map((item) => [item, sortValue(raw(item))]))
			const compare = new Intl.Collator('en', { numeric: true }).compare
			// Items without the field come last.
			ids.sort((a, b) => {
				const x = keys.get(a) as string
				const y = keys.get(b) as string
				return x && y ? compare(x, y) : x ? -1 : y ? 1 : 0
			})
		}
		sorted.set(key, ids)
	}
	const shown = page(ids, options)
	const places = sort ? new Map(l.items.map((item, i) => [item, i + 1])) : undefined
	const from = shown.previous === undefined ? 0 : Number(options.cursor)
	const rows: ListItem[] = shown.rows.map((item, i) => {
		const d = raw(item)
		const inOrder = options.reverse ? ids.length - from - i : from + i + 1
		return {
			...summary(d, who),
			place: places ? places.get(item) : inOrder,
			sortValue: sort && sort !== 'name' ? sortValue(d) : undefined,
		}
	})
	if (reading.history && shown.next === undefined) {
		for (const gone of l.left ?? []) {
			rows.push({ ...summary(raw(gone.item), who), left: { by: ref(gone.by), at: gone.at } })
		}
	}
	const fields = new Set<string>()
	// The fields of the first items are enough to offer as ways to sort.
	for (const item of l.items.slice(0, 200)) for (const f of raw(item).facts) if (!f.ended) fields.add(f.field)
	return { id, name: nameOf(l), items: { ...shown, rows }, fields: ['name', ...fields] }
}

function placed(items: Id[], moving: Id[], place: Place | undefined): Id[] {
	const rest = items.filter((i) => !moving.includes(i))
	if (!place || 'last' in place) return [...rest, ...moving]
	if ('first' in place) return [...moving, ...rest]
	const other = 'before' in place ? place.before : place.after
	const at = rest.indexOf(other)
	if (at < 0) throw new Refused(`${ref(other).name} is not on the list.`)
	rest.splice('before' in place ? at : at + 1, 0, ...moving)
	return rest
}

/**
 * `list change <list> --add --remove [--before, --after, --first, --last]`. `add` takes ids, aliases or names.
 * A name that nobody has makes a new item, and the answer says so.
 */
export async function listChange(
	id: Id,
	change: { add?: string[]; remove?: Id[]; place?: Place },
	acting: Acting,
): Promise<{ made: Ref[] }> {
	mayRecord(acting)
	const l = listRaw(id)
	const remove = change.remove ?? []
	// Find every item before making any, so all of the command is kept, or none.
	const found = (change.add ?? []).map((text) => {
		const item = known(text)
		if (item === id) throw new Refused('A list cannot be on itself.')
		if (item && l.items.includes(item)) throw new Refused(`${ref(item).name} is already on ${l.name}.`)
		return { item, name: text.trim() }
	})
	const made: Ref[] = []
	const add = found.map(({ item, name }) => {
		if (item) return item
		if (!name) throw new Refused('A name is needed.')
		const next = makeDatum(name, [], [], acting)
		made.push(ref(next))
		return next
	})
	const kept = l.items.filter((i) => !remove.includes(i))
	const items = add.length ? placed(kept, add, change.place) : kept
	const at = now()
	put(id, {
		items,
		left: [
			...(l.left ?? []).filter((g) => !add.includes(g.item)),
			...remove.map((item) => ({ item, by: acting.by, at })),
		],
	})
	for (const item of add) record(acting.by, 'put on', id, { value: ref(item).name })
	for (const item of remove) record(acting.by, 'took off', id, { was: ref(item).name })
	changed()
	return { made }
}

/** `list move <item> --from --to`, or `--in <list>` with a place. */
export async function listMove(item: Id, move: { from: Id; to: Id } | { in: Id; place: Place }, acting: Acting) {
	mayRecord(acting)
	if ('in' in move) {
		const l = listRaw(move.in)
		put(move.in, { items: placed(l.items, [item], move.place) })
		record(acting.by, 'moved', move.in, { value: ref(item).name })
		changed()
		return
	}
	if (move.from === move.to) throw new Refused('It is on that list already.')
	if (listRaw(move.to).items.includes(item)) throw new Refused(`${ref(item).name} is already on ${ref(move.to).name}.`)
	await listChange(move.from, { remove: [item] }, acting)
	await listChange(move.to, { add: [item] }, acting)
}

// Views

/**
 * `view list`: each view, who made it and whom it includes, and with `--history` whom it used to, and the views
 * that were removed. With `by`, only those that this one made or that include them.
 */
export async function viewList(by?: Id, history = false): Promise<ViewSummary[]> {
	return state.views
		.filter((v) => (history || !v.removed) && (!by || v.by === by || v.includes.includes(by)))
		.map((v) => ({
			name: v.name,
			madeBy: ref(v.by),
			removed: v.removed && { id: v.removed.id, by: ref(v.removed.by), at: v.removed.at },
			includes: v.includes.map(ref),
			excluded: v.excluded.map((e) => ({ who: ref(e.who), by: ref(e.by), at: e.at })),
		}))
}

/** `view show <view>`. */
export async function viewShow(name: string): Promise<ViewSummary> {
	view(name)
	return (await viewList()).find((v) => v.name === name) as ViewSummary
}

/** Who made a view may change it, also when it does not include them. */
function mayChange(name: string, acting: Acting) {
	const v = view(name)
	if (v.by !== acting.by && !v.includes.includes(acting.by)) {
		throw new Refused(`You did not make ${name} and it does not include you, so you cannot change it.`)
	}
}

/**
 * `view add <name> [--include]`. Without `include` it starts from the view in use. With no view in use, it
 * includes who makes it.
 */
export async function viewAdd(name: string, include: Id[], acting: Acting) {
	const next = name.trim()
	if (!next) throw new Refused('A view needs a name.')
	if (state.views.some((v) => v.name === next && !v.removed)) throw new Refused(`A view is already called ${next}.`)
	if (!include.length && acting.view) mayRecord(acting)
	const includes = include.length ? include : acting.view ? [...view(acting.view).includes] : [acting.by]
	state.views = [...state.views, { name: next, by: acting.by, includes, excluded: [] }]
	record(acting.by, 'added view', acting.by, { value: next })
	changed()
}

/** `view change <view> --include --exclude`. All of it is kept, or none. */
export async function viewChange(name: string, change: { include?: Id[]; exclude?: Id[] }, acting: Acting) {
	mayChange(name, acting)
	const v = view(name)
	const include = change.include ?? []
	const exclude = change.exclude ?? []
	const includes = [...new Set([...v.includes, ...include])].filter((id) => !exclude.includes(id))
	if (!includes.length) throw new Refused('The last one cannot be excluded.')
	const at = now()
	const excluded = [
		...v.excluded.filter((e) => !include.includes(e.who)),
		...exclude.map((who) => ({ who, by: acting.by, at })),
	]
	state.views = state.views.map((o) => (o.name === name ? { ...o, includes, excluded } : o))
	for (const who of include) record(acting.by, 'included', who, { value: name })
	for (const who of exclude) record(acting.by, 'excluded', who, { was: name })
	changed()
}

/**
 * `view remove <view>`: no longer listed and not to be used. All that was recorded stays. Removing the removal,
 * by its id, brings the view back.
 */
export async function viewRemove(target: string, acting: Acting) {
	const removed = state.views.find((v) => v.removed?.id === target)
	const name = removed?.name ?? target
	if (removed) {
		if (removed.by !== acting.by && !removed.includes.includes(acting.by)) {
			throw new Refused(`You did not make ${name} and it does not include you, so you cannot bring it back.`)
		}
		if (state.views.some((v) => v.name === name && !v.removed)) throw new Refused(`A view is already called ${name}.`)
	} else {
		mayChange(name, acting)
		if (state.views.filter((v) => !v.removed).length === 1) throw new Refused('The only view cannot be removed.')
	}
	const removal = removed ? undefined : { id: nextId(), by: acting.by, at: now() }
	const found = removed ?? view(name)
	state.views = state.views.map((v) => (v === found ? { ...v, removed: removal } : v))
	record(acting.by, removed ? 'brought back view' : 'removed view', acting.by, { value: name })
	changed()
}

// Log

const shownStep = (s: RawStep): Step => ({ ...s, by: ref(s.by), about: ref(s.about) })

/** `log [datum] [--only] [--since]`: steps, newest first. */
export async function log(query: LogQuery = {}): Promise<Page<Step>> {
	const only = query.only ? resolve(query.only) : undefined
	const datumId = query.datum
	let steps = state.log
	if (only || datumId || query.since) {
		steps = steps.filter(
			(s) => (!only || s.by === only) && (!datumId || s.about === datumId) && (!query.since || s.at >= query.since),
		)
	}
	const shown = page(steps.slice().reverse(), query)
	return { ...shown, rows: shown.rows.map(shownStep) }
}

/** `init --by <you>`: makes you and the first view, `main`. */
export async function init(you: string): Promise<Ref> {
	if (state.views.length) throw new Refused('This store already has a view.')
	const name = you.trim()
	if (!name) throw new Refused('Say who you are.')
	const id = `x/${state.nextId++}`
	const at = now()
	state.datums.set(id, { id, name, aliases: [], facts: [], by: id, at })
	record(id, 'added', id, { value: name })
	state.views = [{ name: 'main', by: id, includes: [id], excluded: [] }]
	changed()
	return ref(id)
}

// Store

const FILE = '~/.local/share/dna/store.dna'
const FOLDER = '~/.local/share/dna/backups'

/** A rough size, for the sample only. */
const size = (s: State) => s.datums.size * 620 + s.log.length * 90

const copy = (s: State): State => ({ ...s, datums: new Map(s.datums), views: s.views.slice(), log: s.log.slice() })

function keep(name: string, replaced: boolean, at = now()): Backup {
	const info = { name, at, datums: state.datums.size, bytes: size(state), replaced }
	backups = [{ info, state: copy(state) }, ...backups]
	return info
}

function freeName(stem: string) {
	let name = `${stem}.dna`
	for (let i = 2; backups.some((b) => b.info.name === name); i++) name = `${stem}-${i}.dna`
	return name
}

/** `store show`. */
export async function storeShow(): Promise<StoreInfo> {
	return {
		file: FILE,
		bytes: size(state),
		datums: state.datums.size,
		backups: backups.map((b) => b.info),
		backupFolder: FOLDER,
	}
}

/** `store check`. */
export async function storeCheck(): Promise<{ whole: boolean; says: string }> {
	return { whole: true, says: 'The store is whole.' }
}

/** `store backup`. The portal names no file: DNA picks one in its own folder. */
export async function storeBackup(): Promise<Backup> {
	const made = keep(freeName(`dna-${now().slice(0, 10)}`), false)
	changed()
	return made
}

/** `store restore <file> --yes`. Without `yes` it says what would be lost and changes nothing. */
export async function storeRestore(name: string, yes: boolean, code?: string): Promise<RestorePlan> {
	const backup = backups.find((b) => b.info.name === name)
	if (!backup) throw new Refused(`No backup is called ${name}.`)
	const last = backup.state.nextSeq
	const since = state.log.filter((s) => s.seq >= last)
	const comesBack = [...state.datums.values()].flatMap((d) => {
		const then = backup.state.datums.get(d.id)
		if (!then) return []
		if (d.erased && !then.erased) return [`${then.name} (${d.id}), which was erased since`]
		const erased = d.facts.filter((f) => f.erased && then.facts.some((t) => t.id === f.id && !t.erased))
		return erased.length ? [`${erased.length} erased facts of ${d.name} (${d.id})`] : []
	})
	const plan = {
		backup: backup.info,
		steps: since.length,
		latest: since.slice(-10).reverse().map(shownStep),
		comesBack,
	}
	if (!yes) {
		challenge(`restore ${name}`, `restore ${name}`)
		return { ...plan, done: false }
	}
	confirmed(`restore ${name}`, code)
	keep(freeName(`replaced-${now().slice(0, 10)}`), true)
	state = copy(backup.state)
	changed()
	return { ...plan, done: true }
}

/** `service`: whether it runs, its version, and what is wrong. */
export async function service(): Promise<Service> {
	return { running: true, version: '0.2.0 (sample)' }
}
