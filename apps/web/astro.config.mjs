import starlight from '@astrojs/starlight'
import { defineConfig } from 'astro/config'
import starlightLinksValidator from 'starlight-links-validator'

export default defineConfig({
	site: 'https://cyberuni.github.io',
	base: '/dna',
	integrations: [
		starlight({
			title: 'DNA',
			description:
				'Datum Network Architecture: how facts about the world are identified, changed, related, typed, grouped and viewed across stores.',
			plugins: [starlightLinksValidator()],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/cyberuni/dna' }],
			// Listed by hand, because the order is the reading order.
			sidebar: [
				{ label: 'What is DNA', link: '/what-is-dna/' },
				{ label: 'DNA in ten slides', link: '/tour/' },
				{ label: 'Principles', link: '/principles/' },
				{
					label: 'Concepts',
					items: [
						{ label: 'Datum', link: '/concepts/datum/' },
						{ label: 'Identity', link: '/concepts/identity/' },
						{ label: 'Values and change', link: '/concepts/values-and-change/' },
						{ label: 'Time', link: '/concepts/time/' },
						{ label: 'Relations', link: '/concepts/relations/' },
						{ label: 'Events', link: '/concepts/events/' },
						{ label: 'Types', link: '/concepts/types/' },
						{ label: 'Instances', link: '/concepts/instances/' },
						{ label: 'Sets and scope', link: '/concepts/sets-and-scope/' },
						{ label: 'Views', link: '/concepts/views/' },
						{ label: 'Dependencies and change', link: '/concepts/dependencies-and-change/' },
						{ label: 'Context', link: '/concepts/context/' },
						{ label: 'Splitting and merging', link: '/concepts/splitting-and-merging/' },
					],
				},
				{ label: 'Implementing DNA', link: '/implementing/' },
				{ label: 'Implementations', link: '/implementations/' },
				{ label: 'Related work', link: '/related-work/' },
				{ label: 'Open questions', link: '/open-questions/' },
				{
					label: 'Specification',
					link: 'https://github.com/cyberuni/dna/blob/main/spec.md',
					attrs: { target: '_blank', rel: 'noopener' },
				},
			],
			editLink: {
				baseUrl: 'https://github.com/cyberuni/dna/edit/main/apps/web/',
			},
		}),
	],
})
