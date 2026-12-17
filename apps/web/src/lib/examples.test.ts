import { describe, expect, it } from 'vitest'
import { graphs } from './examples'
import {
	type Box,
	boxesOverlap,
	EDGE_LABEL_SIZE,
	type Graph,
	layoutEdge,
	NODE_LABEL_SIZE,
	NODE_TYPE_SIZE,
	NOTE_SIZE,
	nodeBox,
	noteAt,
	regionLabelBox,
	textBox,
	textWidth,
	validateGraph,
} from './graph'

interface Placed {
	what: string
	box: Box
}

const MARGIN = 2

function inside(box: Box, graph: Graph): boolean {
	return (
		box.left >= MARGIN &&
		box.top >= MARGIN &&
		box.right <= graph.width - MARGIN &&
		box.bottom <= graph.height - MARGIN
	)
}

function edgeLabels(graph: Graph): Placed[] {
	return graph.edges.flatMap((edge) =>
		layoutEdge(graph, edge).labels.map((label) => ({
			what: `edge label "${label.text}" (${edge.from} to ${edge.to})`,
			box: textBox(label.text, label.at, EDGE_LABEL_SIZE),
		})),
	)
}

function notes(graph: Graph): Placed[] {
	return graph.nodes
		.filter((node) => node.note)
		.map((node) => ({
			what: `note of "${node.id}"`,
			box: textBox(node.note as string, noteAt(node), NOTE_SIZE, true),
		}))
}

function nodes(graph: Graph): Placed[] {
	return graph.nodes.map((node) => ({ what: `node "${node.id}"`, box: nodeBox(node) }))
}

function regionLabels(graph: Graph): Placed[] {
	return (graph.regions ?? []).map((region) => ({
		what: `region label "${region.label}"`,
		box: regionLabelBox(region),
	}))
}

/** Every overlap between a thing in one list and a thing in the other. */
function collisions(a: Placed[], b: Placed[], gap = 0): string[] {
	const found: string[] = []
	for (const first of a) {
		for (const second of b) {
			if (boxesOverlap(first.box, second.box, gap)) found.push(`${first.what} overlaps ${second.what}`)
		}
	}
	return found
}

/** Every overlap between two things in the same list. */
function selfCollisions(all: Placed[], gap = 0): string[] {
	const found: string[] = []
	all.forEach((first, i) => {
		for (const second of all.slice(i + 1)) {
			if (boxesOverlap(first.box, second.box, gap)) found.push(`${first.what} overlaps ${second.what}`)
		}
	})
	return found
}

describe.each(Object.entries(graphs))('example graph %s', (_name, graph) => {
	it('is well formed', () => {
		expect(() => validateGraph(graph)).not.toThrow()
	})

	it('keeps everything on the canvas', () => {
		const regions = (graph.regions ?? []).map((region) => ({
			what: `region "${region.label}"`,
			box: { left: region.x, top: region.y, right: region.x + region.w, bottom: region.y + region.h },
		}))
		const all = [...nodes(graph), ...edgeLabels(graph), ...notes(graph), ...regions, ...regionLabels(graph)]
		expect(all.filter((placed) => !inside(placed.box, graph)).map((placed) => placed.what)).toEqual([])
	})

	it('fits each label inside its node', () => {
		const tooLong = graph.nodes.flatMap((node) => {
			const room = nodeBox(node).right - nodeBox(node).left - 12
			const lines = [
				textWidth(node.label, NODE_LABEL_SIZE) > room ? `label of "${node.id}"` : '',
				node.type && textWidth(node.type, NODE_TYPE_SIZE, true) > room ? `type of "${node.id}"` : '',
			]
			return lines.filter(Boolean)
		})
		expect(tooLong).toEqual([])
	})

	it('has no nodes that overlap or crowd each other', () => {
		expect(selfCollisions(nodes(graph), 8)).toEqual([])
	})

	it('has no edge label on top of a node, a note or another label', () => {
		const labels = edgeLabels(graph)
		expect([
			...collisions(labels, nodes(graph)),
			...collisions(labels, notes(graph)),
			...collisions(labels, regionLabels(graph)),
			...selfCollisions(labels, 1),
		]).toEqual([])
	})

	it('has no region label or note on top of a node', () => {
		expect([
			...collisions(regionLabels(graph), nodes(graph)),
			...collisions(regionLabels(graph), notes(graph)),
			...collisions(notes(graph), nodes(graph)),
		]).toEqual([])
	})

	it('keeps each region label inside its region', () => {
		const outside = (graph.regions ?? []).filter((region) => {
			const box = regionLabelBox(region)
			return box.right > region.x + region.w - 8 || box.top < region.y + 2 || box.bottom > region.y + region.h - 2
		})
		expect(outside.map((region) => region.label)).toEqual([])
	})
})
