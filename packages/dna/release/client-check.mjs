// Says whether the version of the client in package.json may be published to npm, and on which Node lines to test it.
// The workflow `publish-client` asks before anyone is asked for a yes, and again after it, because days can pass.

import { appendFileSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { ask, isNewer, unasked } from './check.mjs'

/**
 * Every reason why this version may not be published. `published` holds every version that npm ever had, also one that
 * was withdrawn, and is `undefined` when npm does not have the package.
 */
export function reasons({ ref, name, version, published, environments }) {
	const found = []
	if (ref !== 'refs/heads/main') found.push(`${name} is published from the branch main, and not from ${ref}.`)
	if (!/^\d+\.\d+\.\d+$/.test(version)) found.push(`Version ${version} is not three numbers, such as 1.2.3.`)
	else if (!published)
		found.push(
			`npm has no package ${name} yet, and it only trusts a release of a package that it has. The owner first publishes version 0.0.0 by hand, with no code, and sets this workflow as its trusted publisher.`,
		)
	else {
		const newer = published.filter((other) => /^\d+\.\d+\.\d+$/.test(other) && !isNewer(version, other))
		for (const other of newer)
			found.push(
				`Version ${version} of ${name} is not newer than ${other}, which npm has or had. Raise "version" in packages/dna/package.json.`,
			)
	}
	found.push(...unasked(environments))
	return found
}

/** The major number of each release line of Node that Node supports on this day, from the lowest one the client takes. */
export function nodeLines(schedule, today, lowest) {
	return Object.entries(schedule)
		.filter(([, { start, end }]) => start <= today && today < end)
		.map(([line]) => Number(line.slice(1)))
		.filter((major) => major >= lowest)
		.sort((one, other) => one - other)
}

async function get(address) {
	const answer = await fetch(address)
	if (answer.status === 404) return
	if (!answer.ok) throw new Error(`${address} answered ${answer.status}`)
	return answer.json()
}

async function main() {
	const { GITHUB_REF: ref, GITHUB_REPOSITORY: repository, GITHUB_OUTPUT: output } = process.env
	// Other addresses are for tests.
	const registry = process.env.DNA_NPM_REGISTRY ?? 'https://registry.npmjs.org'
	const releases =
		process.env.DNA_NODE_SCHEDULE ?? 'https://raw.githubusercontent.com/nodejs/Release/main/schedule.json'
	const { name, version, engines } = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'))

	// `time` names every version that was ever published. `versions` leaves out those that were withdrawn.
	const had = await get(`${registry}/${encodeURIComponent(name)}`)
	const published = had && Object.keys(had.time).filter((one) => one !== 'created' && one !== 'modified')
	const { environments } = JSON.parse(ask(`repos/${repository}/environments?per_page=100`).join(''))
	const found = reasons({ ref, name, version, published, environments })
	const lowest = Number(/\d+/.exec(engines.node)[0])
	const lines = nodeLines(await get(releases), new Date().toISOString().slice(0, 10), lowest)
	if (lines.length === 0) found.push('No release line of Node is supported that the client takes.')
	if (found.length > 0) {
		process.stderr.write(`${found.join('\n')}\n`)
		process.exit(1)
	}
	const said = `version=${version}\nnode=${JSON.stringify(lines)}\n`
	if (output) appendFileSync(output, said)
	process.stdout.write(said)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main()
