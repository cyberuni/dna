// Takes the pictures of the dashboard for the site, in light and dark. The store is made up, and is gone afterwards.
// Run it again when the dashboard changes: `cargo build` in packages/dna, then `pnpm web pictures`.

import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { launch } from '../../../packages/dna/tests/browse/browser.mjs'
import { store } from '../../../packages/dna/tests/browse/story.mjs'

const [WIDTH, SCALE] = [900, 2]
const to = (name) => fileURLToPath(new URL(`../src/assets/dashboard/${name}.png`, import.meta.url))

/** A novel that its author and two agents work on: a thread about it, and a character whose life the chapters tell. */
function novel({ ask }) {
	const { by: mia } = ask({ do: 'set-up', name: 'novel', by: 'Mia', voices: ['Mia', 'editor', 'researcher'] })
	const [, editor, researcher] = ask({ do: 'instances' }).instances[0].voices
	const inStory = (field, content, from) => ({
		content,
		connects: { subject: '#ann', field, 'claimed in': '#story', 'starts at': `#c${from}` },
	})
	const named = (key, name) => [{ key }, { content: name, connects: { subject: `#${key}`, field: 'name' } }]
	const { keys } = ask({
		do: 'capture',
		by: mia,
		datums: [
			...named('bridge', 'Chapter 8: the bridge'),
			...named('ending', 'Chapter 12: the ending'),
			...named('story', 'The long night'),
			{ key: 'timeline' },
			{ connects: { subject: '#story', timeline: '#timeline' } },
			...Array.from({ length: 12 }, (_, at) => at + 1).flatMap((at) => [
				{ key: `c${at}`, content: `chapter ${at}` },
				{ content: at, connects: { member: `#c${at}`, set: '#timeline' } },
			]),
			{ key: 'ann' },
			...['trade', 'home', 'arms'].map((field) => ({ key: field, content: field })),
			{ content: 'Ann', connects: { subject: '#ann', field: 'name' } },
			inStory('#trade', 'smith', 1),
			{ key: 'captain', ...inStory('#trade', 'captain', 6) },
			inStory('#home', 'the harbour', 1),
			inStory('#arms', 2, 1),
			inStory('#arms', 1, 8),
		],
	})
	ask({ do: 'edit', fact: keys.captain, content: 'spy', meaning: 'recorded wrongly', by: mia, instance: 'novel' })
	const post = (thread, by, text, more) => ask({ do: 'post', thread, by, text, ...more }).message
	const asks = post(
		keys.bridge,
		editor,
		'Ann holds the bridge with both hands in chapter 9. Did she not lose an arm in chapter 8?',
	)
	post(keys.bridge, researcher, 'She did. Chapter 8 says so, and nothing later gives it back.', { answers: asks })
	const says = post(keys.bridge, mia, 'Good catch. Change chapter 9, and keep the arm lost.', { direction: true })
	post(keys.bridge, editor, 'Done. She now ties the rope with her teeth.', { answers: says })
	post(
		keys.ending,
		researcher,
		'Chapter 12 opens at dawn, and chapter 11 ends at noon the same day. Which one moves?',
		{
			awaits: [mia],
		},
	)
	post(keys.ending, editor, 'I would keep the dawn. It is the better scene.')
	return { ...keys, mia }
}

const dna = store()
const browser = await launch()
try {
	const keys = novel(dna)
	const page = await browser.page()
	const shots = {
		inbox: { view: '/inbox', person: keys.mia, shows: 'Which one moves?', height: 930 },
		thread: { view: `/thread/${keys.bridge}`, shows: 'with her teeth', height: 1030 },
		datum: {
			view: `/datum/${keys.ann}?scopes=${encodeURIComponent(keys.story)}&at=${encodeURIComponent(keys.c10)}`,
			shows: 'spy',
			height: 810,
		},
	}
	const size = (height) =>
		page.tell('Emulation.setDeviceMetricsOverride', { width: WIDTH, height, deviceScaleFactor: SCALE, mobile: false })
	await page.tell('Emulation.setScrollbarsHidden', { hidden: true })
	for (const theme of ['light', 'dark']) {
		await page.tell('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: theme }] })
		for (const [name, { view, person, shows, height }] of Object.entries(shots)) {
			await size(height)
			await page.go('about:blank')
			await page.go(dna.open(`#${view}`))
			// The browser remembers who it is for the second theme.
			if (person && theme === 'light') {
				await page.until('document.getElementById("known")')
				await page.run(`void (document.getElementById('known').value = ${JSON.stringify(person)})`)
				await page.click('This is me')
			}
			await page.sees(shows)
			await new Promise((settled) => setTimeout(settled, 300))
			await page.run('document.activeElement?.blur(); scrollTo(0, 0)')
			writeFileSync(to(`${name}-${theme}`), await page.picture())
		}
	}
	if (page.errors.length) throw new Error(page.errors.join('\n'))
} finally {
	await browser.close()
	dna.remove()
}
