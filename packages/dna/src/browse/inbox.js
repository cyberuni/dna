// What waits for one person: first the messages that wait for them, then the threads they have not read to the end.

import { write } from './address.js'
import { ask, unkept } from './ask.js'
import { chooser, isKnown, whoIs } from './person.js'
import { content, el, fill, know, link, nameOf, note, quiet, say, tag, time } from './show.js'
import { answer, dealWith, MOST, markRead, unread, waiting, whole } from './waits.js'

export const settings = 'view'
export const needsView = true

export async function open(screen) {
	const parts = el('div')
	const explains = el('p', { class: 'quiet small' })
	/** What was typed, and what went wrong, by message or thread. They outlive a card that is drawn again. */
	const drafts = new Map()
	const told = new Map()
	let turn = 0

	const who = chooser(screen, {
		as: 'What waits for',
		changed: () => refresh(),
	})
	/** The person counts here, also when the schema does not name them. */
	const asking = (me) => ({
		view: screen.settings.view,
		only: isKnown(me) ? [...new Set([...screen.includes, me.by])] : screen.includes,
	})

	async function refresh() {
		const mine = ++turn
		const me = whoIs(screen)
		explains.replaceChildren(
			'This shows what holds now, in no scope. It counts ',
			...screen.includes.flatMap((id, at) => (at ? [', ', link(id)] : [link(id)])),
			me && !screen.includes.includes(me.by) ? ' and you.' : '.',
		)
		if (!me) return parts.replaceChildren(el('p', {}, 'Say who you are to see what waits for you.'))
		const asked = asking(me)
		const threads = await ask({ do: 'threads', most: MOST, asked })
		know(threads)
		const listed = threads.answers[0]
		const [waits, counts] = await Promise.all([
			isKnown(me) ? waiting(me.by, asked) : { messages: [], more: false },
			Promise.all(
				listed.threads.map(async (one) => ({
					id: one.id,
					...(await unread(one.id, isKnown(me) ? me.by : undefined, asked)),
				})),
			),
		])
		const messages = await Promise.all(waits.messages.map((id) => whole(id, asked)))
		if (!screen.isCurrent() || mine !== turn) return
		messages.forEach(know)
		const news = counts.filter((one) => one.count)
		const before = parts.dataset.count
		parts.dataset.count = `${messages.length} ${news.length}`
		if (before !== undefined && before !== parts.dataset.count)
			say(`Messages that wait for you: ${messages.length}. Threads with something new: ${news.length}.`)
		fill(
			parts,
			[
				messages.length && ['waits', 'waits', () => section('Waits for you')],
				waits.more && ['waits-more', '', () => note('', `These are the first ${MOST}. More messages wait for you.`)],
				news.length && ['news', 'news', () => section('Not read yet')],
				!messages.length &&
					!news.length && ['none', '', () => el('p', {}, 'Nothing waits for you, and you have read everything here.')],
				listed.more && [
					'threads-more',
					'',
					() => note('', `Only the ${MOST} threads that gained a message last are looked at. There are more.`),
				],
			].filter(Boolean),
		)
		const within = (key) => [...parts.children].find((one) => one.dataset.key === key)?.querySelector('ol')
		if (messages.length)
			fill(
				within('waits'),
				messages.map((one) => [one.message.id, one, () => wait(one)]),
			)
		if (news.length)
			fill(
				within('news'),
				news.map((one) => [one.id, one, () => unreadThread(one)]),
			)
	}
	const section = (title) => el('section', {}, el('h2', {}, title), el('ol', { class: 'plain' }))

	/** Runs what a person asked for, once, and says what became of it. */
	function doing(key, card, words, run) {
		return async () => {
			const me = whoIs(screen)
			const buttons = [...card.querySelectorAll('button')]
			if (buttons.some((one) => one.disabled)) return
			for (const one of buttons) one.disabled = true
			const what = card.querySelector('[role=alert]')
			what.replaceChildren()
			try {
				const now = await run(me, asking(me))
				if (now?.by && !isKnown(me)) {
					who.keep({ by: now.by, name: me.name })
					who.draw()
				}
				drafts.delete(key)
				told.delete(key)
				say(words)
				await refresh()
			} catch (error) {
				told.set(key, unkept(error, 'the thread'))
				what.replaceChildren(note('bad', told.get(key)))
			} finally {
				for (const one of buttons) one.disabled = false
			}
		}
	}
	const alert = (key) => el('div', { role: 'alert' }, told.has(key) && note('bad', told.get(key)))
	const toThread = (id) =>
		el('a', { href: write({ page: 'thread', id, settings: screen.given }), dir: 'auto' }, nameOf(id))

	function wait({ message, facts, isDisputed, threads }) {
		const key = message.id
		const area = el('textarea', { id: `answer-${key}`, oninput: () => drafts.set(key, area.value) })
		area.value = drafts.get(key) ?? ''
		const where =
			threads.length > 1 &&
			el(
				'select',
				{ id: `where-${key}` },
				threads.map((id) => el('option', { value: id }, nameOf(id))),
			)
		const card = el(
			'li',
			{ class: 'card' },
			el(
				'div',
				{ class: 'line' },
				el('strong', {}, link(message.recording.by)),
				quiet(link(message.id, time(message.recording.at))),
				quiet(
					threads.length
						? ['in ', threads.flatMap((id, at) => (at ? [', ', toThread(id)] : [toThread(id)]))]
						: 'in no thread',
				),
			),
			isDisputed && tag('disagreement', 'warn'),
			facts.length > 1
				? facts.map((fact) => el('div', {}, link(fact.recording.by), ': ', content(fact)))
				: facts.length
					? content(facts[0])
					: content(message),
			el('label', { for: area.id }, 'Your answer'),
			area,
			where && el('p', {}, el('label', { for: where.id }, 'Answer in '), where),
		)
		const post = doing(key, card, 'Answered', async (me, asked) =>
			answer(key, where ? where.value : threads[0], area.value, me, asked),
		)
		card.append(
			el(
				'p',
				{ class: 'line' },
				el(
					'button',
					{
						class: 'main',
						type: 'button',
						onclick: () => {
							if (area.value.trim()) return post()
							card.querySelector('[role=alert]').replaceChildren(note('bad', 'Write something first.'))
							area.focus()
						},
					},
					'Answer',
				),
				el(
					'button',
					{ type: 'button', onclick: doing(key, card, 'Dealt with', (me, asked) => dealWith(key, me, asked)) },
					'Dealt with, no answer needed',
				),
			),
			alert(key),
		)
		return card
	}

	function unreadThread({ id, count, isMore, last }) {
		const card = el(
			'li',
			{ class: 'card' },
			el('div', { class: 'line' }, toThread(id), quiet(isMore ? `${count} or more not read` : `${count} not read`)),
		)
		card.append(
			el(
				'p',
				{},
				el(
					'button',
					{ type: 'button', onclick: doing(id, card, 'Marked as read', (me, asked) => markRead(id, last, me, asked)) },
					'Mark as read',
				),
			),
			alert(id),
		)
		return card
	}

	await refresh()
	if (!screen.isCurrent()) return
	screen.main.replaceChildren(el('h1', {}, 'Inbox'), ...who.nodes, explains, parts)
	return { refresh, followsTime: true }
}
