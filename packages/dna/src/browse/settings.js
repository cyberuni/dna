// The view in use and the four settings, always in sight, also the ones left at their default.

import { asked, read, scopesOf, write } from './address.js'
import { ask } from './ask.js'
import { el, know, link, nameOf } from './show.js'

const bar = document.getElementById('settings')
let shown = {}

const IDENTITY = /^[^/\s]+\/\d+$/

export function draw(screen, kind) {
	const { given, settings, views } = screen
	shown = given
	bar.hidden = !kind.settings || !views.length
	if (bar.hidden) return bar.replaceChildren()
	const go = (change) => {
		const next = write({ ...screen, settings: { ...given, ...change } })
		if (next !== location.hash) location.hash = next
	}
	const field = (name, label, control, ...hint) => {
		control.id = `set-${name}`
		control.setAttribute('aria-describedby', `hint-${name} wrong-${name}`)
		return el(
			'div',
			{},
			el('label', { for: control.id }, label),
			control,
			el('span', { class: 'hint', id: `hint-${name}` }, ...hint),
			el('span', { class: 'wrong', id: `wrong-${name}`, role: 'alert' }),
		)
	}
	const input = (name, stands) =>
		el('input', { value: given[name], placeholder: stands, autocomplete: 'off', spellcheck: 'false' })
	const chosen = views.find((one) => one.id === settings.view || one.name === settings.view)
	const view = el(
		'select',
		{ onchange: () => go({ view: view.value }) },
		!chosen && el('option', { value: settings.view ?? '' }, settings.view ?? 'Choose one'),
		views.map((one) => el('option', { value: one.id, selected: one === chosen }, one.name ?? one.id)),
	)
	const fields = [field('view', 'View in use', view, views.length === 1 ? 'The only one here' : '')]
	const controls = {}
	if (kind.settings === 'all') {
		const says = (name, stands) => (given[name] ? 'Leave it empty for the default' : `Default: ${stands}`)
		controls.recorded_by = input('recorded_by', 'now')
		controls.at = input('at', 'the present')
		controls.scopes = input('scopes', 'none')
		controls.viewpoints = input('viewpoints', 'the view’s')
		const viewpoints = el(
			'span',
			{},
			'Default: ',
			screen.viewpoints.length
				? screen.viewpoints.flatMap((id, at) => (at ? [', ', link(id)] : [link(id)]))
				: 'those the view names',
		)
		fields.push(
			field(
				'recorded_by',
				'Recorded by',
				controls.recorded_by,
				IDENTITY.test(given.recorded_by) ? link(given.recorded_by) : says('recorded_by', 'now'),
			),
			field(
				'at',
				'World time',
				controls.at,
				IDENTITY.test(given.at) ? link(given.at) : says('at', 'the present, or the last point of a story'),
			),
			field(
				'scopes',
				'Scopes',
				controls.scopes,
				given.scopes
					? scopesOf(given).flatMap((id) => [IDENTITY.test(id) ? link(id) : id, ' '])
					: 'Default: facts that belong to no scope',
			),
			field(
				'viewpoints',
				'Viewpoints',
				controls.viewpoints,
				given.viewpoints && given.viewpoints !== 'every'
					? says('viewpoints')
					: given.viewpoints
						? 'Everyone counts'
						: viewpoints,
			),
			el('div', { class: 'do' }, el('button', {}, 'Apply')),
		)
		points(screen, controls, go)
	}
	bar.replaceChildren(
		el(
			'form',
			{
				onsubmit: (event) => {
					event.preventDefault()
					go(
						Object.fromEntries(
							Object.entries(controls).map(([name, control]) => [name, control.value.trim() || undefined]),
						),
					)
				},
			},
			fields,
		),
	)
	// The page of changes shows every change, whatever is set (R973).
	if (given.recorded_by && kind.settings === 'all') {
		bar.append(
			el(
				'p',
				{ class: 'note' },
				'This is a page of the past: only what was recorded by then. ',
				el('a', { href: write({ ...screen, settings: { ...given, recorded_by: undefined } }) }, 'Back to now'),
			),
		)
	}
}

/** In a story with a timeline of its own, its points are offered in their order. */
async function points(screen, controls, go) {
	const [scope, second] = scopesOf(screen.given)
	if (second || scope === 'none' || !screen.settings.view) return
	// The moment is what is being chosen, so it does not decide what is offered.
	const answer = await ask({ do: 'timeline', scope, asked: asked({ ...screen.settings, at: undefined }) }).catch(
		() => ({}),
	)
	if (!answer.points?.length || !screen.isCurrent()) return
	know(answer)
	const now = screen.given.at
	const choose = el(
		'select',
		{ id: 'set-at', 'aria-describedby': 'hint-at wrong-at', onchange: () => go({ at: choose.value || undefined }) },
		el('option', { value: '' }, 'the last point'),
		now && !answer.points.includes(now) && el('option', { value: now, selected: true }, nameOf(now)),
		answer.points.map((id) => el('option', { value: id, selected: id === now }, nameOf(id))),
	)
	controls.at.replaceWith(choose)
	controls.at = choose
}

const SETTING = {
	'not-on-timeline': 'at',
	'later-than-now': 'recorded_by',
	'not-a-view-yet': 'recorded_by',
	'not-a-view': 'view',
	'no-view': 'view',
}

/** Says the cause beside the setting that was refused, and gives the words for the page. */
export function refuse(error) {
	const named = ['at', 'recorded_by', 'scopes', 'viewpoints', 'view'].find((name) =>
		(shown[name] ?? '').split(',').some((one) => one.trim() && error.message.includes(one.trim())),
	)
	const setting = SETTING[error.cause] ?? (read().id && error.message.includes(read().id) ? undefined : named)
	const beside = setting && document.getElementById(`wrong-${setting}`)
	const words = error.message[0].toUpperCase() + error.message.slice(1) + '.'
	if (beside) beside.textContent = words
	return words
}
