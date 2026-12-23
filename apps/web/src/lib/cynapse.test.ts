import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { useCases } from './cynapse'
import { terminals } from './cynapse-terminals'
import { textWidth } from './graph'
import { isHeading, layout, SIZE, WIDTH, wrap } from './sequence'
import { frame, pad, plain, runs } from './terminal'

const page = (name: string) => readFileSync(new URL(`../content/docs/cynapse/${name}.mdx`, import.meta.url), 'utf8')
const pages = ['runtimes', 'agents', 'people', 'network'].map(page).join('\n')

describe('the use cases', () => {
	it('are the 25 goals, each with the mark it got when it was tried', () => {
		const goals = readFileSync(new URL('../../../../.research/cynapse-on-dna/goals.md', import.meta.url), 'utf8')
		const marks = [...goals.matchAll(/^\| [^|]+ \| [^|]+ \| \**(works|awkward|missing)\** \|/gm)].map((one) => one[1])
		expect(useCases.map((one) => one.mark)).toEqual(marks)
		expect(useCases.map((one) => one.id)).toEqual(Array.from({ length: 25 }, (_, at) => `UC${at + 1}`))
	})

	it('are each on a page once, under their title', () => {
		for (const { id, title } of useCases) {
			expect(pages.split(`### ${id}. ${title}\n`)).toHaveLength(2)
			expect(pages.split(`<UseCase id="${id}" />`)).toHaveLength(2)
		}
	})

	it('number their criteria once, in order', () => {
		const names = useCases.flatMap((one) => one.criteria.map(([name]) => name))
		expect(names).toEqual(names.map((_, at) => `R${at + 1}`))
	})

	it('name each gap that their flow needs, and serve a goal that is described', () => {
		for (const { id, flow, gaps, goals, mark } of useCases) {
			const needed = flow.steps.flatMap((step) => (isHeading(step) || !step.needs ? [] : [step.needs]))
			for (const one of needed) expect(gaps, id).toContain(one)
			if (mark === 'missing') expect(gaps.length, id).toBeGreaterThan(0)
			for (const goal of goals) expect(page('index')).toContain(`**${goal}**`)
		}
	})
})

describe('the sequence diagrams', () => {
	it.each(useCases.map((one) => [one.id, one.flow] as const))('%s keeps every text in its place', (_, flow) => {
		const { steps, height } = layout(flow)
		let above = 0
		for (const { lines, room, textX, y } of steps) {
			for (const line of lines) {
				const wide = textWidth(line, SIZE)
				expect(wide, line).toBeLessThanOrEqual(room)
				expect(textX - wide / 2).toBeGreaterThanOrEqual(0)
				expect(textX + wide / 2).toBeLessThanOrEqual(WIDTH)
			}
			expect(y).toBeGreaterThan(above)
			above = y
		}
		expect(height).toBeGreaterThan(above)
	})

	it('break lines between words', () => {
		expect(wrap('one two three', textWidth('one two', SIZE))).toEqual(['one two', 'three'])
	})
})

describe('the screens', () => {
	it('fit a window of 92 columns, and are each on a page once', () => {
		for (const [name, { lines }] of Object.entries(terminals)) {
			for (const line of lines) expect([...plain(line)].length, `${name}: ${plain(line)}`).toBeLessThanOrEqual(92)
			expect(pages.split(`<CynapseTerminal name="${name}" />`), name).toHaveLength(2)
		}
	})
})

describe('the terminal', () => {
	it('reads colour, and leaves other brackets alone', () => {
		expect(runs('a [[good:b c]] [d]')).toEqual([{ text: 'a ' }, { text: 'b c', tone: 'good' }, { text: ' [d]' }])
		expect(() => runs('[[loud:x]]')).toThrow()
	})

	it('draws panes that line up', () => {
		const lines = frame(
			[
				{ title: 'One', width: 8, lines: ['[[bad:a]]'] },
				{ title: 'Two', width: 6, lines: ['b', 'c'] },
			],
			'keys',
		).map(plain)
		expect(new Set(lines.map((line) => [...line].length)).size).toBe(1)
		expect(() => pad('too long', 3)).toThrow()
	})
})
