// What to do when no instance is in use.

import { write } from './address.js'
import { el } from './show.js'

export function noInstance(view) {
	if (!view.instances.length) {
		return [
			el('h1', {}, 'An instance is needed'),
			el(
				'p',
				{},
				'An instance says whose datums count and how fields are read. This store has none yet. To set one up, run:',
			),
			el('p', { class: 'id' }, 'dna instance set-up <name> --by <your name>'),
		]
	}
	const choose = (one) =>
		el(
			'li',
			{},
			el('a', { href: write({ ...view, settings: { ...view.given, instance: one.id } }) }, one.name ?? one.id),
		)
	return [
		el('h1', {}, 'Choose an instance'),
		el(
			'p',
			{},
			'An instance says whose datums count and how fields are read. This store has several, and none is chosen.',
		),
		el('ul', {}, view.instances.map(choose)),
	]
}
