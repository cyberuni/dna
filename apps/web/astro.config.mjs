import { readdirSync } from 'node:fs'
import starlight from '@astrojs/starlight'
import { defineConfig } from 'astro/config'
import starlightLinksValidator from 'starlight-links-validator'
import { isNext, namedNext } from './src/lib/next.ts'
import { readingOrder } from './src/lib/reading-order.ts'

/** Another site is at /dna/next/ (D161), so no page can be there. */
const noPageNamedNext = {
	name: 'no-page-named-next',
	hooks: {
		'astro:build:done': ({ dir }) => {
			const found = namedNext(readdirSync(dir))
			if (found.length > 0)
				throw new Error(
					`/dna/next/ is the site for the next version, so no page or file can be there: ${found.join(', ')}`,
				)
		},
	},
}

export default defineConfig({
	site: 'https://cyberuni.github.io',
	// /dna/next/ and each PR preview are built under their own base, passed in SITE_BASE. The workflow moves hard-coded links there.
	base: process.env.SITE_BASE ?? '/dna',
	// A page that was renamed keeps its old address (D144).
	redirects: { '/concepts/instances': '/dna/concepts/views/', '/using/dashboard': '/dna/using/gui/' },
	integrations: [
		noPageNamedNext,
		starlight({
			title: 'DNA',
			description: 'Datum Network Architecture: a database with one building block, the datum.',
			logo: { src: './public/favicon.svg', alt: '' },
			// Old addresses of parts of a page, and the banner of /dna/next/.
			routeMiddleware: ['./src/lib/moved.ts', ...(isNext(process.env.SITE_BASE ?? '') ? ['./src/lib/next.ts'] : [])],
			customCss: ['./src/styles/tables.css'],
			head: [
				{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/dna/apple-touch-icon.png' } },
				{ tag: 'meta', attrs: { property: 'og:image', content: 'https://cyberuni.github.io/dna/social.png' } },
				{ tag: 'meta', attrs: { name: 'twitter:image', content: 'https://cyberuni.github.io/dna/social.png' } },
			],
			// It runs inside the build, before the workflow moves links under SITE_BASE, so it is skipped there.
			plugins: process.env.SITE_BASE ? [] : [starlightLinksValidator()],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/cyberuni/dna' }],
			sidebar: readingOrder,
			// Until the next release: see the file.
			components: { MarkdownContent: './src/components/ReleaseNote.astro' },
			editLink: {
				baseUrl: 'https://github.com/cyberuni/dna/edit/main/apps/web/',
			},
		}),
	],
})
