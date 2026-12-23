// Says whether the version in Cargo.toml may be offered, and prints it. The workflow `release` asks before it builds,
// and again before it publishes, because days can pass until the owner says yes.

import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const numbers = (version) => version.split('.').map(Number)

function isNewer(one, other) {
	const [a, b] = [numbers(one), numbers(other)]
	const at = a.findIndex((number, index) => number !== b[index])
	return at >= 0 && a[at] > b[at]
}

/** Every reason why this version may not be offered. `tags` and `environments` are those of the repository. */
export function reasons({ ref, version, tags, environments }) {
	const found = []
	if (ref !== 'refs/heads/main') found.push(`A version is released from main, and not from ${ref}.`)
	if (/^\d+\.\d+\.\d+$/.test(version)) {
		const released = tags.filter((tag) => /^v\d+\.\d+\.\d+$/.test(tag)).map((tag) => tag.slice(1))
		// An older version would become the latest one, and the install command would put it on machines.
		for (const other of released.filter((other) => !isNewer(version, other)))
			found.push(
				`Version ${version} is not newer than ${other}, which has a tag. Raise the version in packages/dna/Cargo.toml.`,
			)
	} else found.push(`Version ${version} is not three numbers, such as 1.2.3.`)
	const release = environments.find(({ name }) => name === 'release')
	// GitHub makes an environment that does not exist by itself, and that one waits for nobody.
	if (!release?.protection_rules?.some((rule) => rule.type === 'required_reviewers' && rule.reviewers?.length > 0))
		found.push('The environment `release` has no required reviewer, so nobody would be asked. Set one in the settings.')
	return found
}

function main() {
	const { GITHUB_REF: ref, GITHUB_REPOSITORY: repository } = process.env
	const ask = (...given) => execFileSync('gh', ['api', ...given], { encoding: 'utf8' })
	const version = /^version = "(.+)"$/m.exec(readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8'))[1]
	const tags = ask('--paginate', `repos/${repository}/git/matching-refs/tags/v`, '--jq', '.[].ref')
		.split('\n')
		.map((tag) => tag.replace('refs/tags/', ''))
	const { environments } = JSON.parse(ask(`repos/${repository}/environments?per_page=100`))
	const found = reasons({ ref, version, tags, environments })
	if (found.length > 0) {
		process.stderr.write(`${found.join('\n')}\n`)
		process.exit(1)
	}
	process.stdout.write(`${version}\n`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
