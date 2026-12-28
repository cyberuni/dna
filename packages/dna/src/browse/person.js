// What this browser remembers of the person. Each start of DNA has another port, and only cookies are kept for all of them.

import { ask as askDna, Refused } from './ask.js'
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
	// biome-ignore lint/suspicious/noDocumentCookie: the Cookie Store API is not in every browser, and answers later
	document.cookie = `dna-${name}=${encodeURIComponent(JSON.stringify(value))}; Path=/; Max-Age=31536000; SameSite=Strict`
}

/** Who the person at this browser is in this store: an identity, or a new name until DNA made a datum for it. */
export const whoIs = (screen) => recall(`who-${screen.store}`)
export const isKnown = (who) => who.by.includes('/')

/** Fails when a new name is a word of DNA. DNA knows its words, and tells so when one is named as a person to count. */
export async function checkName(name) {
	try {
		await askDna({ do: 'threads', most: 1, asked: { all: true, only: [name] } })
	} catch (error) {
		// Any other name is no identity, so it is refused too. That is how a new name should be.
		if (!(error instanceof Refused) || error.cause === 'not-a-person') throw error
	}
	// What a capture holds is not checked by DNA, and only its own names begin so (store#R1279).
	if (/^dna(_[^\s:]*)?:\S/i.test(name))
		throw new Refused({ cause: 'not-a-name', message: `“${name}” begins as only the names of DNA itself do` })
}

/** Says who the person is, and lets them choose. `alone` stands under the choice and can say more. */
export function chooser(screen, { as, changed, alone = () => [] }) {
	const place = el('p', {})
	const what = el('div', { role: 'alert' })
	const keep = (who) => remember(`who-${screen.store}`, who)
	function choice() {
		const known = el(
			'select',
			{ id: 'known' },
			el('option', { value: '' }, 'Choose…'),
			screen.includes.map((id) => el('option', { value: id }, nameOf(id))),
		)
		const other = el('input', { id: 'other', autocomplete: 'off', placeholder: 'A new name, or an identity' })
		const set = async () => {
			const id = known.value || other.value.trim()
			if (!id) return ask()
			what.replaceChildren()
			try {
				if (!isKnown({ by: id })) await checkName(id)
			} catch (error) {
				const why = error instanceof Refused ? error.message : 'DNA did not answer'
				return what.replaceChildren(note('bad', `${why}. Nothing was kept.`))
			}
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
		const who = whoIs(screen)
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
