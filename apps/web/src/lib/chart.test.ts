import { describe, expect, it } from 'vitest'
import { cleanTop, decades, figure, inMillions, onLog, ticks } from './chart'
import { flushes, goal, questions, sizes, speedBySize } from './performance'

describe('axes', () => {
	it('end on a clean number at or above the largest value', () => {
		expect([0.7, 1, 11.3, 23, 50, 9664].map(cleanTop)).toEqual([1, 1, 20, 50, 50, 10_000])
		expect(() => cleanTop(0)).toThrow()
	})

	it('have evenly spread marks', () => {
		expect(ticks(20)).toEqual([0, 5, 10, 15, 20])
	})

	it('have a mark at each power of ten around the values', () => {
		expect(decades(0.013, 126)).toEqual([0.01, 0.1, 1, 10, 100, 1000])
		expect(decades(1, 1)).toEqual([1, 10])
		expect(() => decades(0, 1)).toThrow()
	})

	it('place a value by how many times larger it is', () => {
		expect(onLog(10, 1, 100)).toBeCloseTo(0.5)
	})
})

describe('texts', () => {
	it('show the digits that count', () => {
		expect([0.05, 1.24, 126.4, 9664].map(figure)).toEqual(['0.05', '1.2', '126', '9,664'])
		expect([1_340_000, 10_300_000].map(inMillions)).toEqual(['1.3 million', '10 million'])
	})
})

describe('the measurements', () => {
	it('have a value for each size, and sizes that grow', () => {
		for (const { values } of speedBySize) expect(values).toHaveLength(sizes.length)
		expect([...sizes].sort((a, b) => a - b)).toEqual(sizes)
	})

	it('are never faster for the slow requests than for the typical one', () => {
		for (const { typical, slow } of questions) expect(slow).toBeGreaterThanOrEqual(typical)
		expect(goal).toBe(50)
		expect(flushes.every(({ value }) => value > 0)).toBe(true)
	})
})
