import starlight from '@astrojs/starlight'
import { defineConfig } from 'astro/config'
import starlightLinksValidator from 'starlight-links-validator'
import { readingOrder } from './src/lib/reading-order.ts'

export default defineConfig({
	site: 'https://cyberuni.github.io',
	base: '/dna',
	integrations: [
		starlight({
			title: 'DNA',
			description: 'Datum Network Architecture: a way to remember anything about the world as a network of datums.',
			logo: { src: './public/favicon.svg', alt: '' },
			head: [
				{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/dna/apple-touch-icon.png' } },
				{ tag: 'meta', attrs: { property: 'og:image', content: 'https://cyberuni.github.io/dna/social.png' } },
				{ tag: 'meta', attrs: { name: 'twitter:image', content: 'https://cyberuni.github.io/dna/social.png' } },
			],
			plugins: [starlightLinksValidator()],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/cyberuni/dna' }],
			sidebar: readingOrder,
			editLink: {
				baseUrl: 'https://github.com/cyberuni/dna/edit/main/apps/web/',
			},
		}),
	],
})
