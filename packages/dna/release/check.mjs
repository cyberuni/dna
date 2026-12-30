// Says whether the version in Cargo.toml may be offered, and prints it. The workflow `release` asks before it builds,
// and again before it publishes, because days can pass until the owner says yes.

import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const numbers = (version) => version.split('.').map(Number)

export function isNewer(one, other) {
	const [a, b] = [numbers(one), numbers(other)]
	const at = a.findIndex((number, index) => number !== b[index])
	return at >= 0 && a[at] > b[at]
}

/** What is new in this version and what a reader has to change. The page of the release begins with it. */
export const notes = (version) => fileURLToPath(new URL(`notes/${version}.md`, import.meta.url))

/** Whether somebody wrote these notes. */
export const hasNotes = (version) => existsSync(notes(version)) && readFileSync(notes(version), 'utf8').trim() !== ''

/**
 * Every reason why this version may not be offered. `tags` and `environments` are those of the repository, and `isNoted`
 * says whether the version has notes.
 */
export function reasons({ ref, version, tags, environments, isNoted }) {
	const found = []
	if (ref !== 'refs/heads/main') found.push(`A version is released from main, and not from ${ref}.`)
	if (/^\d+\.\d+\.\d+$/.test(version)) {
		const released = tags.filter((tag) => /^v\d+\.\d+\.\d+$/.test(tag)).map((tag) => tag.slice(1))
		// GitHub makes the tag in the step that offers a version, and it stays when the release is deleted. So the tags
		// are the versions that were offered, and a release that was stopped before that step can be run again (D114).
		for (const other of released.filter((other) => !isNewer(version, other)))
			found.push(
				`Version ${version} is not newer than ${other}, which has a tag. Raise the version in packages/dna/Cargo.toml. If ${other} was never offered, delete its tag instead.`,
			)
		if (!isNoted)
			found.push(
				`Version ${version} has no notes. Write what is new in it, and what a reader has to change, in packages/dna/release/notes/${version}.md.`,
			)
	} else found.push(`Version ${version} is not three numbers, such as 1.2.3.`)
	found.push(...unasked(environments))
	return found
}

/** Why nobody would be asked for a yes. */
export function unasked(environments) {
	const release = environments.find(({ name }) => name === 'release')
	// GitHub makes an environment that does not exist by itself, and that one waits for nobody.
	if (release?.protection_rules?.some((rule) => rule.type === 'required_reviewers' && rule.reviewers?.length > 0))
		return []
	return ['The environment `release` has no required reviewer, so nobody would be asked. Set one in the settings.']
}

/** Asks GitHub, and gives the lines of its answer. */
export function ask(...given) {
	return execFileSync('gh', ['api', ...given], { encoding: 'utf8' })
		.split('\n')
		.filter((line) => line !== '')
}

/** The version in Cargo.toml, when it may be offered. Otherwise the process ends here, and says why. */
export function allowed() {
	const { GITHUB_REF: ref, GITHUB_REPOSITORY: repository } = process.env
	const version = /^version = "(.+)"$/m.exec(readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8'))[1]
	const tags = ask('--paginate', `repos/${repository}/git/matching-refs/tags/v`, '--jq', '.[].ref').map((tag) =>
		tag.replace('refs/tags/', ''),
	)
	const { environments } = JSON.parse(ask(`repos/${repository}/environments?per_page=100`).join(''))
	const found = reasons({ ref, version, tags, environments, isNoted: hasNotes(version) })
	if (found.length > 0) {
		process.stderr.write(`${found.join('\n')}\n`)
		process.exit(1)
	}
	return version
}

if (process.argv[1] === fileURLToPath(import.meta.url)) process.stdout.write(`${allowed()}\n`)
