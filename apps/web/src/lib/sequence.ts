/**
 * Layout for sequence diagrams: who sends what to whom, from top to bottom. Pure, so the tests can check that no text
 * leaves its place. `SequenceDiagram.astro` draws it.
 */
import { textWidth } from './graph'

export interface Step {
	from: string
	/** The same as `from` for something a lane does by itself. */
	to: string
	text: string
	/** An answer is drawn with a dashed line. */
	answer?: boolean
	/** What DNA has to gain before this step works, such as `G2`. */
	needs?: string
}

/** A line of text across the figure, such as "Two sessions at the same moment". */
export interface Heading {
	heading: string
}

export interface Sequence {
	title: string
	lanes: string[]
	steps: (Step | Heading)[]
}

export interface PlacedStep {
	step: Step
	/** The ends of the arrow. For a step of one lane, the sides of its box. */
	x1: number
	x2: number
	/** Where the arrow is, or the middle of the box. */
	y: number
	lines: string[]
	/** The middle of the text, and the middle of its first line. */
	textX: number
	textY: number
	/** The room its text has. */
	room: number
}

export interface PlacedHeading {
	heading: string
	y: number
}

export const WIDTH = 720
export const LANE_WIDTH = 150
export const LANE_HEIGHT = 34
export const LINE = 16
export const SIZE = 12.5
const SIDE = LANE_WIDTH / 2 + 8
const BOX = 196

export function isHeading(step: Step | Heading): step is Heading {
	return 'heading' in step
}

export function wrap(text: string, room: number, size = SIZE): string[] {
	const lines: string[] = []
	for (const word of text.split(' ')) {
		const last = lines[lines.length - 1]
		if (last !== undefined && textWidth(`${last} ${word}`, size) <= room) lines[lines.length - 1] = `${last} ${word}`
		else lines.push(word)
	}
	return lines
}

export function laneAt(sequence: Sequence, lane: string): number {
	const at = sequence.lanes.indexOf(lane)
	if (at < 0) throw new Error(`Sequence "${sequence.title}": no lane "${lane}"`)
	const between = sequence.lanes.length > 1 ? (WIDTH - 2 * SIDE) / (sequence.lanes.length - 1) : 0
	return SIDE + at * between
}

export function layout(sequence: Sequence): {
	steps: PlacedStep[]
	headings: PlacedHeading[]
	height: number
} {
	const steps: PlacedStep[] = []
	const headings: PlacedHeading[] = []
	let y = LANE_HEIGHT + 16
	for (const step of sequence.steps) {
		if (isHeading(step)) {
			headings.push({ heading: step.heading, y: y + 12 })
			y += 32
			continue
		}
		const [from, to] = [laneAt(sequence, step.from), laneAt(sequence, step.to)]
		const said = step.needs ? `${step.text} (${step.needs})` : step.text
		if (from === to) {
			const room = BOX - 16
			const lines = wrap(said, room)
			const half = BOX / 2
			const middle = Math.min(Math.max(from, half + 2), WIDTH - half - 2)
			const height = lines.length * LINE + 12
			steps.push({
				step,
				x1: middle - half,
				x2: middle + half,
				y: y + height / 2,
				lines,
				textX: middle,
				textY: y + 6 + LINE / 2,
				room,
			})
			y += height + 12
			continue
		}
		const room = Math.abs(to - from) - 20
		const lines = wrap(said, room)
		const line = y + lines.length * LINE + 4
		steps.push({
			step,
			x1: from,
			x2: to,
			y: line,
			lines,
			textX: (from + to) / 2,
			textY: y + LINE / 2,
			room,
		})
		y = line + 14
	}
	return { steps, headings, height: y + 6 }
}

/** The steps in words, for a reader who cannot see the figure. */
export function describe(sequence: Sequence): string {
	return sequence.steps
		.map((step) => {
			if (isHeading(step)) return `${step.heading}.`
			const needs = step.needs ? ` This needs ${step.needs}, which is not built.` : ''
			const who = step.from === step.to ? step.from : `${step.from} to ${step.to}`
			return `${who}: ${step.text}.${needs}`
		})
		.join(' ')
}
