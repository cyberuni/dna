// A thread: its messages in order, and a place to post.

import { asked, scopesOf, write } from './address.js'
import { ask, Lost, Refused } from './ask.js'
import { recall, remember } from './person.js'
import { content, el, fill, know, link, nameOf, note, quiet, say, tag, time } from './show.js'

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
			fields: ['text'],
			part: { from: 'last', most },
			asked: asked(view.settings),
		})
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
				messages.map((message) => [message.membership + message.id, message, () => item(message)]),
			)
			none.hidden = messages.length > 0
		})
		if (isFirst) view.main.replaceChildren(title, earlier, parts, post)
		const newest = answer.sets.map((one) => one.members[0]?.id).join()
		if (last !== undefined && newest !== last) say('A new message')
		if (isFirst || (atEnd && newest !== last)) scrollTo(0, document.documentElement.scrollHeight)
		last = newest
	}
	await refresh()
	return { refresh, followsTime: !view.settings.recorded_by && !view.settings.at }
}

function item(message) {
	const state = message.state[0]
	const facts = state?.facts ?? []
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
	)
}

function compose(view, scopes, posted) {
	const { given } = view
	if (given.recorded_by)
		return cannot('Nothing can be posted in a view of the past. ', { ...given, recorded_by: undefined }, 'Go to now')
	if (scopes.length > 1) {
		return cannot(
			'This view asks about more than one scope, so a message would not know where it belongs. ',
			{ ...given, scopes: scopes.find((one) => one !== 'none') },
			'Read one scope',
		)
	}
	function cannot(why, settings, label) {
		return el('p', { class: 'note' }, why, el('a', { href: write({ ...view, settings }) }, label))
	}
	const key = `who-${view.store}`
	let who = recall(key)
	const area = el('textarea', { id: 'say', required: true })
	const direct = el('input', { type: 'checkbox', id: 'direct' })
	const send = el('button', { class: 'main' }, 'Post')
	const as = el('p', {})
	const what = el('div', { role: 'alert' })

	function person() {
		if (!who) {
			const choose = el(
				'select',
				{ id: 'known' },
				el('option', { value: '' }, 'Choose…'),
				view.voices.map((id) => el('option', { value: id }, nameOf(id))),
			)
			const other = el('input', { id: 'other', autocomplete: 'off', placeholder: 'A new name, or an identity' })
			const set = () => {
				const id = choose.value || other.value.trim()
				if (!id) return what.replaceChildren(note('bad', 'Say who you are first. Nothing was posted.'))
				who = { by: id, name: choose.value ? nameOf(id) : id }
				remember(key, who)
				what.replaceChildren()
				person()
				area.focus()
			}
			return as.replaceChildren(
				'Who are you? ',
				el('label', { for: 'known', class: 'hidden' }, 'Someone the store knows'),
				choose,
				' or ',
				el('label', { for: 'other', class: 'hidden' }, 'A new name, or an identity'),
				other,
				' ',
				el('button', { type: 'button', onclick: set }, 'This is me'),
			)
		}
		const counted =
			view.settings.voices === 'every' ||
			(view.settings.voices ? view.settings.voices.split(',').map((one) => one.trim()) : view.voices).includes(who.by)
		as.replaceChildren(
			'Posting as ',
			el('strong', { dir: 'auto' }, who.name),
			' ',
			el(
				'button',
				{
					type: 'button',
					onclick: () => {
						who = undefined
						person()
					},
				},
				'Change',
			),
			...(counted
				? []
				: [
						note(
							'',
							'This view does not count what this person says, so it will not show the message. ',
							el('a', { href: write({ ...view, settings: { ...given, voices: 'every' } }) }, 'Count everyone'),
						),
					]),
		)
	}
	person()

	return el(
		'form',
		{
			class: 'compose',
			onsubmit: async (event) => {
				event.preventDefault()
				if (send.disabled) return
				if (!who) return what.replaceChildren(note('bad', 'Say who you are first. Nothing was posted.'))
				if (!area.value.trim()) return what.replaceChildren(note('bad', 'Write something first.'))
				send.disabled = true
				what.replaceChildren()
				const scope = scopes[0] === 'none' ? undefined : scopes[0]
				try {
					const told = await ask({
						do: 'post',
						thread: view.id,
						text: area.value,
						direction: direct.checked,
						by: who.by,
						claimed_in: scope,
					})
					// A new person is known by identity from now on.
					if (who.by !== told.by) remember(key, (who = { by: told.by, name: who.name }))
					area.value = ''
					direct.checked = false
					person()
					say('Posted')
					await posted()
				} catch (error) {
					const why =
						error instanceof Refused
							? `Not posted. ${error.message}.`
							: error instanceof Lost
								? 'DNA did not answer, so it is not known whether this was posted. Look at the thread before you post it again.'
								: 'Something failed on this page. Look at the thread before you post it again.'
					what.replaceChildren(note('bad', why))
					if (!(error instanceof Refused || error instanceof Lost)) console.error(error)
				} finally {
					send.disabled = false
				}
			},
		},
		el('h2', {}, 'Post a message'),
		as,
		el('label', { for: 'say' }, 'Message'),
		area,
		el('p', {}, direct, ' ', el('label', { for: 'direct' }, 'This is a direction: agents are to act on it')),
		send,
		what,
	)
}
