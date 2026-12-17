/**
 * The state rules of a slide deck: which key does what, and where a move lands.
 * `Deck.astro` wires them to the page.
 */

export type DeckAction = 'next' | 'prev' | 'first' | 'last'

const KEYS: Record<string, DeckAction> = {
	ArrowRight: 'next',
	ArrowDown: 'next',
	PageDown: 'next',
	' ': 'next',
	ArrowLeft: 'prev',
	ArrowUp: 'prev',
	PageUp: 'prev',
	Home: 'first',
	End: 'last',
}

export function keyAction(key: string): DeckAction | undefined {
	return Object.hasOwn(KEYS, key) ? KEYS[key] : undefined
}

/** The slide an action leads to. A deck stops at its ends and does not wrap around. */
export function move(index: number, action: DeckAction, count: number): number {
	if (count <= 0) return 0
	const last = count - 1
	switch (action) {
		case 'next':
			return Math.min(index + 1, last)
		case 'prev':
			return Math.max(index - 1, 0)
		case 'first':
			return 0
		case 'last':
			return last
	}
}

export function position(index: number, count: number): string {
	return `${index + 1} / ${count}`
}

/** The slide a URL fragment such as `#slide-3` names. Slides are counted from one in a URL. */
export function slideFromHash(hash: string, count: number): number | undefined {
	const match = /^#slide-(\d+)$/.exec(hash)
	if (!match) return undefined
	const n = Number(match[1])
	return n >= 1 && n <= count ? n - 1 : undefined
}

export function hashForSlide(index: number): string {
	return `#slide-${index + 1}`
}
