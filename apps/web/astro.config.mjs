import starlight from '@astrojs/starlight'
import { defineConfig } from 'astro/config'
import starlightLinksValidator from 'starlight-links-validator'
import { readingOrder } from './src/lib/reading-order.ts'

export default defineConfig({
	site: 'https://cyberuni.github.io',
	// A PR preview builds under its own base, passed in SITE_BASE. The workflow moves hard-coded links there.
	base: process.env.SITE_BASE ?? '/dna',
	// A page that was renamed keeps its old address (D144).
	redirects: { '/concepts/instances': '/dna/concepts/views/' },
	integrations: [
		starlight({
			title: 'DNA',
			description: 'Datum Network Architecture: a database with one building block, the datum.',
			logo: { src: './public/favicon.svg', alt: '' },
			head: [
				{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/dna/apple-touch-icon.png' } },
				{ tag: 'meta', attrs: { property: 'og:image', content: 'https://cyberuni.github.io/dna/social.png' } },
				{ tag: 'meta', attrs: { name: 'twitter:image', content: 'https://cyberuni.github.io/dna/social.png' } },
			],
			// It runs inside the build, before the preview workflow moves links into the preview, so a preview skips it.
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
