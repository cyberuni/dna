// A thread: its messages in order, and a place to post.

import { asked, scopesOf, write } from './address.js'
import { ask, unkept } from './ask.js'
import { chooser, whoIs } from './person.js'
import { content, el, fill, know, link, nameOf, note, quiet, say, tag, time } from './show.js'
import { markRead, waitingFor } from './waits.js'

export const settings = 'all'
export const needsInstance = true
export const needsId = true

const MOST = 100

export async function open(view) {
	let most = MOST
	let last
	const scopes = scopesOf(view.settings)
	const title = el('h1', { dir: 'auto' })
	const parts = el('div')
	const earlier = el(
		'button',
		{
			type: 'button',
			hidden: true,
			onclick: async () => {
				earlier.disabled = true
				most += MOST
				// What the person looks at stays where it is.
				const from = document.documentElement.scrollHeight - scrollY
				try {
					await refresh()
					scrollTo(0, document.documentElement.scrollHeight - from)
				} finally {
					earlier.disabled = false
				}
			},
		},
		'Show earlier messages',
	)
	const post = compose(view, scopes, () => refresh())

	async function refresh() {
		const answer = await ask({
			do: 'members',
			set: view.id,
			fields: ['text', 'awaits'],
			part: { from: 'last', most },
			asked: asked(view.settings),
		})
		// Few messages wait for anyone, and only of those is it asked whether they still do.
		for (const { members } of answer.sets) {
			for (const message of members) {
				if (!message.state.some((state) => state.field === 'awaits' && state.facts?.length)) continue
				message.waits = await waitingFor(message.id, asked(view.settings))
			}
		}
		if (!view.isCurrent()) return
		know(answer)
		if (last === undefined) know(await ask({ do: 'state', thing: view.id, field: 'name', asked: asked(view.settings) }))
		const isFirst = !parts.isConnected
		const atEnd = innerHeight + scrollY >= document.documentElement.scrollHeight - 80
		title.replaceChildren(link(view.id))
		earlier.hidden = !answer.sets.some((one) => one.more)
		fill(
			parts,
			answer.sets.map((one) => [
				one.scope ?? 'none',
				scopes.length,
				() =>
					el(
						'section',
						{},
						scopes.length > 1 && el('h2', {}, one.scope ? link(one.scope) : 'In no scope'),
						el('ol', { class: 'plain', 'aria-label': 'Messages, the newest last' }),
						el('p', {}, 'This thread has no message in this view.'),
					),
			]),
		)
		answer.sets.forEach((one, at) => {
			const [items, none] = [...parts.children[at].children].slice(-2)
			const messages = one.members.toReversed()
			fill(
				items,
				messages.map((message) => [
					message.membership + message.id,
					[message, whoIs(view)?.by, post.canAnswer],
					() => item(message, whoIs(view), post.canAnswer && post.reply),
				]),
			)
			none.hidden = messages.length > 0
		})
		if (isFirst) view.main.replaceChildren(title, earlier, parts, post.node)
		// The inbox counts the voices of the instance and the person, so the mark names a message that it knows.
		const me = whoIs(view)?.by
		const isCounted = ({ recording }) => recording.by === me || view.voices.includes(recording.by)
		post.shown(answer.sets[0]?.members.find(isCounted)?.id)
		const newest = answer.sets.map((one) => one.members[0]?.id).join()
		if (last !== undefined && newest !== last) say('A new message')
		if (isFirst || (atEnd && newest !== last)) scrollTo(0, document.documentElement.scrollHeight)
		last = newest
	}
	await refresh()
	return { refresh, followsTime: !view.settings.recorded_by && !view.settings.at }
}

function item(message, who, reply) {
	const state = message.state[0]
	const facts = state?.facts ?? []
	const isForMe = who && message.waits?.includes(who.by)
	const says = (fact) => {
		const earlier = [...(fact.connects.replaces ?? []), ...(fact.connects.follows ?? [])]
		return el(
			'div',
			{},
			content(fact),
			earlier.length > 0 && [' ', quiet('edited, before: ', link(earlier[0], 'the earlier text'))],
		)
	}
	const isDirection = message.types.includes('direction')
	return el(
		'li',
		{ class: `card${isDirection ? ' direction' : ''}` },
		el(
			'div',
			{ class: 'line' },
			el('strong', {}, link(message.recording.by)),
			quiet(link(message.id, time(message.recording.at))),
			isDirection && tag('direction', 'act'),
			message.connects.answers && quiet('answers ', link(message.connects.answers[0], 'this message')),
		),
		facts.length > 1 && [
			tag('disagreement', 'warn'),
			facts.map((fact) => el('div', { class: 'datum' }, link(fact.recording.by), ': ', says(fact))),
		],
		facts.length === 1 && [says(facts[0]), facts[0].in_doubt && tag('in doubt', 'warn')],
		!facts.length && content(message),
		message.waits?.length > 0 && [
			el(
				'div',
				{ class: 'links' },
				'waits for ',
				message.waits.flatMap((id, at) => (at ? [', ', link(id)] : [link(id)])),
			),
			isForMe && reply && el('button', { type: 'button', onclick: () => reply(message.id) }, 'Answer this'),
		],
	)
}

/** The place to post, to answer and to mark the thread as read. In some views it can do none of it, and says why. */
function compose(view, scopes, posted) {
	const { given } = view
	const cannot = (why, settings, label) => ({
		canAnswer: false,
		shown() {},
		node: el('p', { class: 'note' }, why, el('a', { href: write({ ...view, settings }) }, label)),
	})
	if (given.recorded_by)
		return cannot(
			'Nothing can be posted or marked in a view of the past. ',
			{ ...given, recorded_by: undefined },
			'Go to now',
		)
	if (scopes.length > 1) {
		return cannot(
			'This view asks about more than one scope, so a message would not know where it belongs, and nothing can be marked. ',
			{ ...given, scopes: scopes.find((one) => one !== 'none') },
			'Read one scope',
		)
	}
	const scope = scopes[0] === 'none' ? undefined : scopes[0]
	let answers
	let last
	const area = el('textarea', { id: 'say', required: true })
	const direct = el('input', { type: 'checkbox', id: 'direct' })
	const send = el('button', { class: 'main' }, 'Post')
	const mark = el('button', { type: 'button' }, 'Mark this thread as read')
	const what = el('div', { role: 'alert' })
	const to = el('p', { hidden: true })

	const everyone = () => view.settings.voices === 'every'
	const counted = (id) =>
		everyone() ||
		(view.settings.voices ? view.settings.voices.split(',').map((one) => one.trim()) : view.voices).includes(id)
	const who = chooser(view, {
		as: 'You are',
		changed(isChosen) {
			if (isChosen) area.focus()
			posted()
		},
		alone: ({ by }) =>
			counted(by)
				? []
				: [
						note(
							'',
							'This view does not count what this person says, so it will not show the message. ',
							el('a', { href: write({ ...view, settings: { ...given, voices: 'every' } }) }, 'Count everyone'),
						),
					],
	})

	const people = view.voices.map((id, at) => {
		const box = el('input', { type: 'checkbox', id: `for-${at}`, value: id })
		return [box, ' ', el('label', { for: box.id }, nameOf(id)), ' ']
	})
	const someone = el('input', { id: 'for-other', autocomplete: 'off', placeholder: 'An identity' })
	const waits = scope
		? el(
				'p',
				{ class: 'quiet small' },
				'In a view of one scope a message can wait for nobody, and the thread cannot be marked as read, because the inbox shows only what is in no scope.',
			)
		: el(
				'details',
				{},
				el('summary', {}, 'It waits for somebody'),
				el('p', {}, 'It then stays in the inbox of each of them until that person answers it, or deals with it.'),
				el('p', {}, people),
				el('p', {}, el('label', { for: 'for-other' }, 'Someone else '), someone),
			)
	const awaits = () => {
		const chosen = people.map(([box]) => box).filter((box) => box.checked)
		return [...chosen.map((box) => box.value), ...(someone.value.trim() ? [someone.value.trim()] : [])]
	}

	function reply(id) {
		answers = id
		to.hidden = !id
		const stop = el('button', { type: 'button', onclick: () => reply() }, 'Do not answer it')
		to.replaceChildren(...(id ? ['This answers ', link(id, 'the message that waits for you'), '. ', stop] : []))
		if (id) area.focus()
	}
	const known = (me, by) => {
		// A new person is known by identity from now on.
		if (me.by === by) return
		who.keep({ by, name: me.name })
		who.draw()
	}

	mark.addEventListener('click', async () => {
		const me = whoIs(view)
		if (!me) return who.ask()
		if (!last || mark.disabled) return
		mark.disabled = true
		what.replaceChildren()
		try {
			const { by } = await markRead(view.id, last, me, { instance: view.settings.instance })
			known(me, by)
			what.replaceChildren(note('', 'Marked as read. What comes from now on is new for you.'))
			say('Marked as read')
		} catch (error) {
			what.replaceChildren(note('bad', unkept(error, 'your inbox')))
		} finally {
			mark.disabled = false
		}
	})

	const node = el(
		'form',
		{
			class: 'compose',
			onsubmit: async (event) => {
				event.preventDefault()
				if (send.disabled) return
				const me = whoIs(view)
				if (!me) return who.ask()
				if (!area.value.trim()) return what.replaceChildren(note('bad', 'Write something first.'))
				send.disabled = true
				what.replaceChildren()
				try {
					const told = await ask({
						do: 'post',
						thread: view.id,
						text: area.value,
						direction: direct.checked,
						by: me.by,
						claimed_in: scope,
						answers,
						awaits: scope ? [] : awaits(),
					})
					known(me, told.by)
					area.value = ''
					direct.checked = false
					someone.value = ''
					for (const [box] of people) box.checked = false
					reply()
					say('Posted')
					await posted()
				} catch (error) {
					what.replaceChildren(note('bad', unkept(error, 'the thread')))
				} finally {
					send.disabled = false
				}
			},
		},
		el('h2', {}, 'Post a message'),
		who.nodes[0],
		to,
		el('label', { for: 'say' }, 'Message'),
		area,
		el('p', {}, direct, ' ', el('label', { for: 'direct' }, 'This is a direction: agents are to act on it')),
		waits,
		el('p', { class: 'line' }, send, !scope && mark),
		who.nodes[1],
		what,
	)
	return { node, canAnswer: true, reply, shown: (id) => (last = id) }
}
