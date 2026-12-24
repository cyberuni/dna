import starlight from '@astrojs/starlight'
import { defineConfig } from 'astro/config'
import starlightLinksValidator from 'starlight-links-validator'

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
			// Listed by hand, because the order is the reading order.
			sidebar: [
				{ label: 'What is DNA', link: '/what-is-dna/' },
				{ label: 'Get started', link: '/start/' },
				{ label: 'DNA in ten slides', link: '/tour/' },
				{ label: 'Rules', link: '/principles/' },
				{
					label: 'Playbooks',
					items: [
						{ label: "Keep a project's decisions", link: '/playbooks/decisions/' },
						{ label: 'Give an agent a memory', link: '/playbooks/agent-memory/' },
						{ label: 'Hand work to an agent', link: '/playbooks/hand-work-to-an-agent/' },
						{ label: 'Know when a summary is out of date', link: '/playbooks/stale-summaries/' },
						{ label: 'Keep a todo list', link: '/playbooks/todo-list/' },
						{ label: 'Grow a mind map', link: '/playbooks/mind-map/' },
						{ label: 'Keep a second brain', link: '/playbooks/second-brain/' },
					],
				},
				{
					label: 'Using DNA',
					items: [
						{ label: 'Command line', link: '/using/command-line/' },
						{ label: 'Dashboard', link: '/using/dashboard/' },
						{ label: 'Agents', link: '/using/agents/' },
						{ label: 'Programs', link: '/using/programs/' },
						{ label: 'Copies', link: '/using/copies/' },
						{ label: 'Speed and limits', link: '/using/speed/' },
					],
				},
				{
					label: 'Concepts',
					items: [
						{ label: 'Datum', link: '/concepts/datum/' },
						{ label: 'Identity', link: '/concepts/identity/' },
						{ label: 'Facts and edits', link: '/concepts/facts-and-edits/' },
						{ label: 'Connections', link: '/concepts/connections/' },
						{ label: 'Events', link: '/concepts/events/' },
						{ label: 'Time', link: '/concepts/time/' },
						{ label: 'Asking', link: '/concepts/asking/' },
						{ label: 'Sets and scope', link: '/concepts/sets-and-scope/' },
						{ label: 'Types', link: '/concepts/types/' },
						{ label: 'Instances', link: '/concepts/instances/' },
						{ label: 'Splitting and merging', link: '/concepts/splitting-and-merging/' },
						{ label: 'Kept answers', link: '/concepts/kept-answers/' },
						{ label: 'Context', link: '/concepts/context/' },
					],
				},
				{ label: 'Datums in other stores', link: '/implementing/' },
				{ label: 'Applications', link: '/implementations/' },
				{
					label: 'cynapse on DNA',
					items: [
						{ label: 'What cynapse is', link: '/cynapse/' },
						{ label: 'For runtimes', link: '/cynapse/runtimes/' },
						{ label: 'For agents', link: '/cynapse/agents/' },
						{ label: 'For people and tools', link: '/cynapse/people/' },
						{ label: 'As a network', link: '/cynapse/network/' },
						{ label: 'Findings', link: '/cynapse/findings/' },
					],
				},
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
