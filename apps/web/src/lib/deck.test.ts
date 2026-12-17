import { describe, expect, it } from 'vitest'
import { hashForSlide, keyAction, move, position, slideFromHash } from './deck'

describe('keyAction', () => {
	it.each([
		['ArrowRight', 'next'],
		['ArrowDown', 'next'],
		['PageDown', 'next'],
		[' ', 'next'],
		['ArrowLeft', 'prev'],
		['ArrowUp', 'prev'],
		['PageUp', 'prev'],
		['Home', 'first'],
		['End', 'last'],
	])('maps %j to %s', (key, action) => {
		expect(keyAction(key)).toBe(action)
	})

	it('ignores every other key', () => {
		expect(keyAction('a')).toBeUndefined()
		expect(keyAction('Enter')).toBeUndefined()
		expect(keyAction('toString')).toBeUndefined()
	})
})

describe('move', () => {
	it('steps forward and back', () => {
		expect(move(1, 'next', 5)).toBe(2)
		expect(move(1, 'prev', 5)).toBe(0)
	})

	it('stops at both ends instead of wrapping', () => {
		expect(move(4, 'next', 5)).toBe(4)
		expect(move(0, 'prev', 5)).toBe(0)
	})

	it('jumps to the first and last slide', () => {
		expect(move(3, 'first', 5)).toBe(0)
		expect(move(1, 'last', 5)).toBe(4)
	})

	it('stays at zero in an empty deck', () => {
		expect(move(0, 'next', 0)).toBe(0)
		expect(move(0, 'last', 0)).toBe(0)
	})
})

describe('position', () => {
	it('counts from one', () => {
		expect(position(0, 10)).toBe('1 / 10')
		expect(position(9, 10)).toBe('10 / 10')
	})
})

describe('slideFromHash', () => {
	it('reads a slide number counted from one', () => {
		expect(slideFromHash('#slide-1', 10)).toBe(0)
		expect(slideFromHash('#slide-10', 10)).toBe(9)
	})

	it('ignores a number outside the deck', () => {
		expect(slideFromHash('#slide-0', 10)).toBeUndefined()
		expect(slideFromHash('#slide-11', 10)).toBeUndefined()
	})

	it('ignores any other fragment', () => {
		expect(slideFromHash('', 10)).toBeUndefined()
		expect(slideFromHash('#splitting', 10)).toBeUndefined()
		expect(slideFromHash('#slide-2x', 10)).toBeUndefined()
	})

	it('round-trips with hashForSlide', () => {
		expect(hashForSlide(0)).toBe('#slide-1')
		expect(slideFromHash(hashForSlide(6), 10)).toBe(6)
	})
})
