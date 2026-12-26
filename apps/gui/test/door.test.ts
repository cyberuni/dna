// @vitest-environment node
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

const src = join(import.meta.dirname, '../src')
const files = readdirSync(src, { recursive: true, encoding: 'utf8' }).filter(
	(f) => /\.tsx?$/.test(f) && !f.startsWith('dna/'),
)

describe('all data comes through one module', () => {
	it.each(files)('%s', (file) => {
		const text = readFileSync(join(src, file), 'utf8')
		for (const [, from] of text.matchAll(/from '([^']*dna\/[^']*)'/g)) expect(from).toMatch(/dna\/index\.ts$/)
		expect(text).not.toMatch(/\bfetch\(|XMLHttpRequest|WebSocket/)
	})
})
