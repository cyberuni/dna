import { describe, expect, it, vi } from 'vitest'

vi.mock('@astrojs/starlight/route-data', () => ({ defineRouteMiddleware: (middleware: unknown) => middleware }))
const { isNext, namedNext } = await import('./next.ts')

describe('the site for the next version', () => {
	it('is only the one at /dna/next/', () => {
		expect(['/dna/next/', '/dna/next'].map(isNext)).toEqual([true, true])
		expect(['/dna', '/dna/', '/dna/pr-preview/pr-7/', '/dna/pr-preview/next/', '/next/'].filter(isNext)).toEqual([])
	})

	it('leaves no room for a page of that name', () => {
		expect(namedNext(['index.html', 'next', 'next.html', 'next.md', 'nextcloud', 'start'])).toEqual([
			'next',
			'next.html',
			'next.md',
		])
	})
})
