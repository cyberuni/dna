// A datum as it was captured, what holds for it, and everything attached to it.

import { asked, scopesOf, write } from './address.js'
import { ask } from './ask.js'
import { noInstance } from './instance.js'
import { connects, content, el, fill, know, link, nameOf, note, quiet, recording, tag, text, time } from './show.js'

export const settings = 'all'
export const needsId = true

const MOST = 100

export async function open(view) {
	const { id, given } = view
	const shown = {}
	const parts = el('div')
	const hasInstance = Boolean(view.settings.instance)
	let datum
	let states
	/** The answers for each role, as they come. */
	const attached = new Map()

	function draw() {
		const waits = (words) => () => el('p', { class: 'quiet' }, words)
		const roles = hasInstance ? datum.connected_as : []
		fill(parts, [
			['datum', [datum, given], () => head(view, datum)],
			!hasInstance
				? ['none', 0, () => el('section', {}, noInstance(view))]
				: states
					? ['state', states, () => holds(view, states)]
					: ['state', 'waits', waits('Reading what holds for it…')],
			...roles.flatMap((role) => {
				if (!attached.has(role))
					return [[`role ${role}`, 'waits', waits(`Reading what connects it as ${nameOf(role)}…`)]]
				const answers = attached.get(role).filter((one) => one.datums.length || one.more)
				if (!answers.length) return []
				return [
					[
						`role ${role}`,
						answers,
						() =>
							group(role, answers, () => {
								shown[role] += MOST
								return refresh()
							}),
					],
				]
			}),
		])
		if (!parts.isConnected) view.main.replaceChildren(parts)
	}

	/** Each part is shown when it comes, so a thing with very many facts keeps nobody waiting for the rest. */
	async function refresh() {
		const { instance } = view.settings
		const take = (keep) => (answer) => {
			if (!view.isCurrent()) return
			know(answer)
			keep(answer)
			draw()
		}
		const about = asked(view.settings)
		await ask({ do: 'get', ids: [id], instance }).then(take((answer) => ([datum] = answer.datums)))
		if (!hasInstance || !view.isCurrent()) return
		await Promise.all([
			ask({ do: 'state', thing: id, asked: about }).then(take((answer) => (states = answer.state))),
			...datum.connected_as.map((role) =>
				ask({
					do: 'connecting',
					connects: [{ to: id, role }],
					corrected_too: true,
					part: { most: (shown[role] ??= MOST) },
					asked: about,
				}).then(take((answer) => attached.set(role, answer.answers))),
			),
		])
	}
	// Settings that cannot be used are known before anything is shown for them.
	if (hasInstance) await ask({ do: 'state', thing: id, field: 'name', asked: asked(view.settings) }).then(know)
	if (!view.isCurrent()) return
	const first = refresh()
	return { first, refresh, state: () => states, followsTime: !view.settings.recorded_by && !view.settings.at }
}

function head(view, datum) {
	const { given } = view
	const to = (page, settings, label) =>
		el('a', { href: write({ page, id: datum.id, settings: { ...given, ...settings } }) }, label)
	const by = datum.recording
	const before =
		by &&
		el(
			'button',
			{
				type: 'button',
				onclick: async () => {
					const { changes } = await ask({ do: 'recent', before: by.id, most: 1, within: 1 })
					if (!changes.length) return before.replaceWith(quiet('nothing was recorded before it'))
					location.hash = write({ ...view, settings: { ...given, recorded_by: changes[0].point } })
				},
			},
			'just before it was recorded',
		)
	return el(
		'section',
		{},
		el('h1', { dir: 'auto' }, nameOf(datum.id)),
		el('p', { class: 'id' }, datum.id),
		el(
			'div',
			{ class: 'card' },
			el('div', { class: 'line' }, quiet('Content'), content(datum)),
			connects(datum),
			el('div', { class: 'links' }, 'Recorded by ', recording(by)),
		),
		by &&
			el(
				'p',
				{ class: 'line' },
				'See this page as of ',
				to('datum', { recorded_by: by.id }, 'when it was recorded'),
				' or ',
				before,
			),
		el(
			'p',
			{ class: 'line' },
			datum.connected_as.includes('set') && to('thread', {}, 'Read it as a thread'),
			datum.connected_as.includes('claimed in') &&
				to('datum', { scopes: datum.id, at: undefined }, 'Read what holds inside it'),
		),
	)
}

function holds(view, states) {
	const key = (state) => `${state.scope} ${state.field}`
	const said = (state) =>
		JSON.stringify([
			state.facts?.map((fact) => fact.id),
			state.total,
			state.total_in_doubt_because_of,
			state.no_total_because_of,
		])
	const before = view.before && new Map(view.before.map((state) => [key(state), said(state)]))
	const now = new Set(states.map(key))
	const gone = (view.before ?? []).filter((state) => !now.has(key(state)))
	const mark = (state) => {
		if (!before) return
		if (!before.has(key(state))) return tag('new in this view', 'warn')
		if (before.get(key(state)) !== said(state)) return tag('changed from the view before', 'warn')
	}
	const isMany = scopesOf(view.settings).length > 1
	const row = (state, isGone) => {
		const marked = isGone ? tag('not in this view any more', 'warn') : mark(state)
		return [
			el('dt', {}, link(state.field), isMany && [' ', quiet('in ', state.scope ? link(state.scope) : 'no scope')]),
			el('dd', { class: marked && 'changed' }, !isGone && field(state), marked && el('div', {}, marked)),
		]
	}
	return el(
		'section',
		{},
		el('h2', {}, 'What holds for it'),
		states.length || gone.length
			? el(
					'dl',
					{},
					states.map((state) => row(state)),
					gone.map((state) => row(state, true)),
				)
			: el('p', { class: 'quiet' }, 'No fact holds for it in this view.'),
	)
}

function field(state) {
	const facts = state.facts ?? []
	const value = (fact) =>
		el(
			'div',
			{},
			fact.connects.value
				? fact.connects.value.flatMap((id, at) => (at ? [', ', link(id)] : [link(id)]))
				: content(fact),
			' ',
			fact.in_doubt && [tag('in doubt', 'warn'), ' '],
			quiet(link(fact.recording.by), ', ', link(fact.id, time(fact.recording.at))),
		)
	return [
		state.disagree && tag('disagreement', 'warn'),
		facts.map(value),
		state.total !== undefined &&
			el(
				'div',
				{},
				text(String(state.total)),
				' ',
				quiet('the sum'),
				state.total_in_doubt_because_of?.length > 0 && [
					' ',
					tag('in doubt', 'warn'),
					' because of: ',
					state.total_in_doubt_because_of.map((id) => [link(id), ' ']),
				],
			),
		state.no_total_because_of &&
			el(
				'div',
				{},
				tag('no total', 'warn'),
				' because these are no numbers: ',
				state.no_total_because_of.map((id) => [link(id), ' ']),
			),
		state.unplaced.length > 0 &&
			el(
				'div',
				{},
				tag('unplaced', 'warn'),
				' not on the timeline: ',
				state.unplaced.map((id) => [link(id), ' ']),
			),
		state.rule_unusable &&
			el('div', {}, tag('rule not usable', 'warn'), ' the instance names no single rule that can read this field'),
		state.history_dropped && el('div', {}, tag('history dropped', 'warn'), ' earlier facts of this field were dropped'),
	]
}

function group(role, answers, further) {
	const more =
		answers.some((one) => one.more) &&
		el(
			'button',
			{
				type: 'button',
				onclick: () => {
					more.disabled = true
					further()
				},
			},
			'There are more. Show the next 100',
		)
	const item = (one) =>
		el(
			'li',
			{ class: 'datum' },
			el(
				'div',
				{ class: 'line' },
				content(one),
				link(one.id, el('span', { class: 'id' }, one.id)),
				one.corrected &&
					el(
						'span',
						{},
						tag('corrected', 'bad'),
						' by ',
						one.corrected_by.map((id) => [link(id, id), ' ']),
					),
			),
			connects(one, [role]),
			el('div', { class: 'links' }, recording(one.recording)),
		)
	return el(
		'section',
		{},
		el('h2', {}, 'As ', link(role)),
		answers.map((one) => [
			answers.length > 1 && el('h3', {}, one.scope ? link(one.scope) : 'In no scope'),
			one.history_dropped && note('', 'Some of these were dropped.'),
			el('ol', { class: 'plain' }, one.datums.map(item)),
		]),
		more,
	)
}
