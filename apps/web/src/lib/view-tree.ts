/**
 * Derives a tree view from a graph of datums. The tree is what a reader sees when they
 * start from one datum and follow its relations outward, so the same graph gives a
 * different tree from each root. `ViewTree.astro` is the renderer.
 */
import type { Graph } from './graph'

export interface ViewNode {
	id: string
	label: string
	type?: string
	/** The relation that led here, named from the parent's end. The root has none. */
	via?: string
	children: ViewNode[]
}

/**
 * Follows relations outward from `rootId` for `depth` levels.
 *
 * A datum appears under every parent it is related to, because a view does not own the
 * datums it shows. Only a datum already on the path from the root is left out, which keeps
 * the walk from going back the way it came.
 */
export function treeFrom(graph: Graph, rootId: string, depth = 2): ViewNode {
	const root = graph.nodes.find((n) => n.id === rootId)
	if (!root) throw new Error(`Graph "${graph.title}": no node "${rootId}"`)

	const expand = (id: string, via: string | undefined, path: string[], level: number): ViewNode => {
		const node = graph.nodes.find((n) => n.id === id)
		if (!node) throw new Error(`Graph "${graph.title}": no node "${id}"`)
		const children: ViewNode[] = []
		if (level < depth) {
			for (const edge of graph.edges) {
				if (edge.flow !== undefined) continue
				const outward = edge.from === id ? edge.to : edge.to === id ? edge.from : undefined
				if (outward === undefined || path.includes(outward)) continue
				const name = edge.from === id ? edge.fromLabel : edge.toLabel
				children.push(expand(outward, name, [...path, outward], level + 1))
			}
		}
		return { id: node.id, label: node.label, type: node.type, via, children }
	}

	return expand(rootId, undefined, [rootId], 0)
}

/** How many times each datum appears in a tree. */
export function countAppearances(tree: ViewNode, counts = new Map<string, number>()): Map<string, number> {
	counts.set(tree.id, (counts.get(tree.id) ?? 0) + 1)
	for (const child of tree.children) countAppearances(child, counts)
	return counts
}
