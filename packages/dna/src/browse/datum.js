// A datum as it was captured, what holds for it, and everything attached to it.

import { asked, scopesOf, write } from './address.js'
import { ask } from './ask.js'
import { beforeButton, moments, thenLink } from './moments.js'
import { connects, content, el, fill, know, link, nameOf, note, quiet, recording, tag, text, time } from './show.js'
import { noView } from './view.js'

export const settings = 'all'
export const needsId = true

const MOST = 100

export async function open(screen) {
	const { id, given } = screen
	const shown = {}
	const parts = el('div')
	const hasView = Boolean(screen.settings.view)
	let datum
	let states
	/** The answers for each role, as they come. */
	const attached = new Map()
	/** Each datum that removed one, or that corrected and did not remove, so that the two are told apart. */
	const correctors = new Map()
	/** Asks for what corrected the attached datums, before they are shown. */
	async function readCorrectors(answers) {
		const all = answers.flatMap((one) => one.datums.flatMap((datum) => datum.corrected_by ?? []))
		const ids = [...new Set(all)].filter((id) => !correctors.has(id))
		if (!ids.length) return
		const answer = await ask({ do: 'get', ids, view: screen.settings.view })
		know(answer)
		for (const one of answer.datums) correctors.set(one.id, removedBy(one))
	}

	function draw() {
		const waits = (words) => () => el('p', { class: 'quiet' }, words)
		const roles = hasView ? datum.connected_as : []
		fill(parts, [
			['datum', [datum, given], () => head(screen, datum)],
			!hasView
				? ['none', 0, () => el('section', {}, noView(screen))]
				: states
					? ['state', states, () => holds(screen, states)]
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
							group(screen, role, answers, correctors, () => {
								shown[role] += MOST
								return refresh()
							}),
					],
				]
			}),
		])
		if (!parts.isConnected) screen.main.replaceChildren(parts)
	}

	/** Each part is shown when it comes, so a thing with very many facts keeps nobody waiting for the rest. */
	async function refresh() {
		const { view } = screen.settings
		const take = (keep) => (answer) => {
			if (!screen.isCurrent()) return
			know(answer)
			keep(answer)
			draw()
		}
		const about = asked(screen.settings)
		await ask({ do: 'get', ids: [id], view }).then(take((answer) => ([datum] = answer.datums)))
		if (!hasView || !screen.isCurrent()) return
		await Promise.all([
			ask({ do: 'state', thing: id, asked: about }).then(take((answer) => (states = answer.state))),
			...datum.connected_as.map((role) =>
				ask({
					do: 'connecting',
					connects: [{ to: id, role }],
					corrected_too: true,
					part: { most: (shown[role] ??= MOST) },
					asked: about,
				}).then(async (answer) => {
					await readCorrectors(answer.answers)
					take((answer) => attached.set(role, answer.answers))(answer)
				}),
			),
		])
	}
	// Settings that cannot be used are known before anything is shown for them.
	if (hasView) await ask({ do: 'state', thing: id, field: 'name', asked: asked(screen.settings) }).then(know)
	if (!screen.isCurrent()) return
	const first = refresh()
	return { first, refresh, state: () => states, followsTime: !screen.settings.at }
}

function head(screen, datum) {
	const { given } = screen
	const to = (page, settings, label) =>
		el('a', { href: write({ page, id: datum.id, settings: { ...given, ...settings } }) }, label)
	const by = datum.recording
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
				thenLink(screen, by, 'when it was recorded'),
				' or ',
				beforeButton(screen, by, 'just before it was recorded'),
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

function holds(screen, states) {
	const key = (state) => `${state.scope} ${state.field}`
	const said = (state) =>
		JSON.stringify([
			state.facts?.map((fact) => fact.id),
			state.total,
			state.total_in_doubt_because_of,
			state.no_total_because_of,
		])
	const before = screen.before && new Map(screen.before.map((state) => [key(state), said(state)]))
	const now = new Set(states.map(key))
	const gone = (screen.before ?? []).filter((state) => !now.has(key(state)))
	const mark = (state) => {
		if (!before) return
		if (!before.has(key(state))) return tag('new on this page', 'warn')
		if (before.get(key(state)) !== said(state)) return tag('changed from the page before', 'warn')
	}
	const isMany = scopesOf(screen.settings).length > 1
	const row = (state, isGone) => {
		const marked = isGone ? tag('not on this page any more', 'warn') : mark(state)
		return [
			el('dt', {}, link(state.field), isMany && [' ', quiet('in ', state.scope ? link(state.scope) : 'no scope')]),
			el('dd', { class: marked && 'changed' }, !isGone && field(screen, state), marked && el('div', {}, marked)),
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
			: el('p', { class: 'quiet' }, 'No fact holds for it on this page.'),
	)
}

function field(screen, state) {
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
			moments(screen, fact.recording),
		)
	return [
		state.disagree && state.rule_set && tag('disagreement', 'warn'),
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
			el('div', {}, tag('rule not usable', 'warn'), ' the view names no single rule that can read this field'),
		state.history_dropped && el('div', {}, tag('history dropped', 'warn'), ' earlier facts of this field were dropped'),
	]
}

/**
 * Who removed the fact that this datum ended or withdrew, or nothing when it is a correction. A removal (`fact remove`)
 * replaces the fact and ends it at its own recording, or, in a field that keeps what has ended, withdraws it.
 */
function removedBy(datum) {
	const { replaces, withdraws } = datum.connects
	const atOnce = replaces && datum.connects['ends at']?.[0] === datum.recording?.id
	return withdraws || atOnce ? datum.recording.by : undefined
}

/** That an attached datum holds no longer: removed, by whom, or else corrected, by what. */
function changed(one, correctors) {
	const removal = one.corrected_by.find((id) => correctors.get(id))
	if (removal)
		return el('span', {}, tag('removed', 'bad'), ' by ', link(correctors.get(removal)), ', ', link(removal, removal))
	return el(
		'span',
		{},
		tag('corrected', 'bad'),
		' by ',
		one.corrected_by.map((id) => [link(id, id), ' ']),
	)
}

function group(screen, role, answers, correctors, further) {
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
				one.corrected && changed(one, correctors),
			),
			connects(one, [role]),
			el('div', { class: 'links' }, recording(one.recording), moments(screen, one.recording)),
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
