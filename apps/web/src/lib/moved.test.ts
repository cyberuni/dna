import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it, vi } from 'vitest'

vi.mock('@astrojs/starlight/route-data', () => ({ defineRouteMiddleware: (middleware: unknown) => middleware }))
const { addresses, moved, script } = await import('./moved.ts')

const docs = join(import.meta.dirname, '../content/docs')
const headings = (page: string) =>
	[...readFileSync(join(docs, `${page.replace(/\/$/, '')}.mdx`), 'utf8').matchAll(/^#{2,3} (.+)$/gm)].map(([, words]) =>
		words
			.toLowerCase()
			.replace(/[^a-z0-9 -]/g, '')
			.replaceAll(' ', '-'),
	)

/** Every part that a page had before its commands got pages of their own. */
const before = {
	'concepts/views': ['another-view-for-the-same-people', 'a-schema-guides-it-does-not-fence'],
	'concepts/asking': ['four-settings', 'who-counts', 'state', 'by-words', 'following-connections', 'following-changes'],
	'using/command-line': [
		'commands',
		'write-a-fact',
		'name-things',
		'say-who-speaks-and-who-counts',
		'choose-what-counts',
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
	],
	'commands/others': [
		'views',
		'lists',
		'ask-somebody',
		'what-changed',
		'check-a-store',
		'the-service',
		'update-dna',
		'requests-as-json',
		'capture-something-only-if-it-is-not-there-yet',
	],
}

describe.each(Object.entries(before))('the parts of %s', (page, parts) => {
	it('are still there, or where the script leads to', () => {
		const here = headings(page)
		for (const part of parts) {
			if (here.includes(part)) expect(moved[page], part).not.toHaveProperty(part)
			else {
				const [to, at] = moved[page][part].split('#')
				const there = headings(join(page, to))
				if (at) expect(there, part).toContain(at)
			}
		}
	})
})

describe('the script', () => {
	const opened = (page: string, hash: string) => {
		const replace = vi.fn()
		const document = { currentScript: { dataset: { moved: addresses(page) } } }
		new Function('location', 'addEventListener', 'document', script)({ hash, replace }, () => {}, document)
		return replace.mock.calls.flat()
	}
	it('leads there also from a preview, and others lead nowhere', () => {
		expect(opened('using/command-line', '#search')).toEqual(['../../commands/datum/#search'])
		expect(opened('commands/others', '#views')).toEqual(['../view/'])
		for (const hash of ['', '#output', '#constructor']) expect(opened('using/command-line', hash)).toEqual([])
	})
})
