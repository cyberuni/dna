/** The identity of a datum, such as `7f3k9m2q/1042`, or a word of the starting vocabulary, such as `subject`. */
export type Id = string
/** What a datum says. `null` is no content. */
export type Content = string | number | boolean | null

/** Which part of a long list to give. */
export interface Part {
	/** `first`, `last` to read back from the end, or the `next` of the part before. */
	from?: 'first' | 'last' | (string & {})
	/** 100 by default. */
	most?: number
}

/** The instance in use, and the settings of a question. */
export interface Asked {
	/** The name or the identity of an instance. */
	instance?: string
	/** Only what was recorded by then: a time, or a point from an earlier answer. */
	recorded_by?: string
	/** What held in the world then: a date, or a point on a timeline, such as a chapter. */
	at?: string
	/** The scopes to read. `null` stands for the facts that belong to none, which is the default. */
	scopes?: (Id | null)[]
	/** Whose datums count. The instance decides by default. */
	voices?: 'every' | Id[]
}

export interface NewDatum {
	/** A name inside this capture. Others refer to it as `#key`. */
	key?: string
	content?: Content
	/** Role to one datum or several. */
	connects?: Record<string, Id | Id[]>
}

interface Why {
	/** Where it comes from. */
	from?: Id
	/** What led to it. */
	why?: Id
}

export type Way = { role: Id } | { field: Id } | { pair: [Id, Id] }

/** Each request, by what it does. */
export interface Requests {
	about: {}
	instances: {}
	'set-up': {
		name: string
		by?: string
		voices: string[]
		reads?: Record<Id, 'current' | 'every' | 'sum'>
		edits?: Record<Id, 'happened' | 'recorded wrongly'>
		may_drop?: Id[]
		may_erase?: string[]
	}
	capture: { datums: NewDatum[]; by: Id } & Why
	post: { thread: Id; text: string; by: string; direction?: boolean; answers?: Id; claimed_in?: Id } & Why
	edit: {
		fact: Id
		content?: Content
		value?: Id
		meaning?: 'happened' | 'recorded wrongly'
		starts?: string
		instance?: string
		by: Id
	} & Why
	get: { ids: Id[]; instance?: string }
	state: { thing: Id; field?: Id; asked?: Asked }
	members: { set: Id; fields?: Id[]; part?: Part; asked?: Asked }
	timeline: { scope: Id; asked?: Asked }
	threads: { most?: number; asked?: Asked }
	handle: { handle: string; asked?: Asked }
	connecting: { connects: { to: Id; role?: Id }[]; corrected_too?: boolean; part?: Part; asked?: Asked }
	steps: { from: Id; ways: Way[]; steps?: number; most?: number; asked?: Asked }
	recent: { before?: Id | 'beginning'; most?: number; within?: number; instance?: string }
	changes: { after?: Id | 'beginning' | 'now'; most?: number; within?: number; instance?: string }
	erase: {
		datums: Id[]
		/** The facts about the datums in these fields go too, in every version. `text` for the words of a message. */
		fields?: Id[]
		by: Id
		why?: Id
		instance?: string
	}
	drop: { by: Id; instance?: string }
	/** `place` is the full path of the file to make. */
	copy: { place: string; by: Id; why?: Id }
}

export interface Recording {
	id: Id
	at: string
	by: Id
	from: Id | null
	why: Id | null
}

export interface Datum {
	id: Id
	content: Content
	/** Role to the datums it connects. */
	connects: Record<string, Id[]>
	/** Why it has no content any more. */
	gone?: 'erased' | 'dropped'
}

export interface Fact extends Datum {
	recording: Recording
	/** What it is from, or its author. A replacement has that of the fact it replaced, unless it says its own. */
	source: Id
	/** Its cause was corrected later. */
	in_doubt: boolean
}

export interface FieldState {
	field: Id
	scope: Id | null
	/** What holds. Absent when the field is read as a sum. */
	facts?: Fact[]
	/** The field is to have one value, and several hold. */
	disagree?: boolean
	total?: number
	/** Facts in the total whose cause was corrected later. */
	total_in_doubt_because_of?: Id[]
	no_total_because_of?: Id[]
	rule_unusable: boolean
	unplaced: Id[]
	history_dropped: boolean
}

export interface Member extends Datum {
	membership: Id
	recording: Recording | null
	/** Such as `direction`, for a message that agents are to act on. */
	types: Id[]
	/** The fields that were asked for. */
	state?: FieldState[]
}

/** Given when a part was asked for. */
interface Further {
	more?: boolean
	next?: string | null
}

export interface Match extends Datum {
	roles: Id[]
	corrected: boolean
	corrected_by: Id[]
	recording: Recording | null
}

export interface Change {
	kind: 'captured' | 'erased' | 'dropped'
	point: Id
	recording: Recording
	gone: Id[]
	/** How many datums the change has. */
	count: number
	datums: Datum[]
}

interface Named {
	/** Short names of the datums that the answer mentions. */
	names: Record<Id, string>
}

/** What each request is answered with. */
export interface Answers {
	about: { store: string; last: Recording | null; runner: Id | null } & Named
	instances: { instances: { id: Id; name: string | null; voices: Id[] }[] } & Named
	'set-up': { instance: Id; by: Id; point: Id }
	capture: { ids: Id[]; keys: Record<string, Id>; point: Id; at: string }
	post: { message: Id; by: Id; point: Id; at: string }
	edit: { fact: Id; point: Id }
	get: {
		datums: (Datum & { recording: Recording | null; connected_as: Id[]; erasure: 'pending' | 'finished' | null })[]
	} & Named
	state: { state: FieldState[] } & Named
	members: { sets: ({ scope: Id | null; members: Member[] } & Further)[] } & Named
	/** `null` when the scope uses ordinary dates. */
	timeline: { points: Id[] | null } & Named
	threads: {
		answers: { scope: Id | null; threads: { id: Id; membership: Id; recording: Recording }[]; more: boolean }[]
	} & Named
	handle: { datums: Id[] } & Named
	connecting: { answers: ({ scope: Id | null; datums: Match[]; history_dropped: boolean } & Further)[] } & Named
	steps: {
		answers: {
			scope: Id | null
			/** Each datum once, the nearest first, with the way that led to it. */
			reached: { datum: Id; way: Id[] }[]
			more: boolean
			history_dropped: boolean
		}[]
	} & Named
	recent: { changes: Change[]; point: Id | null; more: boolean } & Named
	changes: { changes: Change[]; point: Id | 'beginning' } & Named
	erase: {
		erased: Id[]
		already_erased: Id[]
		already_dropped: Id[]
		record: Id | null
		pending: boolean
		/** What is attached and still holds content, at most 100. */
		left: { id: Id; role: string | null; field: string | null }[]
		/** There may be more than `left` names. */
		more_left: boolean
		/** Copies of the store that may still hold the content. */
		copies: { record: Id; place: string; at: string }[]
		/** This store is a copy, and the one it was made from may still hold the content. */
		copied_from_another: boolean
	}
	drop: { dropped: Id[]; record: Id | null }
	copy: { copy: string; record: Id; point: Id; at: string }
}

export type Action = keyof Requests

/** Why DNA refused, or could not be asked. `no-dna` means that the program is not on this machine. */
export type Cause =
	| 'another-question'
	| 'another-store'
	| 'bad-location'
	| 'copy-not-finished'
	| 'corrects-its-own-capture'
	| 'damaged'
	| 'dropped'
	| 'full'
	| 'key-used-twice'
	| 'later-than-now'
	| 'leaving'
	| 'leftovers'
	| 'missing'
	| 'name-in-use'
	| 'newer-store'
	| 'no-author'
	| 'no-datum'
	| 'no-dna'
	| 'no-instance'
	| 'no-key'
	| 'no-location'
	| 'no-such-key'
	| 'no-text'
	| 'no-voice'
	| 'not-a-fact'
	| 'not-a-store'
	| 'not-allowed'
	| 'not-an-identity'
	| 'not-an-instance'
	| 'not-an-instance-yet'
	| 'not-content'
	| 'not-held'
	| 'not-on-timeline'
	| 'not-reached'
	| 'not-understood'
	| 'nothing-may-drop'
	| 'only-dna-writes'
	| 'place-taken'
	| 'result-not-known'
	| 'store-gone'
	| 'too-large'
	| 'trouble'
	| 'when'
	| 'which-meaning'

export class DnaError extends Error {
	constructor(cause: Cause, message: string)
	cause: Cause
}

export interface Dna {
	/**
	 * Sends one request, and starts DNA when it is not running. A refusal is thrown as a `DnaError`. When its cause is
	 * `result-not-known`, look before you send the request again. With `wait`, in milliseconds and 60,000 at most, a
	 * request for changes waits that long for one when there is none.
	 */
	ask<A extends Action>(
		request: { do: A } & Requests[A],
		how?: { wait?: number; signal?: AbortSignal },
	): Promise<Answers[A]>
	/** Gives every change after a point, each once and in order, for as long as you read on. */
	follow(from?: Omit<Requests['changes'], 'most'> & { signal?: AbortSignal }): AsyncGenerator<Change, void, void>
}

export function dna(options?: {
	/** Where the store is. DNA has a usual place for it. */
	store?: string
	/** The program, when it is not `dna` on the PATH. */
	program?: string
}): Dna
