// Leads from a recording to the same page as it was at that moment, or just before it.

import { write } from './address.js'
import { ask } from './ask.js'
import { el, quiet } from './show.js'

const as = (view, recorded_by) => write({ ...view, settings: { ...view.given, recorded_by } })

export const thenLink = (view, by, words) => el('a', { href: as(view, by.id) }, words)

export function beforeButton(view, by, words) {
	const button = el(
		'button',
		{
			type: 'button',
			onclick: async () => {
				const { changes } = await ask({ do: 'recent', before: by.id, most: 1, within: 1 })
				if (!changes.length) return button.replaceWith(quiet('nothing was recorded before it'))
				location.hash = as(view, changes[0].point)
			},
		},
		words,
	)
	return button
}

/** Both, closed until the person asks, because a page can have hundreds of recordings. */
export const moments = (view, by) =>
	by &&
	el(
		'details',
		{ class: 'moments small', 'data-of': by.id },
		el('summary', {}, 'This page then'),
		thenLink(view, by, 'as of this recording'),
		' or ',
		beforeButton(view, by, 'before this recording'),
	)
