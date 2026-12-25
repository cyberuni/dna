import { describe, expect, it } from 'vitest'
import { library } from './examples'
import { countAppearances, type TreeNode, treeFrom } from './rooted-tree'

/** A tree as indented lines, so a whole tree can be compared at once. */
function outline(node: TreeNode, level = 0): string[] {
	const line = `${'  '.repeat(level)}${node.via ? `${node.via}: ` : ''}${node.label}`
	return [line, ...node.children.flatMap((child) => outline(child, level + 1))]
}

describe('treeFrom', () => {
	it('names each relation from the parent end', () => {
		expect(outline(treeFrom(library, 'harbor'))).toEqual([
			'Harbor Library',
			'  has: Tide Tables',
			'    written by: Ada Reyes',
			'  has: Salt Roads',
			'    a book of: City Library',
			'    written by: Ada Reyes',
		])
	})

	it('gives a different tree from a different root of the same graph', () => {
		expect(outline(treeFrom(library, 'ada'))).toEqual([
			'Ada Reyes',
			'  author of: Tide Tables',
			'    a book of: Harbor Library',
			'  author of: Salt Roads',
			'    a book of: Harbor Library',
			'    a book of: City Library',
		])
	})

	it('shows a datum under every parent it is related to', () => {
		const counts = countAppearances(treeFrom(library, 'harbor'))
		expect(counts.get('ada')).toBe(2)
		expect(counts.get('harbor')).toBe(1)
	})

	it('does not walk back to a datum on the path from the root', () => {
		const tree = treeFrom(library, 'harbor', 4)
		const walk = (node: TreeNode, path: string[]): void => {
			expect(path).not.toContain(node.id)
			for (const child of node.children) walk(child, [...path, node.id])
		}
		walk(tree, [])
	})

	it('stops at the given depth', () => {
		expect(outline(treeFrom(library, 'harbor', 1))).toEqual([
			'Harbor Library',
			'  has: Tide Tables',
			'  has: Salt Roads',
		])
		expect(treeFrom(library, 'harbor', 0).children).toEqual([])
	})

	it('does not follow a flow', () => {
		const tree = treeFrom({ ...library, edges: [{ from: 'harbor', to: 'tide', flow: 'read' }] }, 'harbor')
		expect(tree.children).toEqual([])
	})

	it('throws on a root that is not in the graph', () => {
		expect(() => treeFrom(library, 'nobody')).toThrow('no node "nobody"')
	})
})
