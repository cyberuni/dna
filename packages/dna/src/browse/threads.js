// The threads, the one with the newest message first.

import { asked, scopesOf, write } from './address.js'
import { ask } from './ask.js'
import { moments } from './moments.js'
import { el, fill, know, link, nameOf, quiet, time } from './show.js'

export const settings = 'all'
export const needsInstance = true

export async function open(view) {
	let most = 50
	const parts = el('div')
	const more = el(
		'button',
		{
			type: 'button',
			hidden: true,
			onclick: () => {
				most += 50
				refresh()
			},
		},
		'Show more threads',
	)

	async function refresh() {
		const answer = await ask({ do: 'threads', most, asked: asked(view.settings) })
		if (!view.isCurrent()) return
		know(answer)
		more.hidden = !answer.answers.some((one) => one.more)
		fill(
			parts,
			answer.answers.map((one) => [one.scope ?? 'none', one, () => scope(view, one, answer.answers.length > 1)]),
		)
		if (!parts.isConnected) view.main.replaceChildren(el('h1', {}, 'Threads'), parts, more)
	}
	await refresh()
	return { refresh, followsTime: !view.settings.at }
}

function scope(view, { scope, threads }, isNamed) {
	const item = (one) =>
		el(
			'li',
			{ class: 'card' },
			el(
				'div',
				{ class: 'line' },
				el(
					'a',
					{
						href: write({
							page: 'thread',
							id: one.id,
							settings: {
								...view.given,
								scopes: scopesOf(view.given).length > 1 ? (scope ?? undefined) : view.given.scopes,
							},
						}),
						dir: 'auto',
					},
					nameOf(one.id),
				),
				quiet('newest message ', time(one.recording.at), ' by ', link(one.recording.by)),
				moments(view, one.recording),
			),
		)
	return el(
		'section',
		{},
		isNamed && el('h2', {}, scope ? link(scope) : 'In no scope'),
		threads.length
			? el('ol', { class: 'plain' }, threads.map(item))
			: el(
					'p',
					{},
					'There is no thread here. A set becomes a thread when a message with a text is made a member of it.',
				),
	)
}
