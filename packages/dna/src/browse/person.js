// What this browser remembers of the person. Each start of DNA has another port, and only cookies are kept for all of them.

import { el, nameOf, note } from './show.js'

export function recall(name) {
	const found = document.cookie.split('; ').find((one) => one.startsWith(`dna-${name}=`))
	try {
		return found && JSON.parse(decodeURIComponent(found.slice(found.indexOf('=') + 1)))
	} catch {
		return undefined
	}
}

export function remember(name, value) {
	document.cookie = `dna-${name}=${encodeURIComponent(JSON.stringify(value))}; Path=/; Max-Age=31536000; SameSite=Strict`
}

/** Who the person at this browser is in this store: an identity, or a new name until DNA made a datum for it. */
export const whoIs = (view) => recall(`who-${view.store}`)
export const isKnown = (who) => who.by.includes('/')

/** Says who the person is, and lets them choose. `alone` stands under the choice and can say more. */
export function chooser(view, { as, changed, alone = () => [] }) {
	const place = el('p', {})
	const what = el('div', { role: 'alert' })
	const keep = (who) => remember(`who-${view.store}`, who)
	function choice() {
		const known = el(
			'select',
			{ id: 'known' },
			el('option', { value: '' }, 'Choose…'),
			view.voices.map((id) => el('option', { value: id }, nameOf(id))),
		)
		const other = el('input', { id: 'other', autocomplete: 'off', placeholder: 'A new name, or an identity' })
		const set = () => {
			const id = known.value || other.value.trim()
			if (!id) return ask()
			keep({ by: id, name: known.value ? nameOf(id) : id })
			draw()
			changed(true)
		}
		return [
			'Who are you? ',
			el('label', { for: 'known', class: 'hidden' }, 'Someone the store knows'),
			known,
			' or ',
			el('label', { for: 'other', class: 'hidden' }, 'A new name, or an identity'),
			other,
			' ',
			el('button', { type: 'button', onclick: set }, 'This is me'),
		]
	}
	function draw() {
		const who = whoIs(view)
		what.replaceChildren()
		if (!who) return place.replaceChildren(...choice())
		const change = () => {
			keep(null)
			draw()
			changed(false)
		}
		place.replaceChildren(
			as,
			' ',
			el('strong', { dir: 'auto' }, who.name),
			' ',
			el('button', { type: 'button', onclick: change }, 'Change'),
			...alone(who),
		)
	}
	/** Asks for it where something needs it. */
	function ask() {
		what.replaceChildren(note('bad', 'Say who you are first. Nothing was kept.'))
	}
	draw()
	return { nodes: [place, what], ask, draw, keep }
}
