/** The identity of a datum, such as `7f3k9m2q/1042`, or a word of the starting vocabulary, such as `dna:name`. */
export type Id = string
/**
 * A role, by its plain name such as `subject`, or by the identity of a datum that is one. Only a datum or a field that
 * is a word of DNA has the prefix `dna:`.
 */
export type Role = string
/** What a datum says. `null` is no content. */
export type Content = string | number | boolean | null

/** Which part of a long list to give. */
export interface Part {
	/** `first`, `last` to read back from the end, or the `next` of the part before. */
	from?: 'first' | 'last' | (string & {})
	/** 100 by default. */
	most?: number
}

/** The view in use, and the settings of a question. */
export interface Asked {
	/** The name or the identity of a view. */
	view?: string
	/** Only what was recorded by then: a time, or a point from an earlier answer. */
	recorded_by?: string
	/** What held in the world then: a date, or a point on a timeline, such as a chapter. */
	at?: string
	/** The scopes to read. `null` stands for the facts that belong to none, which is the default. */
	scopes?: (Id | null)[]
	/** Everything in the store is seen, and the view only says how a field is read. */
	all?: boolean
	/** Gives only what these recorded. It changes nothing about what holds. `every` is another way to say `all`. */
	only?: 'every' | Id[]
}

export interface NewDatum {
	/** A name inside this capture. Others refer to it as `#key`. It cannot be `recording`: `#recording` is the recording. */
	key?: string
	content?: Content
	/**
	 * Role to one datum or several.
	 *
	 * A fact connects its `subject` and its `field`. A plain fact takes the place of the one that its author said before
	 * in that field. To say one more value, so that the others go on, connect the field as `'added_beside'` too. To give
	 * a value another one, use the request `edit`.
	 *
	 * An alias that begins with `field:` names a field. A new name has only letters from A to Z, digits, `_` and `-`, and
	 * begins with a letter, or the capture is refused with `not-a-name`. A fact in `dna:type` is refused with
	 * `takes-no-fact`.
	 *
	 * To say that a fact holds no longer, with nothing in its place, use the request `remove`. What is captured as `withdraws` never held.
	 */
	connects?: Record<Role, Id | Id[]>
}

interface Why {
	/** Where it comes from. */
	from?: Id
	/** What led to it. */
	why?: Id
}

/**
 * Leaves out what some datum connects in `role`, when that datum also connects all of `connects`. `{ role: 'answers' }`
 * leaves out what has an answer. With `author` it counts only what was captured by one that the member or match connects
 * in that role: `{ role: 'answers', step: 'subject', author: 'value' }` leaves out the waits that the person waited for
 * has answered.
 */
export interface Without {
	role: Id
	connects?: { to: Id; role?: Id }[]
	/** Look at what the member or match itself connects in this role, in place of itself. */
	step?: Id
	/**
	 * Count only what was captured by one that the member or match itself connects in this role, also when there is a
	 * `step`, or by a datum merged with such a one.
	 */
	author?: Id
	/**
	 * Count only a fact with this value, as `search` finds it. It goes with a datum in the role `field`:
	 * `{ role: 'subject', connects: [{ to: 'a/7', role: 'field' }], content: true }`.
	 */
	content?: Content
}

/** What something is for a view: a view, a list with something on it, what says something of another datum, or else a thing. */
export type KindInView = 'view' | 'list' | 'saying' | 'thing'

/** A question that must find nothing, or nothing is captured. It sees what is in its view: `all` sees everything. */
export type Unless =
	| { do: 'alias'; alias: string; any_case?: boolean; but?: { alias: string; of: Id }; asked?: Asked }
	| { do: 'connecting'; connects: { to: Id; role?: Id }[]; without?: Without[]; after?: Id; asked?: Asked }
	| { do: 'state'; thing: Id; field?: Id; asked?: Asked }

export type Way = { role: Id } | { field: Id } | { pair: [Id, Id] }

/** Each request, by what it does. */
export interface Requests {
	about: Record<never, never>
	/** Whether the store is whole. It reads everything, which takes a while in a large store. */
	check: Record<never, never>
	/**
	 * The views in the order in which they were set up. `most` gives the first ones, and `newest_first` turns the order
	 * around. With `built_in_too`, the last one is the view of erasures, which every store with a view has, and which
	 * `count` leaves out.
	 */
	views: { most?: number; newest_first?: boolean; built_in_too?: boolean }
	/** All about one view, by name or identity. With `only_identity`, it gives only `view`, however many the view includes. */
	view: { view: string; only_identity?: boolean }
	/**
	 * Each text is an identity, a name or an alias, also of a view. What is included has to exist. Only `by` can be the name
	 * of a new person, and the same text in `include` is that one.
	 */
	'new-view': {
		name: string
		by?: string
		include: string[]
		reads?: Record<Id, 'current' | 'every' | 'sum'>
		edits?: Record<Id, 'happened' | 'recorded_wrongly'>
		may_drop?: Id[]
		/** A name that nobody has exactly is looked for without regard to letter case. */
		any_case?: boolean
		/** The view in use, which has to be there. It changes nothing: a new view is recorded in itself. */
		view?: string
		/** The view that the new one becomes a part of. That is recorded in this one, and both are kept, or none. */
		part_of?: string
		/** Gives each new person the name in the field `dna:name` too, in the new view. */
		name_new?: boolean
		/** Records nothing, and is refused where the same request without it would be. */
		only_tell?: boolean
	}
	/**
	 * Changes what a view includes, all or nothing: people, things, sets, and other views. Each has to exist, so record
	 * somebody new in the view with `capture`.
	 */
	'change-view': {
		view: string
		by: string
		include?: string[]
		exclude?: string[]
		any_case?: boolean
		only_tell?: boolean
	}
	/**
	 * `view` is the one in which it is recorded, by name or identity. Without it, that is a view that it sets up, or else
	 * `fixed_view`, the one that your program always works in. In a store that has a view, one of these is needed.
	 */
	capture: { datums: NewDatum[]; by: Id; view?: string; fixed_view?: string; unless?: Unless[] } & Why
	post: {
		thread: Id
		text: string
		/** An identity, a name or an alias. A name that nobody in the store has makes a new person. */
		by: string
		direction?: boolean
		answers?: Id
		/** The people it waits for. It shows in the inbox of each until that person answers it, or deals with it. */
		awaits?: Id[]
		claimed_in?: Id
		/** The view in which it is recorded, by name or identity. A store that has a view needs it. */
		view?: string
		unless?: Unless[]
	} & Why
	edit: {
		fact: Id
		content?: Content
		value?: Id
		meaning?: 'happened' | 'recorded_wrongly'
		starts?: string
		/** What the new value was derived from. Without it, what happened is derived from what holds now in the place of the old ones. */
		derived_from?: Id[]
		view?: string
		by: Id
		/** More facts to edit in the same capture, with the same meaning and start: all are kept, or none. */
		also?: { fact: Id; content?: Content; value?: Id }[]
		/** Further datums that the same capture makes, as `capture` takes them. */
		datums?: NewDatum[]
		unless?: Unless[]
	} & Why
	/**
	 * With `only_names`, it gives nothing of the datums but `names`. With `takes_over`, which needs a `view`, it tells of
	 * each datum that replaced another what it has from that one in these roles. With `views_too`, it tells which views
	 * include each datum, its kind, and with a `view` also whether that one takes it out.
	 */
	get: {
		ids: Id[]
		view?: string
		only?: 'every'
		only_names?: boolean
		takes_over?: TakenRole[]
		views_too?: boolean
	}
	/**
	 * With `others_too`, each field also gives the facts that do not hold, and what became of each. With `scopes_too`, the
	 * answer names the other scopes in which a fact about the thing holds.
	 *
	 * For a thing with a long history: `only` leaves out every fact but these, for a question with `others_too`.
	 * `planned_too` gives of the others only those that start later and still stand. `most` gives the first facts, and
	 * tells how many there are. With `count_to`, it stops at the first field after so many. `takes_over` tells of each
	 * fact that replaced another what it has from that one in these roles, so ask it only for the roles that you read.
	 */
	state: {
		thing: Id
		field?: Id
		others_too?: boolean
		only?: Id[]
		planned_too?: boolean
		most?: number
		count_to?: number
		takes_over?: TakenRole[]
		scopes_too?: boolean
		asked?: Asked
	}
	/** With `count`, each scope also has how many members there are in all, whatever the part and `after`. */
	members: { set: Id; fields?: Id[]; without?: Without[]; after?: Id; part?: Part; count?: boolean; asked?: Asked }
	/** The lists, the one recorded last first, 100 at a time without `part`. */
	lists: { part?: Part; asked?: Asked }
	/**
	 * Makes a list with `name`, or changes the one in `list`, all or nothing. `add` puts items on it, `remove` takes them
	 * off, `move` gives them another `place`, and `from` with `add` brings them from another list.
	 */
	'change-list': {
		list?: Id
		/** What a new list is called. */
		name?: string
		aliases?: string[]
		/** Identities, or the names of new things. */
		add?: (Id | { new: string })[]
		remove?: Id[]
		move?: Id[]
		from?: Id
		/** Without it, `add` puts them at the end. */
		place?: 'first' | 'last' | { before: Id } | { after: Id }
		by: Id
		view: string
		/** Record nothing. It is refused where the same request without it would be. */
		only_tell?: boolean
	}
	timeline: { scope: Id; asked?: Asked }
	threads: { most?: number; asked?: Asked }
	/** With `any_case`, letter case is not regarded. */
	alias: { alias: string; any_case?: boolean; asked?: Asked }
	/**
	 * What is called so in the field `dna:name`. With `or_content`, also a thing without a name whose own content is this text.
	 */
	named: { name: string; any_case?: boolean; or_content?: boolean; asked?: Asked }
	/** The aliases that lead somewhere: all, those with one text, or those of one datum. */
	aliases: { alias?: string; any_case?: boolean; of?: Id; without_fields?: boolean; part?: Part; asked?: Asked }
	/**
	 * The fields, in the order of their names: what each is called and is for, and how many facts are in it. At most 100
	 * without `most`, and never more than 1,000. Go on after the `next` of the part before. With `field`, all about that
	 * one, also when it is not in the view. With `count_to`, only `count`, which stops at that number.
	 */
	fields: { field?: Id; after?: Id; most?: number; count_to?: number; asked?: Asked }
	/**
	 * The datums whose text holds every word in `words`, the one recorded last first, at most 100 without `part`. With
	 * `corrected_too`, also those that were corrected or removed.
	 */
	words: { words: string; corrected_too?: boolean; listed_only?: boolean; part?: Part; asked?: Asked }
	/**
	 * The things and notes that fit all that is given, each once. Something has to be given. `asked.at` does not go with
	 * `derived_from` or `stale`.
	 */
	search: {
		words?: string
		/** Facts that hold: a content, or a datum as `value`. The field `dna:alias` with a text finds by an alias. */
		facts?: { field: Id; content?: Content; value?: Id }[]
		/** Only what was derived from each of these, directly or through others. */
		derived_from?: Id[]
		/** Only what is stale. The answer has what is `unknown` beside it, as `unsure`. */
		stale?: boolean
		/** Also by what was corrected or removed, what ended, and what starts later. */
		history_too?: boolean
		/** For each scope. 30 without it, and 1000 at most. */
		most?: number
		asked?: Asked
	}
	connecting: {
		connects: { to: Id; role?: Id }[]
		/** Also give what was corrected or removed. */
		corrected_too?: boolean
		/** With `corrected_too`: also what ran out by its own end. */
		ended_too?: boolean
		without?: Without[]
		/** Give only the datums of this kind. */
		kind?: Kind
		/** Leave out the datums of this kind. Not with `kind`. */
		not_kind?: Kind
		/** Also what connects a datum that was merged with this one. For a `part` of what connects one datum. */
		merged_too?: boolean
		after?: Id
		part?: Part
		/** Also count all the matches, and look at no more than so many datums. For one datum in one role. */
		count_to?: number
		asked?: Asked
	}
	/**
	 * The things and notes that were recorded last, the latest first, at most 100 without `most`. What only says something
	 * of another datum, such as a fact, a membership or an alias, is none. Without a view, `fields` give no state.
	 */
	newest: { before?: Id; most?: number; fields?: Id[]; asked?: Omit<Asked, 'at' | 'scopes'> }
	steps: { from: Id; ways: Way[]; steps?: number; most?: number; asked?: Asked }
	/** Whether kept answers still stand. Each must name what it was `derived_from`. */
	/** What holds now in the place of each datum: itself, or what took its place. */
	holding: { datums: Id[]; asked?: Omit<Asked, 'at'> }
	fresh: { answers: Id[]; asked?: Omit<Asked, 'at'> }
	derived: {
		/** What changed, such as every datum of a change. Without it, every kept answer is looked at. */
		from?: Id[]
		/** All by default. */
		states?: Freshness[]
		/** The `next` of the part before. */
		after?: Id
		/** 100 by default. */
		most?: number
		asked?: Omit<Asked, 'at'>
	}
	/** What is removed, the one removed last first, 100 at a time by default. */
	removed: { before?: Id; most?: number; asked?: Asked }
	recent: { before?: Id | 'beginning'; most?: number; within?: number; view?: string }
	/**
	 * What was done, step by step, the newest first, 100 at a time without `part`. `about` is a datum, or the point of one
	 * change. `since` is a date, a point, or `beginning`. The `from` of `part` can also be a point.
	 */
	log: { about?: Id; since?: string; oldest_first?: boolean; part?: Part; asked?: Asked }
	changes: { after?: Id | 'beginning' | 'now'; most?: number; within?: number; view?: string }
	/** Takes a datum away from now on, or, given a removal, brings back what that took away. */
	remove: {
		datum: Id
		/** With `true`, remove nothing, and answer what the removal would name, as `OnlyTold`. It is refused as the removal would be. */
		only_tell?: false
		by: Id
		why?: Id
		/** The view in which it is recorded, by name or identity. The removal of a view needs none. */
		view?: string
		/** The one that your program always works in. A request never removes it. */
		fixed_view?: string
	}
	erase: {
		datums: Id[]
		/** The facts about the datums in these fields go too, in every version. `dna:text` for the words of a message. */
		fields?: Id[]
		/**
		 * `whole` erases all about each datum: its content, its facts, also old ones, and its aliases. `only-fields` erases
		 * only the facts in `fields`. Without it, the content of each datum goes, and the facts in `fields`.
		 */
		what?: 'whole' | 'only-fields'
		/** Erase nothing, and answer what would be erased. */
		only_tell?: boolean
		by: Id
		why?: Id
		/** The view in which names are read. Every erasure is recorded in the view `dna_log:erasures`. */
		view?: string
		/** The one that your program always works in, when `view` is not given. */
		fixed_view?: string
	}
	/** Drops the old history of the fields for which the view allows it. With `only_tell`, it only answers what would go. */
	drop: { by: Id; view?: string; only_tell?: boolean }
	/** `place` is the full path of the file to make. */
	/** A copy is of the whole store, so it is recorded in no view. */
	copy: { place: string; by: Id; why?: Id }
}

export interface Recording {
	id: Id
	at: string
	by: Id
	from: Id | null
	why: Id | null
	/** The view in which it was recorded. `null` when that is not known, as for all that DNA 0.1.0 recorded. */
	view: Id | null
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
	takes_over?: TakesOver
}

/** A role that a replacement need not say again. */
export type TakenRole = 'starts_at' | 'ends_at' | 'claimed_in' | 'derived_from' | 'follows'

/**
 * Given for a datum that replaced another, by the roles that the question names in `takes_over`: what it has from that
 * one, or from the nearest before it that says so. What it says itself goes before.
 */
export type TakesOver = Partial<Record<TakenRole, Id[]>>

/** A fact that its field does not give. With nothing in the lists and no `starts_later`, it reached its own end. */
export interface Other extends Fact {
	/** It was recorded wrongly. These say so. */
	corrected_by: Id[]
	/** It held until these said that it does no longer. */
	removed_by: Id[]
	/** The facts that took its place. */
	ended_by: Id[]
	/** It has not started yet. */
	starts_later: boolean
}

export interface FieldState {
	field: Id
	scope: Id | null
	/** How the view reads the field: the one that holds, every one there was, or the total. */
	rule: 'current' | 'every' | 'sum'
	/** What holds. Absent when the field is read as a sum. */
	facts?: Fact[]
	/** The field is to have one value, and several hold. */
	disagree?: boolean
	/** The view sets a rule for the field. Without one, DNA cannot know whether several values are one. */
	rule_set: boolean
	total?: number
	/** Facts in the total whose cause was corrected later. */
	total_in_doubt_because_of?: Id[]
	no_total_because_of?: Id[]
	rule_unusable: boolean
	unplaced: Id[]
	history_dropped: boolean
	/** Given when the question asked for `others_too`. */
	others?: Other[]
	/** Given with `others`: some that would be among them were dropped. */
	others_dropped?: boolean
}

/** What stands about a datum in the view that the request named. Each is given only when there is one. */
export interface Standing {
	corrected_by?: Id[]
	removed_by?: Id[]
	/** What followed it and has started, so that it holds no longer. */
	followed_by?: Id[]
	/** The datums that it was merged with. */
	merged_with?: Id[]
	/** The one at the end of its merges, which can be itself. Given with `merged_with`. */
	merged_into?: Id
	/** In which roles something connects one that it was merged with. Given with `merged_with`. */
	merged_connected_as?: Id[]
	takes_over?: TakesOver
}

/**
 * What a datum that connects others is: a `fact` names a thing and a field, a `membership` a member and a set, and what
 * is `held` is a record of DNA itself, such as an alias, a merge, a view, or a removal. A note is `other`.
 */
export type Kind = 'fact' | 'membership' | 'held' | 'other'

export interface Member extends Datum {
	membership: Id
	recording: Recording | null
	/** Such as `dna:direction`, for a message that agents are to act on. */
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
	/** One role for each datum that was named, in the same order. A datum can be connected in more than one. */
	roles: Id[]
	/** Every role for each datum that was named, in the same order. A service of DNA 0.1.0 does not give it. */
	all_roles: Id[][]
	corrected: boolean
	corrected_by: Id[]
	/** What removed it. Given when it was removed and not corrected. */
	removed_by?: Id[]
	recording: Recording | null
}

/** What became of a datum. Each is given only when there is something to say. */
export interface BecameOf {
	corrected_by?: Id[]
	removed_by?: Id[]
	ended_by?: Id[]
	starts_later?: true
}

/** A datum that fitted a search. */
export interface Fit extends Datum, BecameOf {
	recording: Recording | null
	/** False only with `history_too`. */
	holds: boolean
	/** What connects this text as an alias. */
	alias?: Id
	/** Of `alias`: who said it, and when. */
	alias_recording?: Recording | null
	/**
	 * The text does not stand as itself for this question, so only the alias is told, and no reason. `connects` is empty and
	 * `recording` is null, whatever the text has.
	 */
	only_as_alias?: true
	/** Of a kept answer, unless the search asked about a moment in the world. */
	state?: Freshness
	because?: Reason[]
}

/** A thing or a note that a search found, with one datum or more that fitted each part of what was asked for. */
export interface Found extends Datum, BecameOf {
	recording: Recording | null
	/** Whether it is called so. These come first. */
	by_name: boolean
	/** At most 10. With `derived_from` or `stale`, all kept answers that fit are among them, as far as there is room. */
	fits: Fit[]
	/** Kept answers that fit too, and had no room in `fits`. */
	more_fits: number
}

/** A datum that says the words that were asked for. */
export interface Said extends Datum {
	/**
	 * Given when the match is an alias or a name of datums, or has aliases that hold the words: each such datum, those
	 * aliases, and `listed`, which is true on one match of that datum. The aliases are given where `listed` is true.
	 * A text that was recorded together with its alias is only an alias. Any other text is also of itself.
	 */
	leads_to?: { datum: Id; aliases: string[]; listed: boolean }[]
	/**
	 * The text does not stand as itself for this question, so only the alias is told, and no reason. `connects` is empty and
	 * `recording` is null, whatever the text has.
	 */
	only_as_alias?: true
	/** Given with `only_as_alias`: what connects this text as an alias. */
	connections?: Id[]
	/** Not given with `only_as_alias`. */
	corrected?: boolean
	/** Not given with `only_as_alias`. */
	corrected_by?: Id[]
	/** What removed it. Given when it was removed and not corrected. */
	removed_by?: Id[]
	recording: Recording | null
}

/** `unknown` means that DNA cannot tell. People read `unsure`. */
export type Freshness = 'fresh' | 'stale' | 'unknown'
/** Why nothing holds in the place of a datum. */
export type Gone = 'erased' | 'removed' | 'ended' | 'not-counted'

/** One source that makes a kept answer stale or unknown. */
export interface Reason {
	source: Id
	/** `derived` means that the source is, or gives, a kept answer that is stale or unknown itself. */
	cause: 'corrected' | 'changed' | 'erased' | 'in-doubt' | 'derived' | 'cannot-tell'
	/** Set when the cause is `cannot-tell`. */
	why:
		| 'not-counted'
		| 'nothing-known'
		| 'unused-part'
		| 'another-store'
		| 'ended-before'
		| 'unclear-moment'
		| 'history-dropped'
		| null
	/** What the source gave only when it was read. */
	was: Id[]
	/** What it gives only now. */
	now: Id[]
	/** Each total that is another one now. `null` stands for no total, such as when no fact counts. */
	totals: { thing: Id; scope: Id | null; field: Id; was: number | null; now: number | null }[]
}

export interface KeptAnswer extends Datum {
	recording: Recording
	state: Freshness
	/** Empty when it is fresh. */
	because: Reason[]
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

/** One thing that somebody did. A datum in `value` or `was` is an `id`, and anything else a `content`. */
export interface Step {
	recorded_at: string
	by: Id
	did:
		| 'erased'
		| 'dropped'
		| 'copied'
		| 'brought-back'
		| 'corrected'
		| 'changed'
		| 'placed'
		| 'included'
		| 'excluded'
		| 'removed'
		| 'parted'
		| 'merged'
		| 'added'
		| 'recorded'
	about: Id | null
	field: Id | null
	value: StepValue | null
	was: StepValue | null
	/** The datum that says it. */
	datum: Id
	/** The change that it is a part of. */
	point: Id
	/** Whether it is the last step of its change that fits, in the order asked for. Going on from its `point` leaves out none. */
	ends_change: boolean
}

export type StepValue = { id: Id } | { content: Content }

interface Named {
	/**
	 * Short names of the datums that the answer mentions. In an answer to `state` or `members`, a fact that is only
	 * mentioned under `follows`, `replaces`, or `added_beside` has none.
	 */
	names: Record<Id, string>
	/** For each datum in the answer that is removed, what removed it. Given with a view, when there is one. */
	removed?: Record<Id, Id[]>
	/** What the question names and the view does not have. It is shown because it was named. */
	not_in_view?: Id[]
}

export interface Field {
	id: Id
	name: string | null
	/** What holds for it in `dna:description`. DNA has its own for its words. */
	description: string | null
	/** How many facts in it hold now, in whatever scope, and never more than 101. `null` for `dna:by`, which each datum has one of. */
	used: number | null
	/** False when there are more facts than were looked at: DNA stops at 101 that hold, and at the 1,000 newest facts. */
	counted_all: boolean
}

export interface FieldDetail extends Field {
	in_view: boolean
	/** What answers call it, when that is not the `name` by which a command finds it. */
	called?: string
	/** Whether it is a word of DNA. */
	built_in: boolean
	aliases: string[]
	recording: Recording | null
	/** How it is read, such as `current`, and whether the view sets that. */
	rule: string
	rule_set: boolean
	/** The view sets a rule that this DNA cannot read by. */
	rule_unusable?: true
	/** The 5 newest facts in it that hold. */
	newest: (Datum & { recording: Recording | null })[]
}

/** What each request is answered with. */
export interface Answers {
	about: { store: string; last: Recording | null } & Named
	check: {
		whole: boolean
		/** How many datums were looked at. */
		datums: number
		/** What is wrong, at most 100. */
		problems: string[]
		more: boolean
		/** What a check cannot find. */
		cannot_find: string
	} & Named
	views: {
		views: {
			id: Id
			name: string | null
			/** It is part of every store: the first view, and that of erasures. Nobody can remove it. */
			built_in: boolean
			/** The views that include it. */
			included_in: Id[]
			includes: Id[]
			/** What this view calls those that it includes. */
			names?: Record<Id, string>
			removed?: Record<Id, Id[]>
		}[]
		/** With `most`: how many views the store has. */
		count?: number
	} & Named
	view: {
		view: Id
		name: string | null
		recording: Recording | null
		/** It is part of every store: the first view, and that of erasures. Nobody can remove it. */
		built_in: boolean
		/** The views that include it. */
		included_in: Id[]
		/** `until` is given when it has an end that is still to come. */
		includes: { datum: Id; kind: KindInView; since: string; by: Id; until?: string }[]
		/** What it takes out of what it includes. */
		excludes: { datum: Id; kind: KindInView; since: string; by: Id; until?: string }[]
		/** Each time that something was included or taken out before, and is no longer. Nobody ended what ran out by itself. */
		before: {
			datum: Id
			kind: KindInView
			since: string
			by: Id
			until: string
			ended_by?: Id
			was: 'included' | 'excluded'
		}[]
		reads: Record<Id, Id[]>
		edits: Record<Id, Id[]>
		may_drop: Id[]
		removed_by: Id[]
	} & Named
	/** `new` has the author, when the request made them. */
	'new-view': { view: Id; by: Id; point: Id; new?: Id[] }
	'change-view': {
		view: Id
		/** Those that it includes now and did not before. */
		included: Id[]
		excluded: Id[]
		/** All that the view includes now. */
		includes: Id[]
		/** What each of these is. */
		kinds: Record<Id, KindInView>
		point: Id
		at: string
	} & Named
	capture: { ids: Id[]; keys: Record<string, Id>; point: Id; at: string }
	post: { message: Id; by: Id; point: Id; at: string }
	edit: {
		fact: Id
		also?: Id[]
		/** The sources of the old value that no longer hold, with what the new one names in their place. */
		sources_moved?: { datum: Id; now: Id[] }[]
		/** Those in whose place nothing holds. */
		sources_left_out?: { datum: Id; why: Exclude<Gone, 'not-counted'> }[]
		point: Id
	}
	get: {
		datums: (Datum & {
			recording: Recording | null
			connected_as: Id[]
			erasure: 'pending' | 'finished' | null
			/** This and what follows is given when the question asked for `views_too`: the views that include it. */
			included_in?: Id[]
			kind?: KindInView
			/** Since when the view in the question takes it out, and who said so. */
			excluded_at?: string
			excluded_by?: Id | null
		} & Standing)[]
	} & Named
	/** `also_holds_in` is given when the question asked for `scopes_too`. */
	state: {
		state: FieldState[]
		also_holds_in?: Id[]
		/** This and what follows is given when the question asked for `most`: how many facts hold, a total counted as one. */
		count?: number
		planned_count?: number
		/** Whether all were counted. Without it, there can be more. */
		counted_all?: boolean
		/** The scopes that these are in. */
		scopes?: (Id | null)[]
		history_dropped?: boolean
	} & Named
	/** `members_outside` says that the set has members that the view does not have, which are left out. */
	members: {
		sets: ({ scope: Id | null; members: Member[]; members_outside: boolean; count?: number } & Further)[]
		is_list: boolean
		/** Lists that were merged with this one, each with how many items it has that are not on this one, in no scope. */
		merged?: { id: Id; items: number }[]
	} & Named
	/** `items` counts up to 1000, and `counted_all` says whether there are no more. */
	lists: {
		lists: {
			id: Id
			items: number
			counted_all: boolean
			recording: Recording | null
			/** As in the answer to `members`. */
			merged?: { id: Id; items: number }[]
		}[]
		more: boolean
		next: string | null
	} & Named
	/** What was done. With `only_tell`, what would be, and only `only_told`, `list`, `name`, and the items. */
	'change-list': {
		list?: Id
		name?: string
		from?: Id
		added?: { item: Id; new: boolean; membership: Id }[]
		moved?: { item: Id; membership: Id }[]
		removed?: { item: Id }[]
		/** Given when everything that was taken off was removed. Remove it to put it back. */
		removal?: Id
		/** Others got a number for the place, so what was taken off would come back at another place among them. */
		comes_back_elsewhere?: true
		/** What only another view had, and is in this one now, because it is listed again beside what changed. */
		now_in_view?: Id[]
		ids: Id[]
		point: Id
		at: string
		only_told?: boolean
	} & Named
	/** `null` when the scope uses ordinary dates. */
	timeline: { points: Id[] | null } & Named
	threads: {
		answers: { scope: Id | null; threads: { id: Id; membership: Id; recording: Recording }[]; more: boolean }[]
	} & Named
	alias: { datums: Id[] } & Named
	named: { datums: Id[] } & Named
	/** `connection` is the datum that connects the two. To remove an alias, capture a datum that `withdraws` it. */
	aliases: {
		aliases: { alias: string; of: Id; connection: Id }[]
		count: number
		/** How many `without_fields` left out. */
		for_fields?: number
		/** With `of`: some datum names it as a field or reads it by a rule, in any scope. */
		used_as_field?: boolean
		next?: string
	} & Named
	/** With `field` it gives `field`, and without it all others. */
	fields: {
		fields?: Field[]
		/** How many fields there are, also those not given. */
		count?: number
		next?: Id | null
		/** DNA's own fields that a fact is in, and always `dna:by`. */
		built_in?: Field[]
		/** How many fields the view does not have. */
		not_in_view?: number
		field?: FieldDetail
	} & Omit<Named, 'not_in_view'>
	/** For each scope. Go on while there is a `next`, also when a part has no match: DNA looks at 10,000 at once. */
	words: {
		answers: {
			scope: Id | null
			datums: Said[]
			more: boolean
			next: string | null
			/** A fact that would have been a match, had it held the words, is dropped. */
			history_dropped: boolean
		}[]
	} & Named
	/** For each scope. */
	search: {
		answers: {
			scope: Id | null
			/** How many there are, or at least that many when not all was looked at. */
			count: number
			counted_all: boolean
			datums: Found[]
			/** With `stale`: those of which DNA cannot tell whether they are stale. `most` holds for them by themselves. */
			unsure?: { count: number; counted_all: boolean; datums: Found[] }
			/** Other scopes in which something fits. */
			also_in: Id[]
			/** A fact that would have been a match, had it held what was asked for, is dropped. */
			history_dropped: boolean
		}[]
	} & Named
	connecting: {
		answers: ({
			scope: Id | null
			datums: Match[]
			history_dropped: boolean
			/** With `count_to`: how many matches there are. When it is not `counted_all`, there can be more. */
			count?: number
			counted_all?: boolean
		} & Further)[]
	} & Named
	newest: {
		datums: (Datum & { recording: Recording | null; state?: FieldState[] })[]
		more: boolean
		next: Id | null
	} & Named
	steps: {
		answers: {
			scope: Id | null
			/** Each datum once, the nearest first, with the way that led to it. */
			reached: { datum: Id; way: Id[] }[]
			more: boolean
			history_dropped: boolean
		}[]
	} & Named
	/** `why` is there when `now` is empty. */
	holding: { holding: { datum: Id; now: Id[]; why?: Gone }[] } & Named
	fresh: { answers: KeptAnswer[] } & Named
	/** Go on while there is a `next`, also when a part has no answer: DNA looks at 1,000 at once. */
	derived: {
		answers: KeptAnswer[]
		more: boolean
		next: Id | null
		/** An answer that would have been given is dropped. */
		history_dropped: boolean
	} & Named
	recent: { changes: Change[]; point: Id | null; more: boolean } & Named
	/**
	 * `not_in_view` counts the steps that were passed over because the view does not show them. `looked_at` is given when
	 * DNA stopped after so many changes, so that there may be more. `since` is the point that the one asked for stands for.
	 */
	log: {
		steps: Step[]
		more: boolean
		next: string | null
		not_in_view: number
		/** What the question named that the view does not have. It is shown for that question. */
		named_not_in_view?: Id[]
		looked_at?: number
		since?: Id | 'beginning'
	} & Omit<Named, 'not_in_view'>
	changes: { changes: Change[]; point: Id | 'beginning' } & Named
	/** `next` goes into `before` for what was removed earlier. */
	removed: {
		/** `removes` has the 100 recorded last. */
		removals: { removal: Id; removes: Id[]; removes_count: number; recording: Recording | null }[]
		more: boolean
		next: Id | null
	} & Named
	remove: {
		/** Give this to `remove` to take it back. */
		removal: Id
		/** What the removal names: the datum with those that it was merged with, or a removal. Each list has the 100 recorded last. */
		removes: Id[]
		removes_count: number
		/** What is not there now, of all that the request is about. */
		taken_away: Id[]
		taken_away_count: number
		brought_back: Id[]
		brought_back_count: number
		/** By datum, what else removes it. */
		still_removed_by: Record<Id, Id[]>
		still_removed_by_count: number
		/** Aliases of what was brought back that lead to another datum too by now. */
		also_leads_to: { alias: string; of: Id; also: Id }[]
		/** How many facts link to it. */
		linked_by_count: number
		linked_by_counted_all: boolean
		point: Id
		at: string
	} & Named
	erase: {
		erased: Id[]
		already_erased: Id[]
		already_dropped: Id[]
		/** Those of `already_erased` that an older DNA left a link in. It goes now. */
		linked: Id[]
		/** The things that the facts of the request are about. */
		about: Id[]
		record: Id | null
		pending: boolean
		/** What is attached and still holds content, at most 100. */
		left: {
			id: Id
			/** What it is to a datum that goes. `alias-text` is the text of an alias, and `links` anything that connects it in `role`. */
			what: 'fact' | 'value' | 'alias' | 'alias-text' | 'merged' | 'reason' | 'links'
			/** The text of an alias that stays. */
			alias: string | null
			role: string | null
			field: string | null
			by: Id | null
			/** What else a fact is about. It stays for that. */
			also_about: Id[]
		}[]
		/** There may be more than `left` names. */
		more_left: boolean
		/** Copies of the store that may still hold the content. */
		copies: { record: Id; place: string; at: string }[]
		/** This store is a copy, and the one it was made from may still hold the content. */
		copied_from_another: boolean
		/** What the datums under `erased` were. */
		parts: { names: number; aliases: number; facts: number; old_facts: number }
		/** Nothing was erased, because the request asked for `only_tell`. */
		only_told: boolean
	}
	drop: { dropped: Id[]; record: Id | null; only_told: boolean }
	copy: { copy: string; record: Id; point: Id; at: string }
}

/** The answer to `remove` with `only_tell`. Nothing was removed. */
export type OnlyTold = {
	only_told: true
	/** What the removal would name: the datum with those that it was merged with, or a removal. The 100 recorded last. */
	removes: Id[]
	removes_count: number
} & Named

/**
 * The parts of a request `remove` that takes back what one person recorded in a view, but for what somebody else built on.
 * `view` is needed, unless the program names it as `fixed_view`.
 */
export type TakeBack = Omit<Requests['remove'], 'datum' | 'only_tell'> & { recorded_by: Id }

/** What goes and what stays of what one person recorded in a view. Each list has the 100 recorded last, and `…_count` is the number of all. */
type GoesAndStays = {
	recorded_by: Id
	view: Id
	/** With what goes along, which the removal does not name, such as the name of a thing. */
	counts: { things: number; facts: number; places: number; others: number }
	/** What the removal names. `says` is null for a thing and for a note. */
	goes: { datum: Id; what: 'thing' | 'fact' | 'place' | 'other'; says: string | null }[]
	goes_count: number
	/** One removal names 100,000 at most. There is more to remove than that. */
	more: boolean
	/** What somebody else built on. `by` is that person, and null for a view that stays. */
	stays: { datum: Id; by: Id | null; why: string }[]
	stays_count: number
} & Named

/** The answer to `remove` with `recorded_by`. */
export type TakenBack = GoesAndStays & {
	only_told: false
	/** Give this to `remove` as `datum` to take all of it back. Null when nothing could go. */
	removal: Id | null
	point?: Id
	at?: string
}

/** What is there of what changes, before or after. */
export type There = {
	/** The fact, the alias or the place on a list that says it. */
	said_by?: Id
	content?: Content | null
	/** The value, the list, the view, or the thing. */
	datum?: Id
	/** The position on the list. */
	at?: Content | null
	text?: string
}

/** The answer to `remove` with `recorded_by` and `only_tell`. Nothing was removed. */
export type WouldTakeBack = GoesAndStays & {
	only_told: true
	/** Of the 1,000 things recorded last that go, how many another view has too. */
	also_gone_from: { view: Id; count: number }[]
	also_gone_count: number
	/** What holds again, or no longer, beside what goes. */
	changes: {
		kind: 'value' | 'alias' | 'place' | 'thing' | 'inclusion' | 'exclusion' | 'merge' | 'rule'
		about: Id
		field?: Id
		scope?: Id
		now: There[]
		then: There[]
		/** How many things leave the view, or come back. */
		things?: number
		things_counted_all?: boolean
	}[]
	changes_count: number
	/** How many facts and kept answers are in doubt or stale then. */
	left_in_doubt: number
}

export type Action = keyof Requests

/**
 * Why DNA refused, or could not be asked. `no-dna` means that the program is not on this machine, `dna-too-old` that it
 * has to be updated, and `program-too-old` that this client has to be.
 */
export type Cause =
	| 'about-the-past'
	| 'after-and-last'
	| 'already-removed'
	| 'already-there'
	| 'another-question'
	| 'another-store'
	| 'bad-location'
	| 'built-in-view'
	| 'cannot-count'
	| 'cannot-tell'
	| 'copy-not-finished'
	| 'corrected'
	| 'corrects-its-own-capture'
	| 'damaged'
	| 'dna-too-old'
	| 'dropped'
	| 'erased'
	| 'field-in-use'
	| 'full'
	| 'key-used-twice'
	| 'in-use'
	| 'later-than-now'
	| 'leaving'
	| 'leftovers'
	| 'missing'
	| 'name-in-use'
	| 'new-view-and-view'
	| 'newer-store'
	| 'no-author'
	| 'no-datum'
	| 'no-dna'
	| 'no-view'
	| 'no-end'
	| 'no-key'
	| 'no-location'
	| 'no-such-key'
	| 'no-text'
	| 'nothing-to-remove'
	| 'no-world-time'
	| 'not-a-fact'
	| 'not-a-list'
	| 'not-a-store'
	| 'not-allowed'
	| 'not-an-identity'
	| 'not-a-member'
	| 'not-a-name'
	| 'not-a-person'
	| 'not-a-view'
	| 'not-a-view-yet'
	| 'not-content'
	| 'not-derived'
	| 'not-found'
	| 'not-held'
	| 'not-in-view'
	| 'not-on-timeline'
	| 'not-reached'
	| 'not-understood'
	| 'nothing-may-drop'
	| 'of-dna'
	| 'only-dna-writes'
	| 'takes-no-fact'
	| 'only-says'
	| 'place-taken'
	| 'program-too-old'
	| 'removed'
	| 'removed-view'
	| 'several-named'
	| 'several-views'
	| 'source-ended'
	| 'typed-as-view'
	| 'view-stays'
	| 'replaces-another-fact'
	| 'result-not-known'
	| 'store-gone'
	| 'store-moved'
	| 'too-large'
	| 'too-many-to-number'
	| 'too-early-store'
	| 'trouble'
	| 'view-in-use'
	| 'when'
	| 'which-meaning'

export class DnaError extends Error {
	constructor(cause: Cause, message: string, found?: Id[], missing?: string[])
	cause: Cause
	/** What was there, when the cause is `already-there`. A total is named by its thing. */
	found?: Id[]
	/** With `not-found` from `new-view` and `change-view`: each text to include or to exclude that leads to nothing. */
	missing?: string[]
}

export interface Dna {
	/** Asks what would go of what one person recorded in a view, what stays, and what else would change. Nothing is removed. */
	ask(
		request: { do: 'remove'; only_tell: true } & TakeBack,
		how?: { wait?: number; signal?: AbortSignal },
	): Promise<WouldTakeBack>
	/** Takes back what one person recorded in a view. */
	ask(
		request: { do: 'remove'; only_tell?: false } & TakeBack,
		how?: { wait?: number; signal?: AbortSignal },
	): Promise<TakenBack>
	/** Asks what a removal would name. Nothing is removed. */
	ask(
		request: { do: 'remove'; only_tell: true } & Omit<Requests['remove'], 'only_tell'>,
		how?: { wait?: number; signal?: AbortSignal },
	): Promise<OnlyTold>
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
