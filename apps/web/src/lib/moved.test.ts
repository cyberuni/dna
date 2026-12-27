import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it, vi } from 'vitest'

vi.mock('@astrojs/starlight/route-data', () => ({ defineRouteMiddleware: (middleware: unknown) => middleware }))
const { moved, script } = await import('./moved.ts')

const docs = join(import.meta.dirname, '../content/docs')
const headings = (page: string) =>
	[...readFileSync(join(docs, `${page}.mdx`), 'utf8').matchAll(/^#{2,3} (.+)$/gm)].map(([, words]) =>
		words
			.toLowerCase()
			.replace(/[^a-z0-9 -]/g, '')
			.replaceAll(' ', '-'),
	)

/** Every part that the page had before its commands got pages of their own. */
const before = [
	'commands',
	'write-a-fact',
	'name-things',
	'say-who-speaks-and-who-counts',
	'search',
	'remove-and-bring-back',
	'erase-for-good',
	'ask-somebody',
	'output',
	'requests-as-json',
	'capture-something-only-if-it-is-not-there-yet',
	'environment',
	'the-service',
	'check-a-store',
	'update-dna',
	'when-it-refuses',
]

describe('the parts of the page on the command line', () => {
	it('are still there, or on the page that the script leads to', () => {
		const here = headings('using/command-line')
		for (const part of before) {
			if (here.includes(part)) expect(moved, part).not.toHaveProperty(part)
			else expect(headings(moved[part].replace('../../', '').replace(/\/$/, '')), part).toContain(part)
		}
	})

	it('lead there also from a preview, and others lead nowhere', () => {
		const opened = (hash: string) => {
			const replace = vi.fn()
			new Function('location', 'addEventListener', script)({ hash, replace }, () => {})
			return replace.mock.calls.flat()
		}
		expect(opened('#search')).toEqual(['../../commands/datum/#search'])
		for (const hash of ['', '#output', '#constructor']) expect(opened(hash)).toEqual([])
	})
})
