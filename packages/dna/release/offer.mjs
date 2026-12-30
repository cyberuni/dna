// Offers the programs in the folder it is given, once `check.mjs` allows it: all in one step, or none.

import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { allowed, ask, notes } from './check.mjs'

/** The program for each supported system. */
export const programs = ['dna-linux-x64', 'dna-linux-arm64', 'dna-macos-x64', 'dna-macos-arm64']

/** The pages that have to name the install command, as install#R869 says. Until the first release, it installs nothing. */
export const pages = ['README.md', 'apps/web/src/content/docs/start.mdx']

/** What is left to do once a version is offered. Nothing when every page names the install command. */
export function leftToDo(read) {
	const command = 'curl -fsSL https://cyberuni.github.io/dna/install.sh | sh'
	const without = pages.filter((page) => !read(page).includes(command))
	return without.length
		? `A version is offered, so these have to name the install command now (install#R869): ${without.join(', ')}\n  ${command}`
		: ''
}

export const checksum = (file) => createHash('sha256').update(readFileSync(file)).digest('hex')

function main() {
	const folder = process.argv[2]
	const { GITHUB_REPOSITORY: repository, GITHUB_SHA: commit } = process.env
	const version = allowed()

	// Each checksum was written where the program was tested. A file that is missing ends this too.
	const sums = programs.map((name) => readFileSync(join(folder, `${name}.sha256`), 'utf8'))
	for (const [at, name] of programs.entries()) {
		if (sums[at] !== `${checksum(join(folder, name))}  ${name}\n`)
			throw new Error(`${name} is not the one that was tested`)
	}
	writeFileSync(join(folder, 'SHA256SUMS'), sums.join(''))

	// A release that was stopped leaves a draft, which nobody else sees, and which has no tag.
	const leftover = `.[] | select(.draft and .tag_name == "v${version}" and .author.login == "github-actions[bot]") | .id`
	for (const id of ask('--paginate', `repos/${repository}/releases?per_page=100`, '--jq', leftover))
		ask('--method', 'DELETE', `repos/${repository}/releases/${id}`)

	// This makes a draft, uploads every file to it, and then makes it public with its tag, in one request.
	const files = [...programs, 'SHA256SUMS'].map((name) => join(folder, name))
	// GitHub puts the list of pull requests that it makes under the notes.
	const text = ['--notes-file', notes(version), '--generate-notes']
	const about = ['--target', commit, '--title', `DNA ${version}`, ...text, '--latest']
	execFileSync('gh', ['release', 'create', `v${version}`, ...files, ...about, '--repo', repository], {
		stdio: 'inherit',
	})
	const left = leftToDo((page) => readFileSync(new URL(`../../../${page}`, import.meta.url), 'utf8'))
	if (left) process.stdout.write(`${left}\n`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
