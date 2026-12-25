// What to do when no view is in use.

import { write } from './address.js'
import { el } from './show.js'

export function noView(screen) {
	if (!screen.views.length) {
		return [
			el('h1', {}, 'A view is needed'),
			el(
				'p',
				{},
				'A view says whose datums count and how fields are read. This store has none yet. To set one up, run:',
			),
			el('p', { class: 'id' }, 'dna view new <name> --by <your name>'),
		]
	}
	const choose = (one) =>
		el(
			'li',
			{},
			el('a', { href: write({ ...screen, settings: { ...screen.given, view: one.id } }) }, one.name ?? one.id),
		)
	return [
		el('h1', {}, 'Choose a view'),
		el('p', {}, 'A view says whose datums count and how fields are read. This store has several, and none is chosen.'),
		el('ul', {}, screen.views.map(choose)),
	]
}
