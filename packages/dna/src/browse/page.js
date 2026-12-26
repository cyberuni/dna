// Shows the page that the address names, and keeps it current.

import { read, write } from './address.js'
import { ask, Lost, Refused } from './ask.js'
import * as changes from './changes.js'
import * as datum from './datum.js'
import * as inbox from './inbox.js'
import { recall, remember } from './person.js'
import * as settings from './settings.js'
import { el, forget, know, link, note, say } from './show.js'
import * as thread from './thread.js'
import * as threads from './threads.js'
import { noView } from './view.js'

const PAGES = { changes, threads, thread, datum, inbox }
const main = document.getElementById('main')
const at = (id) => document.getElementById(id)

let current
/** The mark of the store, with which each identity in it begins. */
const about = ask({ do: 'about' }).then(
	(answer) => answer.store,
	() => undefined,
)
let turn = 0

/** Draws a part again. When the keyboard was in it, it goes to what is in the same place now, or else to the page. */
function redraw(part, change) {
	const { activeElement } = document
	const isInside = part.contains(activeElement)
	change()
	if (!isInside) return
	const same = !part.hidden && activeElement.id && at(activeElement.id)
	;(same || main).focus({ preventScroll: true })
}

/** Shows this in place of the page. */
const put = (...nodes) => redraw(main, () => main.replaceChildren(...nodes))

async function show() {
	const mine = ++turn
	const isCurrent = () => mine === turn
	const address = read()
	const before = current?.is === `${address.page} ${address.id}` ? current.state?.() : undefined
	current?.close?.()
	current = undefined
	const wrong = Object.values(address.wrong)
	const kind = PAGES[address.page]
	for (const page of ['changes', 'threads', 'inbox']) {
		const { view } = address.settings
		// The inbox takes no other setting.
		at(`to-${page}`).href = write({ page, settings: page === 'inbox' ? { view } : address.settings })
		at(`to-${page}`).toggleAttribute(
			'aria-current',
			address.page === page || (page === 'threads' && address.page === 'thread'),
		)
	}
	if (wrong.length || !kind || (kind.needsId && !address.id)) {
		redraw(at('settings'), () => (at('settings').hidden = true))
		if (!wrong.length) wrong.push('There is no such page.')
		return put(el('h1', {}, 'This address cannot be shown'), ...wrong.map((why) => note('bad', why)))
	}
	put(el('p', { class: 'quiet' }, 'Loading…'))
	try {
		const [{ views }, store] = await Promise.all([ask({ do: 'views' }), about])
		if (!isCurrent()) return
		forget()
		// The only view is the one in use. With several, the person chooses.
		const view = address.settings.view ?? (views.length === 1 ? views[0].id : undefined)
		const used = { ...address.settings, view }
		const screen = { ...address, settings: used, given: address.settings, views, before, store, isCurrent, main }
		screen.includes = views.find((one) => one.id === view || one.name === view)?.includes ?? []
		// The settings are shown by name too. One that cannot be read is refused by the page itself.
		const mentioned = [
			...screen.includes,
			...Object.values(address.settings)
				.flatMap((one) => one.split(','))
				.map((one) => one.trim())
				.filter((one) => one.includes('/')),
		]
		if (mentioned.length)
			await ask({ do: 'get', ids: mentioned, view }).then(know, (error) => {
				if (!(error instanceof Refused)) throw error
			})
		if (!isCurrent()) return
		redraw(at('settings'), () => settings.draw(screen, kind))
		if (!view && kind.needsView) return put(...noView(screen))
		const opened = await kind.open(screen)
		if (!isCurrent()) return opened?.close?.()
		current = { ...opened, is: `${address.page} ${address.id}`, busy: Boolean(opened?.first), next: 0 }
		if (opened?.first) await settle(current, opened.first)
	} catch (error) {
		if (isCurrent()) failed(error)
	}
}

function failed(error) {
	if (error instanceof Refused) {
		put(el('h1', {}, 'DNA cannot answer this'), note('bad', settings.refuse(error)))
	} else {
		if (!(error instanceof Lost)) console.error(error)
		put(el('h1', {}, 'This page could not be loaded'), note('bad', error.message))
	}
}

async function refresh(news) {
	const screen = current
	if (!screen?.refresh) return
	if (screen.busy) {
		if (news) screen.again = news
		return
	}
	screen.busy = true
	await settle(screen, screen.refresh(news))
}

/** Waits for a page that reads. One that takes long is read less often, so it does not keep DNA busy. */
async function settle(screen, reading) {
	const since = performance.now()
	try {
		await reading
	} catch (error) {
		if (screen === current && error instanceof Refused) failed(error)
		else if (!(error instanceof Lost)) console.error(error)
	}
	const took = performance.now() - since
	screen.next = performance.now() + 4 * took
	if (took > 300) await new Promise((done) => setTimeout(done, took))
	screen.busy = false
	if (screen.again && screen === current) {
		const again = screen.again
		screen.again = undefined
		refresh(again)
	}
}

/** Hears of every change. A line that broke goes on from the same point, so nothing between is missed. */
async function listen() {
	let after = 'now'
	for (;;) {
		try {
			const told = await ask({ do: 'changes', after, most: 100, within: 1 }, after === 'now' ? 0 : 5000)
			after = told.point
			if (told.changes.length) refresh(told.changes)
		} catch (error) {
			await new Promise((done) => setTimeout(done, 1000))
			if (!(error instanceof Lost)) console.error(error)
		}
	}
}

// A fact also begins or ends to hold when nothing is recorded.
setInterval(
	() => document.visibilityState === 'visible' && current?.followsTime && performance.now() > current.next && refresh(),
	1500,
)

function theme(chosen) {
	const machine = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
	const now = chosen ?? machine
	document.documentElement.dataset.theme = now
	at('theme').textContent = now === 'dark' ? 'Use light' : 'Use dark'
	at('theme').onclick = () => {
		const other = now === 'dark' ? 'light' : 'dark'
		// Back to what the machine says is no choice any more.
		remember('theme', other === machine ? null : other)
		theme(other === machine ? undefined : other)
	}
}
theme(recall('theme') ?? undefined)
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => theme(recall('theme') ?? undefined))

at('skip').addEventListener('click', (event) => {
	event.preventDefault()
	main.focus()
})

at('find').addEventListener('submit', async (event) => {
	event.preventDefault()
	const wanted = at('find-text').value.trim()
	if (!wanted) return
	const { settings: given } = read()
	const go = (id) => {
		const from = location.href
		location.hash = write({ page: 'datum', id, settings: given })
		// The browser does not tell of a move to where the person is already.
		if (location.href === from) show()
	}
	// What is found is shown there. Whoever goes back to the search from now on stays in it.
	main.focus({ preventScroll: true })
	const mine = ++turn
	// The person looked for something else since, or opened another page.
	const isLate = () => mine !== turn
	current = undefined
	const store = await about
	if (isLate()) return
	if (wanted.startsWith(`${store}/`) && /^\d+$/.test(wanted.slice(store.length + 1))) return go(wanted)
	try {
		const { views } = await ask({ do: 'views' })
		if (isLate()) return
		const view = given.view ?? (views.length === 1 ? views[0].id : undefined)
		if (!view) return put(...noView({ page: 'changes', views, given }))
		const { recorded_by, only } = given
		const asked = { view, recorded_by, only: only === 'every' ? only : only?.split(',') }
		const answer = await ask({ do: 'alias', alias: wanted, asked })
		if (isLate()) return
		know(answer)
		if (answer.datums.length === 1) return go(answer.datums[0])
		if (answer.datums.length) {
			return put(
				el('h1', {}, `“${wanted}” leads to ${answer.datums.length} datums`),
				el(
					'ul',
					{},
					answer.datums.map((id) => el('li', {}, link(id), ' ', el('span', { class: 'id' }, id))),
				),
			)
		}
		// It may be an identity after all: of another store, or a word of the vocabulary.
		const why = await ask({ do: 'get', ids: [wanted] }).then(
			() => undefined,
			(error) => error,
		)
		if (isLate()) return
		if (!why) return go(wanted)
		const other = why.cause === 'another-store' ? ' It looks like an identity from another store.' : ''
		put(el('h1', {}, 'Nothing found'), note('', `Nothing has the alias “${wanted}”.${other}`))
		say('Nothing found')
	} catch (error) {
		if (!isLate()) failed(error)
	}
})

addEventListener('hashchange', () => {
	// The page changes under the reader, as it does when a link is followed. The keyboard moves at once and not when all of
	// the page was read, because by then the person may be typing somewhere.
	if (document.activeElement !== at('find-text')) main.focus({ preventScroll: true })
	show()
})
// What was found is shown without a new address, so a link can lead to the one that is there already.
document.addEventListener('click', (event) => {
	const isPlain = event.button === 0 && !(event.ctrlKey || event.metaKey || event.shiftKey || event.altKey)
	const to = event.target.closest?.('a[href]')
	// A page that is shown stays as it is, with what the person typed in it.
	if (current || !isPlain || event.defaultPrevented || to?.id === 'skip' || to?.href !== location.href) return
	event.preventDefault()
	main.focus({ preventScroll: true })
	show()
})
show()
listen()
