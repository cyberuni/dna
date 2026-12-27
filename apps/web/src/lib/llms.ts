import type { Entry, Group } from './reading-order.ts'

export interface Site {
	/** Where the site is, with the slash at the end. */
	home: string
	/** The version of DNA that the pages describe. */
	version: string
	/** Where the released site is, when these pages describe the next version. */
	released?: string
	/** What each page is about, by its path in the site, such as `/start/`. */
	about: Map<string, string>
}

/** The index of the site for agents, as https://llmstxt.org describes it. */
export function llmsText(order: (Entry | Group)[], site: Site): string {
	const line = ({ label, link }: Entry) => {
		if (/^https?:/.test(link)) return `- [${label}](${link})`
		const about = site.about.get(link)
		if (!about) throw new Error(`${link} is in the reading order, but no page there says what it is about`)
		return `- [${label}](${new URL(link.slice(1), site.home)}): ${about}`
	}
	const describes = site.released
		? `These pages describe the next version of DNA. For the version that you can install, read the released site, at \`${site.released}\`.`
		: `These pages describe DNA ${site.version}.`
	const isGroup = (one: Entry | Group): one is Group => 'items' in one
	const section = (label: string, entries: Entry[]) => [`## ${label}`, '', ...entries.map(line), '']
	return [
		'# DNA',
		'',
		'> DNA is a database with one building block, the datum. A person is a datum, an event is a datum, and so is the connection between them. You can say more about any of them, at any time, by connecting a new datum to it.',
		'',
		`${describes} An installed \`dna\` can be another version: \`dna --version\` tells which, and for exact commands \`dna <command> --help\` is right.`,
		'',
		...section(
			'Start here',
			order.filter((one): one is Entry => !isGroup(one)),
		),
		...order.filter(isGroup).flatMap((group) => section(group.label, group.items)),
	]
		.join('\n')
		.trimEnd()
		.concat('\n')
}

/** The version in a Cargo.toml. */
export function versionIn(manifest: string): string {
	const version = /^\[package\][^[]*?^version = "([^"]+)"/ms.exec(manifest)?.[1]
	if (!version) throw new Error('the manifest names no version')
	return version
}
