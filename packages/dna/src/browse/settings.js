// The instance in use and the four settings, always in sight, also the ones left at their default.

import { asked, read, scopesOf, write } from './address.js'
import { ask } from './ask.js'
import { el, know, link, nameOf } from './show.js'

const bar = document.getElementById('settings')
let shown = {}

const IDENTITY = /^[^/\s]+\/\d+$/

export function draw(view, kind) {
	const { given, settings, instances } = view
	shown = given
	bar.hidden = !kind.settings || !instances.length
	if (bar.hidden) return bar.replaceChildren()
	const go = (change) => {
		const next = write({ ...view, settings: { ...given, ...change } })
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
	const chosen = instances.find((one) => one.id === settings.instance || one.name === settings.instance)
	const instance = el(
		'select',
		{ onchange: () => go({ instance: instance.value }) },
		!chosen && el('option', { value: settings.instance ?? '' }, settings.instance ?? 'Choose one'),
		instances.map((one) => el('option', { value: one.id, selected: one === chosen }, one.name ?? one.id)),
	)
	const fields = [field('instance', 'Instance in use', instance, instances.length === 1 ? 'The only one here' : '')]
	const controls = {}
	if (kind.settings === 'all') {
		const says = (name, stands) => (given[name] ? 'Leave it empty for the default' : `Default: ${stands}`)
		controls.recorded_by = input('recorded_by', 'now')
		controls.at = input('at', 'the present')
		controls.scopes = input('scopes', 'none')
		controls.voices = input('voices', 'the instance’s')
		const voices = el(
			'span',
			{},
			'Default: ',
			view.voices.length
				? view.voices.flatMap((id, at) => (at ? [', ', link(id)] : [link(id)]))
				: 'those the instance names',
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
				'voices',
				'Voices',
				controls.voices,
				given.voices && given.voices !== 'every' ? says('voices') : given.voices ? 'Everyone counts' : voices,
			),
			el('div', { class: 'do' }, el('button', {}, 'Apply')),
		)
		points(view, controls, go)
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
				'This is a view of the past: only what was recorded by then. ',
				el('a', { href: write({ ...view, settings: { ...given, recorded_by: undefined } }) }, 'Back to now'),
			),
		)
	}
}

/** In a story with a timeline of its own, its points are offered in their order. */
async function points(view, controls, go) {
	const [scope, second] = scopesOf(view.given)
	if (second || scope === 'none' || !view.settings.instance) return
	// The moment is what is being chosen, so it does not decide what is offered.
	const answer = await ask({ do: 'timeline', scope, asked: asked({ ...view.settings, at: undefined }) }).catch(
		() => ({}),
	)
	if (!answer.points?.length || !view.isCurrent()) return
	know(answer)
	const now = view.given.at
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
	'not-an-instance-yet': 'recorded_by',
	'not-an-instance': 'instance',
	'no-instance': 'instance',
}

/** Says the cause beside the setting that was refused, and gives the words for the page. */
export function refuse(error) {
	const named = ['at', 'recorded_by', 'scopes', 'voices', 'instance'].find((name) =>
		(shown[name] ?? '').split(',').some((one) => one.trim() && error.message.includes(one.trim())),
	)
	const setting = SETTING[error.cause] ?? (read().id && error.message.includes(read().id) ? undefined : named)
	const beside = setting && document.getElementById(`wrong-${setting}`)
	const words = error.message[0].toUpperCase() + error.message.slice(1) + '.'
	if (beside) beside.textContent = words
	return words
}
