import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it, vi } from 'vitest'
import { llmsText, versionIn } from './llms.ts'
import { readingOrder } from './reading-order.ts'

vi.mock('@astrojs/starlight/route-data', () => ({ defineRouteMiddleware: (middleware: unknown) => middleware }))
const { releasedAddress } = await import('./next.ts')

const site = {
	home: 'https://example.com/dna/',
	version: '1.2.3',
	about: new Map([
		['/start/', 'Try it.'],
		['/concepts/time/', 'When a fact holds.'],
	]),
}

describe('llmsText', () => {
	const text = llmsText(
		[
			{ label: 'Get started', link: '/start/' },
			{ label: 'Concepts', items: [{ label: 'Time', link: '/concepts/time/' }] },
			{ label: 'Specification', link: 'https://example.org/spec.md' },
		],
		site,
	)

	it('starts with the name, and says which version the pages describe', () => {
		expect(text.startsWith('# DNA\n\n> ')).toBe(true)
		expect(text).toContain('describe DNA 1.2.3.')
	})
	it('lists the pages that are in no group first, also one elsewhere', () => {
		expect(text).toContain(
			'## Start here\n\n- [Get started](https://example.com/dna/start/): Try it.\n- [Specification](https://example.org/spec.md)\n',
		)
	})
	it('gives each group a section', () => {
		expect(text).toContain('## Concepts\n\n- [Time](https://example.com/dna/concepts/time/): When a fact holds.\n')
	})
	it('refuses a page that says nothing about itself', () => {
		expect(() => llmsText([{ label: 'Gone', link: '/gone/' }], site)).toThrow('/gone/')
	})
})

describe('llmsText of the next version', () => {
	const text = llmsText([], { ...site, home: 'https://example.com/dna/next/', released: releasedAddress })

	it('says so, and where the released site is', () => {
		expect(text).toContain('describe the next version of DNA.')
		expect(text).toContain('at `cyberuni.github.io/dna/`.')
		expect(text).not.toContain('1.2.3')
	})
	it('gives an address that the workflow does not move to /dna/next/', () => {
		expect(releasedAddress).not.toContain('://')
	})
})

describe('the reading order', () => {
	it('names every page of the site once', () => {
		const docs = join(import.meta.dirname, '../content/docs')
		const files = readdirSync(docs, { recursive: true, encoding: 'utf8' }).filter((file) => /\.mdx?$/.test(file))
		const pages = files.map((file) => `/${file.replaceAll('\\', '/').replace(/(\/?index)?\.mdx?$/, '')}/`)
		const listed = readingOrder.flatMap((one) => ('items' in one ? one.items : [one])).map(({ link }) => link)
		expect(listed.filter((link) => link.startsWith('/')).sort()).toEqual(
			pages.filter((page) => page !== '//' && page !== '/404/').sort(),
		)
	})
})

describe('versionIn', () => {
	it('reads the version of the package, and not that of a dependency', () => {
		const manifest = readFileSync(join(import.meta.dirname, '../../../../packages/dna/Cargo.toml'), 'utf8')
		expect(versionIn(manifest)).toMatch(/^\d+\.\d+\.\d+/)
		expect(() => versionIn('[dependencies.x]\nversion = "1.0.0"\n')).toThrow()
	})
})
