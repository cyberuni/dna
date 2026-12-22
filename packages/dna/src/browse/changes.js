// What was recorded, the newest first.

import { write } from './address.js'
import { ask } from './ask.js'
import { connects, content, el, fill, know, link, recording, say, tag } from './show.js'

export const settings = 'instance'

const MOST = 50
const WITHIN = 20

export async function open(view) {
  const { instance } = view.settings
  const first = await ask({ do: 'recent', most: MOST, within: WITHIN, instance })
  if (!view.isCurrent()) return
  know(first)
  let { changes, more } = first
  /** Those that came while the person was reading farther down. */
  let waiting = []
  let newest = changes[0]?.point ?? 'beginning'
  const items = el('ol', { class: 'plain', 'aria-label': 'Changes, the newest first' })
  const none = el('p', {}, 'Nothing has been captured in this store yet.')
  const fresh = el('button', { type: 'button', class: 'new main', hidden: true, onclick: () => {
    take()
    scrollTo({ top: 0 })
    items.firstElementChild?.querySelector('a')?.focus({ preventScroll: true })
  } })
  const earlier = el('button', { type: 'button', onclick: async () => {
    earlier.disabled = true
    try {
      const next = await ask({ do: 'recent', most: MOST, within: WITHIN, instance, before: changes.at(-1).point })
      if (!view.isCurrent()) return
      know(next)
      changes.push(...next.changes)
      more = next.more
      draw()
    } finally {
      earlier.disabled = false
    }
  } }, 'Show earlier changes')
  const start = el('p', { class: 'quiet' }, 'This is the first change of the store.')
  view.main.replaceChildren(el('h1', {}, 'Changes'), fresh, none, items, earlier, start)

  function draw() {
    fill(items, changes.map((change) => [change.point, change, () => item(view, change)]))
    none.hidden = changes.length > 0
    earlier.hidden = !more
    start.hidden = more || !changes.length
    fresh.hidden = !waiting.length
    fresh.textContent = waiting.length === 1 ? 'Show 1 new change' : `Show ${waiting.length} new changes`
  }
  function take() {
    changes = [...waiting, ...changes]
    waiting = []
    draw()
  }
  draw()
  return {
    async refresh(news) {
      if (!news) return
      // Read on from the newest one known here, however many there are, so there is no gap.
      for (;;) {
        const told = await ask({ do: 'changes', after: newest, most: 100, within: WITHIN, instance })
        if (!view.isCurrent()) return
        if (!told.changes.length) break
        know(told)
        newest = told.point
        for (const change of told.changes) {
          waiting.unshift(change)
          if (change.gone.length) lose([...waiting, ...changes], change)
        }
      }
      if (!waiting.length) return
      say(waiting.length === 1 ? '1 new change' : `${waiting.length} new changes`)
      if (scrollY < 80) take()
      else draw()
    },
  }
}

/** What is shown and was erased meanwhile goes from the page too. */
function lose(changes, { kind, gone }) {
  for (const change of changes) {
    change.datums = change.datums.map((one) => (gone.includes(one.id) ? { ...one, content: null, gone: kind } : one))
  }
}

const KIND = { captured: ['capture', ''], erased: ['erasure', 'bad'], dropped: ['drop', 'bad'] }

function item(view, change) {
  const [kind, look] = KIND[change.kind]
  const { count = change.datums.length } = change
  const all = write({ page: 'datum', id: change.recording.id, settings: view.given })
  return el('li', { class: 'card' },
    el('div', { class: 'line' }, tag(kind, look), recording(change.recording)),
    change.datums.map((one) => el('div', { class: 'datum' }, line(one))),
    count > change.datums.length && el('p', {}, `${change.datums.length} of ${count.toLocaleString()} datums. `, el('a', { href: all }, 'Browse them all')))
}

export const line = (one) => [
  el('div', { class: 'line' }, content(one), link(one.id, el('span', { class: 'id' }, one.id))),
  connects(one),
]
