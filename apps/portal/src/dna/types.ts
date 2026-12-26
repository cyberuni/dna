// What the portal asks DNA and what it gets back. The words are those of the commands (issue 100).

export type Id = string

export interface Ref {
	id: Id
	name: string
}

/** Who is acting (`--by`) and how to read (`--view`, `--only`, `--all`, `--history`). */
export interface Reading {
	view: string
	only?: string
	all?: boolean
	history?: boolean
}

export interface Acting {
	by: Id
	view: string
}

export interface Paging {
	limit?: number
	cursor?: string
	reverse?: boolean
}

export interface Page<T> {
	rows: T[]
	total: number
	/** How many rows come before this page. */
	from: number
	/** Cursor of the page after this one, when there is one. */
	next?: string
	/** Cursor of the page before this one, when there is one. */
	previous?: string
}

export type Ending = 'changed' | 'corrected' | 'removed'

export interface Fact {
	id: Id
	field: string
	value: string
	link?: Ref
	by: Ref
	at: string
	since?: string
	/** Set when the fact no longer holds. */
	ended?: { how: Ending; by: Ref; at: string; now?: string }
	derivedFrom?: Ref
	/** Why the fact needs another look, in words. */
	stale?: string
	erased?: boolean
}

export interface Summary extends Ref {
	/** The first facts, to tell two datums of one name apart. */
	about: string
	addedAt: string
	removed: boolean
	erased: boolean
	isList: boolean
}

export interface Datum extends Ref {
	isList: boolean
	aliases: string[]
	facts: Fact[]
	addedBy: Ref
	addedAt: string
	removed?: { id: Id; by: Ref; at: string }
	erased?: { by: Ref; at: string }
	derivedFrom?: Ref
	stale?: string
	/** How many datums and facts were worked out from this one. */
	derived: number
	links: Page<{ from: Summary; field: string }>
}

export interface SearchQuery extends Paging {
	words?: string
	stale?: boolean
	derivedFrom?: Id
}

export interface ListSummary extends Ref {
	count: number
}

export interface ListItem extends Summary {
	/** Place in the list, from 1. Missing for an item that is no longer on it. */
	place?: number
	sortValue?: string
	left?: { by: Ref; at: string }
}

export interface ShownList extends Ref {
	items: Page<ListItem>
	fields: string[]
}

export type Place = { first: true } | { last: true } | { before: Id } | { after: Id }

export interface ViewSummary {
	name: string
	madeBy: Ref
	/** Set when the view was removed. Removing the removal, by its id, brings it back. */
	removed?: { id: Id; by: Ref; at: string }
	includes: Ref[]
	excluded: { who: Ref; by: Ref; at: string }[]
}

export interface Step {
	seq: number
	at: string
	by: Ref
	did: string
	about: Ref
	field?: string
	value?: string
	was?: string
}

export interface LogQuery extends Paging {
	datum?: Id
	only?: string
	since?: string
}

export interface Backup {
	name: string
	at: string
	datums: number
	bytes: number
	/** A store that a restore replaced, and kept. */
	replaced: boolean
}

export interface StoreInfo {
	file: string
	bytes: number
	datums: number
	backups: Backup[]
	backupFolder: string
}

/** What erasing deletes and what it leaves. */
export interface ErasePlan {
	what: string
	deletes: string[]
	leaves: string[]
	done: boolean
}

/** What restoring loses. */
export interface RestorePlan {
	backup: Backup
	steps: number
	latest: Step[]
	comesBack: string[]
	done: boolean
}

export interface Service {
	running: boolean
	version: string
	wrong?: string
}
