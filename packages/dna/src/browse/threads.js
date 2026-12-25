// The threads, the one with the newest message first.

import { asked, scopesOf, write } from './address.js'
import { ask } from './ask.js'
import { CHANGED } from './marks.js'
import { moments } from './moments.js'
import { el, fill, know, link, nameOf, quiet, tag, time } from './show.js'

export const settings = 'all'
export const needsView = true

export async function open(screen) {
	let most = 50
	/** The name of each thread when it was first shown here, to tell what another setting changes (R627). */
	const names = {}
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
		const answer = await ask({ do: 'threads', most, asked: asked(screen.settings) })
		if (!screen.isCurrent()) return
		know(answer)
		for (const { threads } of answer.answers) for (const { id } of threads) names[id] ??= nameOf(id)
		const isRenamed = (id) => screen.before?.[id] !== undefined && screen.before[id] !== names[id]
		more.hidden = !answer.answers.some((one) => one.more)
		fill(
			parts,
			answer.answers.map((one) => [
				one.scope ?? 'none',
				one,
				() => scope(screen, one, answer.answers.length > 1, isRenamed),
			]),
		)
		if (!parts.isConnected) screen.main.replaceChildren(el('h1', {}, 'Threads'), parts, more)
	}
	await refresh()
	return { refresh, state: () => names, followsTime: !screen.settings.at }
}

function scope(screen, { scope, threads }, isNamed, isRenamed) {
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
								...screen.given,
								scopes: scopesOf(screen.given).length > 1 ? (scope ?? undefined) : screen.given.scopes,
							},
						}),
						dir: 'auto',
					},
					nameOf(one.id),
				),
				isRenamed(one.id) && tag(CHANGED, 'warn'),
				quiet('newest message ', time(one.recording.at), ' by ', link(one.recording.by)),
				moments(screen, one.recording),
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
