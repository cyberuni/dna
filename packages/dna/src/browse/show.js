// Makes the parts of a page. What the store holds only ever becomes text, never a part of the page.

import { read, write } from './address.js'

const LONG = 10_000

export function el(tag, about = {}, ...inside) {
	const made = document.createElement(tag)
	for (const [name, value] of Object.entries(about)) {
		if (value === undefined || value === null || value === false) continue
		if (name.startsWith('on')) made.addEventListener(name.slice(2), value)
		else if (name === 'class') made.className = value
		else made.setAttribute(name, value === true ? '' : value)
	}
	made.append(
		...inside.flat(Number.POSITIVE_INFINITY).filter((one) => one !== null && one !== undefined && one !== false),
	)
	return made
}

export const tag = (text, kind = '') => el('span', { class: `tag ${kind}` }, text)
export const quiet = (...inside) => el('span', { class: 'quiet small' }, ...inside)
export const note = (kind, ...inside) => el('p', { class: `note ${kind}` }, ...inside)

let names = Object.create(null)
/** Names that an answer brought. They belong to the settings of that answer. */
export const know = (answer) => {
	for (const [id, name] of Object.entries(answer.names ?? {}))
		names[id] = answer.removed?.[id] ? `${name} (removed)` : name
}
export const forget = () => (names = Object.create(null))
export const nameOf = (id) => names[id] ?? id

export function link(id, says = nameOf(id)) {
	const { settings } = read()
	return el('a', { href: write({ page: 'datum', id, settings }), title: id, dir: 'auto' }, says)
}

/** A role is shown as it is written in a datum, and leads to the word of DNA that it is. */
export const linkRole = (role) => link(role.includes('/') ? role : `dna:${role}`, nameOf(role))

const zone = { dateStyle: 'medium', timeStyle: 'medium' }
export function time(at) {
	const date = new Date(at)
	return el('time', { datetime: at, title: at }, Number.isNaN(+date) ? at : date.toLocaleString(undefined, zone))
}

export function text(whole) {
	if (whole === '') return tag('empty text')
	if (whole.length <= LONG) return el('span', { class: 'text', dir: 'auto' }, whole)
	const shown = el('span', { class: 'text', dir: 'auto' }, whole.slice(0, LONG))
	const more = el(
		'button',
		{
			type: 'button',
			onclick: () => {
				shown.textContent = whole
				more.remove()
			},
		},
		`This is not the whole text. Show all ${whole.length.toLocaleString()} characters`,
	)
	return el('span', {}, shown, ' ', more)
}

export function content(datum) {
	if (datum.gone === 'dropped') return tag('dropped', 'bad')
	if (datum.gone)
		return tag(datum.erasure === 'pending' ? 'erased, and the erasure is not finished yet' : 'erased', 'bad')
	const said = datum.content
	if (said === null || said === undefined) return tag('no content')
	if (typeof said === 'string') return text(said)
	return el('span', {}, String(said), ' ', quiet(typeof said === 'number' ? 'number' : 'true or false'))
}

/** What a datum connects, by role. */
export function connects(datum, without = []) {
	const roles = Object.entries(datum.connects).filter(([role]) => !without.includes(role))
	return roles.map(([role, all]) => el('div', { class: 'links' }, linkRole(role), ': ', shortList(all)))
}

function shortList(all) {
	const links = (some) => some.flatMap((id, at) => (at ? [', ', link(id)] : [link(id)]))
	const first = el('span', {}, links(all.slice(0, 20)))
	if (all.length <= 20) return first
	const more = el(
		'button',
		{ type: 'button', onclick: () => first.replaceChildren(...links(all)) || more.remove() },
		`Show all ${all.length}`,
	)
	return [first, ' ', more]
}

/** The views that include a datum, and who took it out of the view in use and when. The datum was asked for with `views_too`. */
export function ofViews(datum) {
	const { included_in = [], excluded_at, excluded_by } = datum
	return [
		included_in.length > 0 && el('p', {}, 'Included in ', shortList(included_in)),
		excluded_at &&
			el(
				'p',
				{},
				tag('taken out of this view', 'warn'),
				excluded_by && [' by ', link(excluded_by)],
				', ',
				time(excluded_at),
			),
	]
}

export function recording(by) {
	if (!by) return quiet('part of the starting vocabulary')
	return el(
		'span',
		{ class: 'small' },
		link(by.by),
		', ',
		link(by.id, time(by.at)),
		by.from && [' from ', link(by.from)],
		by.why && [' because of ', link(by.why)],
	)
}

/**
 * Puts nodes into a parent, and keeps the ones whose key and data are the same. So the keyboard stays where it is,
 * and a text that somebody selected stays selected.
 */
export function fill(parent, parts) {
	const before = new Map([...parent.children].map((child) => [child.dataset.key, child]))
	const nodes = parts.map(([key, data, draw]) => {
		// A thing that got another name is drawn again too.
		const said =
			JSON.stringify(data, (_, one) => (typeof one === 'string' && one in names ? `${one} ${names[one]}` : one)) ?? ''
		const old = before.get(key)
		if (old && old.said === said) return old
		const made = draw()
		made.dataset.key = key
		made.said = said
		return made
	})
	// What a person opened stays open in a part that is drawn again, and the keyboard stays on the same words.
	const redrawn = nodes.map((node) => [before.get(node.dataset.key), node]).filter(([old, node]) => old && old !== node)
	const focused = redrawn.find(([old]) => old.contains(document.activeElement))
	const same = (one) => `${one.tagName} ${one.closest('[data-of]')?.dataset.of} ${one.textContent}`
	const wanted = focused && same(document.activeElement)
	for (const [old, node] of redrawn) {
		const open = new Set([...old.querySelectorAll('details[open][data-of]')].map((one) => one.dataset.of))
		for (const one of open.size ? node.querySelectorAll('details[data-of]') : []) one.open = open.has(one.dataset.of)
	}
	nodes.forEach((node, at) => {
		if (parent.children[at] !== node) parent.insertBefore(node, parent.children[at] ?? null)
	})
	while (parent.children.length > nodes.length) parent.lastElementChild.remove()
	const next = focused && [...focused[1].querySelectorAll('a, button, summary')].find((one) => same(one) === wanted)
	next?.focus({ preventScroll: true })
}

export const say = (words) => (document.getElementById('said').textContent = words)
