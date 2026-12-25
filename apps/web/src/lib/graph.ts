/**
 * Geometry and text alternatives for the node-link diagrams.
 *
 * Pure and DOM-free, so the layout rules are covered by tests. `DatumGraph.astro` is the
 * renderer, and `examples.ts` holds the graphs the pages draw.
 */

/** The store a datum lives in. It picks the node's colour and its name in descriptions. */
export type Store = 'github' | 'asana' | 'linear' | 'cynapse' | 'database' | 'consumer' | 'plain'

export const STORE_NAMES: Record<Store, string> = {
	github: 'GitHub',
	asana: 'Asana',
	linear: 'Linear',
	cynapse: 'cynapse',
	database: 'local database',
	consumer: 'consumer',
	plain: '',
}

export interface GraphNode {
	id: string
	/** The main line of text. */
	label: string
	/** The small line above the label: the datum's type, such as `gh.issue`. */
	type?: string
	store?: Store
	/** Centre of the node. */
	x: number
	y: number
	w?: number
	h?: number
	/** A pill marks a relation that is itself a datum, or a reading. */
	shape?: 'box' | 'pill'
	/** Drawn faded: a superseded datum, or a copy that should not exist. */
	faded?: boolean
	/** A line of small text under the node, such as how the store spells a relation. */
	note?: string
}

export interface GraphEdge {
	from: string
	to: string
	/** The relation's name as the `from` end records it: "`from` written by `to`". */
	fromLabel?: string
	/** The relation's name as the `to` end records it: "`to` author of `from`". */
	toLabel?: string
	/** Which ends record the relation. Set it only to show a relation with one end missing. */
	recorded?: 'from' | 'to'
	/** Makes the edge a flow of data, not a relation: an arrowhead and this one label. */
	flow?: string
	dashed?: boolean
	/** Where the two labels sit along the edge, as fractions of its length. */
	labelAt?: [number, number]
}

export interface GraphRegion {
	label: string
	store?: Store
	/** A store or a context is a solid outline. A lane is a dashed one. A set is a heavier one. */
	kind?: 'store' | 'context' | 'lane' | 'set'
	/** Top-left corner. */
	x: number
	y: number
	w: number
	h: number
	labelAt?: 'top' | 'bottom'
}

export interface Graph {
	/** The accessible name of the figure. */
	title: string
	width: number
	height: number
	nodes: GraphNode[]
	edges: GraphEdge[]
	regions?: GraphRegion[]
}

export interface Point {
	x: number
	y: number
}

export interface Box {
	left: number
	top: number
	right: number
	bottom: number
}

export const NODE_WIDTH = 140
export const NODE_HEIGHT = 50
export const NODE_LABEL_SIZE = 13
export const NODE_TYPE_SIZE = 11
export const EDGE_LABEL_SIZE = 12
export const REGION_LABEL_SIZE = 12
export const NOTE_SIZE = 10.5
/** What a reader sees in place of the name an end did not record. */
export const MISSING_LABEL = 'not recorded'

export function nodeBox(node: GraphNode): Box {
	const w = node.w ?? NODE_WIDTH
	const h = node.h ?? NODE_HEIGHT
	return { left: node.x - w / 2, top: node.y - h / 2, right: node.x + w / 2, bottom: node.y + h / 2 }
}

/** Where a node's note is centred: one line below the node. */
export function noteAt(node: GraphNode): Point {
	return { x: node.x, y: nodeBox(node).bottom + 15 }
}

export function boxesOverlap(a: Box, b: Box, gap = 0): boolean {
	return a.left < b.right + gap && b.left < a.right + gap && a.top < b.bottom + gap && b.top < a.bottom + gap
}

/**
 * Estimated width of a run of text. The renderer never measures text, so this is what the
 * layout tests check against. It runs wide on purpose: a label that fits here fits in a
 * browser.
 */
export function textWidth(text: string, size: number, mono = false): number {
	return text.length * size * (mono ? 0.62 : 0.58)
}

/** The box a single centred line of text covers. */
export function textBox(text: string, centre: Point, size: number, mono = false): Box {
	const w = textWidth(text, size, mono)
	return {
		left: centre.x - w / 2,
		top: centre.y - size * 0.7,
		right: centre.x + w / 2,
		bottom: centre.y + size * 0.7,
	}
}

/** Where the line from a box's centre toward a point leaves the box. */
export function borderPoint(box: Box, toward: Point): Point {
	const cx = (box.left + box.right) / 2
	const cy = (box.top + box.bottom) / 2
	const dx = toward.x - cx
	const dy = toward.y - cy
	if (dx === 0 && dy === 0) return { x: cx, y: cy }
	const sx = dx === 0 ? Number.POSITIVE_INFINITY : (box.right - box.left) / 2 / Math.abs(dx)
	const sy = dy === 0 ? Number.POSITIVE_INFINITY : (box.bottom - box.top) / 2 / Math.abs(dy)
	const s = Math.min(sx, sy)
	return { x: cx + dx * s, y: cy + dy * s }
}

export function along(a: Point, b: Point, t: number): Point {
	return { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t }
}

export interface EdgeLabel {
	text: string
	at: Point
	/** The end this label belongs to did not record the relation. */
	missing: boolean
}

export interface EdgeLayout {
	edge: GraphEdge
	/** The visible segment, from the border of one node to the border of the other. */
	a: Point
	b: Point
	mid: Point
	labels: EdgeLabel[]
}

function findNode(graph: Graph, id: string): GraphNode {
	const node = graph.nodes.find((n) => n.id === id)
	if (!node) throw new Error(`Graph "${graph.title}": no node "${id}"`)
	return node
}

export function layoutEdge(graph: Graph, edge: GraphEdge): EdgeLayout {
	const from = findNode(graph, edge.from)
	const to = findNode(graph, edge.to)
	const a = borderPoint(nodeBox(from), to)
	const b = borderPoint(nodeBox(to), from)
	const mid = along(a, b, 0.5)
	const labels: EdgeLabel[] = []
	if (edge.flow !== undefined) {
		if (edge.flow) labels.push({ text: edge.flow, at: mid, missing: false })
		return { edge, a, b, mid, labels }
	}
	const [tFrom, tTo] = edge.labelAt ?? [0.25, 0.75]
	const fromMissing = edge.recorded === 'to'
	const toMissing = edge.recorded === 'from'
	if (edge.fromLabel || fromMissing) {
		labels.push({
			text: fromMissing ? MISSING_LABEL : (edge.fromLabel as string),
			at: along(a, b, tFrom),
			missing: fromMissing,
		})
	}
	if (edge.toLabel || toMissing) {
		labels.push({
			text: toMissing ? MISSING_LABEL : (edge.toLabel as string),
			at: along(a, b, tTo),
			missing: toMissing,
		})
	}
	return { edge, a, b, mid, labels }
}

/** Where a region's label is drawn: its left edge and its baseline. */
export function regionLabelAt(region: GraphRegion): Point {
	const y = region.labelAt === 'bottom' ? region.y + region.h - 10 : region.y + 20
	return { x: region.x + 12, y }
}

export function regionLabelBox(region: GraphRegion): Box {
	const at = regionLabelAt(region)
	return {
		left: at.x,
		top: at.y - REGION_LABEL_SIZE,
		right: at.x + textWidth(region.label, REGION_LABEL_SIZE),
		bottom: at.y + 3,
	}
}

/** Throws on a graph that cannot be drawn: a repeated node id, or an edge to nowhere. */
export function validateGraph(graph: Graph): void {
	const seen = new Set<string>()
	for (const node of graph.nodes) {
		if (seen.has(node.id)) throw new Error(`Graph "${graph.title}": node "${node.id}" is defined twice`)
		seen.add(node.id)
	}
	for (const edge of graph.edges) {
		for (const id of [edge.from, edge.to]) {
			if (!seen.has(id)) throw new Error(`Graph "${graph.title}": edge refers to missing node "${id}"`)
		}
		if (edge.from === edge.to) throw new Error(`Graph "${graph.title}": edge from "${edge.from}" to itself`)
	}
}

function nameOf(node: GraphNode): string {
	return node.label
}

/**
 * The graph in words, for a reader who cannot see the figure. Each relation is read once
 * from each end that records it, which is also how DNA stores it.
 */
export function describeGraph(graph: Graph): string {
	const sentences: string[] = []
	const datums = graph.nodes.map((node) => {
		const details = [node.type, node.store ? STORE_NAMES[node.store] : ''].filter(Boolean).join(', ')
		return details ? `${node.label} (${details})` : node.label
	})
	sentences.push(`Shown: ${datums.join('; ')}.`)
	for (const edge of graph.edges) {
		const from = nameOf(findNode(graph, edge.from))
		const to = nameOf(findNode(graph, edge.to))
		if (edge.flow !== undefined) {
			sentences.push(edge.flow ? `${from} to ${to}: ${edge.flow}.` : `${from} to ${to}.`)
			continue
		}
		const readings: string[] = []
		if (edge.fromLabel && edge.recorded !== 'to') readings.push(`${from} ${edge.fromLabel} ${to}`)
		if (edge.toLabel && edge.recorded !== 'from') readings.push(`${to} ${edge.toLabel} ${from}`)
		if (readings.length === 0) continue
		let sentence = `${readings.join(', and ')}.`
		if (edge.recorded === 'from') sentence += ` Only ${from} records this relation.`
		if (edge.recorded === 'to') sentence += ` Only ${to} records this relation.`
		sentences.push(sentence)
	}
	return sentences.join(' ')
}
