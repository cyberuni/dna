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

/**
 * Who a person is that may have been typed as a name: the one who has that name or alias, in whichever view, or else the
 * same, for somebody new. It is looked up as `post` does. Fails when several have it, or when it can be the name of nobody.
 */
export async function found(who) {
	if (isKnown(who)) return who
	// This records nothing. It is refused as a post by this name would be, and the view needs a name that is free.
	await askDna({ do: 'new-view', name: crypto.randomUUID(), by: who.by, include: [], only_tell: true })
	const asked = { all: true }
	const [named, alias] = await Promise.all([
		askDna({ do: 'named', name: who.by, or_content: true, asked }),
		askDna({ do: 'alias', alias: who.by, asked }),
	])
	// There are several here only when they were merged, and then they are one.
	const by = named.datums[0] ?? alias.datums.find((id) => id.includes('/'))
	return by ? { ...who, by } : who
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
			let who
			try {
				who = await found({ by: id, name: known.value ? nameOf(id) : id })
			} catch (error) {
				const why = error instanceof Refused ? error.message : 'DNA did not answer'
				return what.replaceChildren(note('bad', `${why}. Nothing was kept.`))
			}
			keep(who)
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
