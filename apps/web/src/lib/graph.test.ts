import { describe, expect, it } from 'vitest'
import {
	along,
	borderPoint,
	boxesOverlap,
	describeGraph,
	type Graph,
	layoutEdge,
	MISSING_LABEL,
	nodeBox,
	validateGraph,
} from './graph'

const pair: Graph = {
	title: 'pair',
	width: 400,
	height: 100,
	nodes: [
		{ id: 'book', label: 'Tide Tables', type: 'book', x: 70, y: 50 },
		{ id: 'ada', label: 'Ada Reyes', x: 330, y: 50 },
	],
	edges: [{ from: 'book', to: 'ada', fromLabel: 'written by', toLabel: 'author of' }],
}

describe('nodeBox', () => {
	it('centres the default size on the node', () => {
		expect(nodeBox({ id: 'a', label: 'a', x: 100, y: 50 })).toEqual({ left: 30, top: 25, right: 170, bottom: 75 })
	})

	it('uses a custom size', () => {
		expect(nodeBox({ id: 'a', label: 'a', x: 100, y: 50, w: 20, h: 10 })).toEqual({
			left: 90,
			top: 45,
			right: 110,
			bottom: 55,
		})
	})
})

describe('boxesOverlap', () => {
	const a = { left: 0, top: 0, right: 10, bottom: 10 }

	it('is false for boxes that only touch', () => {
		expect(boxesOverlap(a, { left: 10, top: 0, right: 20, bottom: 10 })).toBe(false)
	})

	it('is true for boxes that share area', () => {
		expect(boxesOverlap(a, { left: 9, top: 9, right: 20, bottom: 20 })).toBe(true)
	})

	it('treats boxes closer than the gap as overlapping', () => {
		expect(boxesOverlap(a, { left: 13, top: 0, right: 20, bottom: 10 }, 4)).toBe(true)
	})
})

describe('borderPoint', () => {
	const box = { left: 0, top: 0, right: 100, bottom: 40 }

	it('leaves through the side when the target is level', () => {
		expect(borderPoint(box, { x: 500, y: 20 })).toEqual({ x: 100, y: 20 })
		expect(borderPoint(box, { x: -500, y: 20 })).toEqual({ x: 0, y: 20 })
	})

	it('leaves through the top or bottom when the target is above or below', () => {
		expect(borderPoint(box, { x: 50, y: 500 })).toEqual({ x: 50, y: 40 })
		expect(borderPoint(box, { x: 50, y: -500 })).toEqual({ x: 50, y: 0 })
	})

	it('leaves through the corner on the diagonal', () => {
		expect(borderPoint(box, { x: 150, y: 60 })).toEqual({ x: 100, y: 40 })
	})

	it('stays at the centre when the target is the centre', () => {
		expect(borderPoint(box, { x: 50, y: 20 })).toEqual({ x: 50, y: 20 })
	})
})

describe('layoutEdge', () => {
	it('runs from border to border, with one label near each end', () => {
		const layout = layoutEdge(pair, pair.edges[0])
		expect(layout.a).toEqual({ x: 140, y: 50 })
		expect(layout.b).toEqual({ x: 260, y: 50 })
		expect(layout.labels).toEqual([
			{ text: 'written by', at: { x: 170, y: 50 }, missing: false },
			{ text: 'author of', at: { x: 230, y: 50 }, missing: false },
		])
	})

	it('marks the label of an end that did not record the relation', () => {
		const layout = layoutEdge(pair, { ...pair.edges[0], recorded: 'from' })
		expect(layout.labels.map((l) => [l.text, l.missing])).toEqual([
			['written by', false],
			[MISSING_LABEL, true],
		])
	})

	it('gives a flow one label at the middle', () => {
		const layout = layoutEdge(pair, { from: 'book', to: 'ada', flow: 'read' })
		expect(layout.labels).toEqual([{ text: 'read', at: { x: 200, y: 50 }, missing: false }])
	})

	it('places labels where labelAt says', () => {
		const layout = layoutEdge(pair, { ...pair.edges[0], labelAt: [0.5, 1] })
		expect(layout.labels.map((l) => l.at)).toEqual([along(layout.a, layout.b, 0.5), layout.b])
	})

	it('throws on an edge to a node that is not in the graph', () => {
		expect(() => layoutEdge(pair, { from: 'book', to: 'nobody' })).toThrow('no node "nobody"')
	})
})

describe('validateGraph', () => {
	it('accepts a well-formed graph', () => {
		expect(() => validateGraph(pair)).not.toThrow()
	})

	it('rejects a repeated node id', () => {
		expect(() => validateGraph({ ...pair, nodes: [...pair.nodes, pair.nodes[0]] })).toThrow('defined twice')
	})

	it('rejects an edge to a missing node', () => {
		expect(() => validateGraph({ ...pair, edges: [{ from: 'book', to: 'nobody' }] })).toThrow('missing node')
	})

	it('rejects an edge from a node to itself', () => {
		expect(() => validateGraph({ ...pair, edges: [{ from: 'book', to: 'book' }] })).toThrow('to itself')
	})
})

describe('describeGraph', () => {
	it('reads a relation once from each end', () => {
		expect(describeGraph(pair)).toBe(
			'Shown: Tide Tables (book); Ada Reyes. Tide Tables written by Ada Reyes, and Ada Reyes author of Tide Tables.',
		)
	})

	it('says which end records a one-ended relation', () => {
		const text = describeGraph({ ...pair, edges: [{ ...pair.edges[0], recorded: 'from' }] })
		expect(text).toContain('Tide Tables written by Ada Reyes. Only Tide Tables records this relation.')
		expect(text).not.toContain('author of')
	})

	it('names the store of a datum', () => {
		const text = describeGraph({
			...pair,
			nodes: [{ ...pair.nodes[0], type: 'gh.issue', store: 'github' }, pair.nodes[1]],
		})
		expect(text).toContain('Tide Tables (gh.issue, GitHub)')
	})

	it('describes a flow by its direction', () => {
		const text = describeGraph({ ...pair, edges: [{ from: 'book', to: 'ada', flow: 'read' }] })
		expect(text).toContain('Tide Tables to Ada Reyes: read.')
	})
})
