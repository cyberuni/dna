// What decides whether the client may be published, and whether the packed client works. The publishing itself runs only
// on GitHub and npm.

import assert from 'node:assert/strict'
import { execFile, execFileSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { promisify } from 'node:util'
import { nodeLines, reasons } from './client-check.mjs'
import { tryPacked } from './client-try.mjs'

const here = (path) => fileURLToPath(new URL(path, import.meta.url))
const manifest = JSON.parse(readFileSync(here('../package.json'), 'utf8'))
const folder = mkdtempSync(join(tmpdir(), 'dna-publish-'))
after(() => rmSync(folder, { recursive: true, force: true }))

const asked = { name: 'release', protection_rules: [{ type: 'required_reviewers', reviewers: [{ type: 'User' }] }] }
const good = {
	ref: 'refs/heads/main',
	name: '@cyberuni/dna',
	version: '0.10.0',
	published: ['0.0.0', '0.9.1'],
	environments: [asked],
}

test('R957, R966: what may be published, and what may not', () => {
	assert.deepEqual(reasons(good), [])
	for (const other of ['0.10.0', '0.10.1', '1.0.0'])
		assert.match(reasons({ ...good, published: ['0.9.1', other] }).join(), /not newer than/, 'R957')
	assert.match(reasons({ ...good, ref: 'refs/heads/feat/x' }).join(), /from the branch main/, 'R966')
	assert.match(reasons({ ...good, version: '0.10.0-rc.1' }).join(), /not three numbers/)
	assert.match(reasons({ ...good, environments: [] }).join(), /no required reviewer/, 'R954')
	assert.match(reasons({ ...good, published: undefined }).join(), /first publishes version 0\.0\.0/, 'R969')
})

test('R953: every release line of Node that is supported on the day, from the lowest the client takes', () => {
	const line = (start, end) => ({ start, end })
	const schedule = {
		'v0.12': line('2015-02-06', '2016-12-31'),
		v20: line('2023-04-18', '2030-01-01'),
		v22: line('2024-04-24', '2027-04-30'),
		v24: line('2025-05-06', '2028-04-30'),
		v25: line('2025-10-15', '2026-06-01'),
		v26: line('2026-05-05', '2029-04-30'),
		v27: line('2027-04-22', '2030-04-30'),
	}
	assert.deepEqual(nodeLines(schedule, '2026-12-24', 22), [22, 24, 26])
	assert.deepEqual(nodeLines(schedule, '2027-04-30', 22), [24, 26, 27])
})

test('R957, R966: the check asks npm, and refuses before anyone is asked for a yes', async () => {
	const npm = createServer((request, answer) => {
		if (request.url === '/schedule') return answer.end('{"v24":{"start":"2000-01-01","end":"2999-01-01"}}')
		const [, had] = request.url.split('/')
		if (had === 'none') return answer.writeHead(404).end('{}')
		// A version that was withdrawn is named only under `time`.
		answer.setHeader('content-type', 'application/json')
		answer.end(JSON.stringify({ time: { created: 'x', modified: 'x', [had]: 'x' }, versions: {} }))
	})
	await new Promise((listening) => npm.listen(0, '127.0.0.1', listening))
	writeFileSync(join(folder, 'gh'), `#!/bin/sh\necho '${JSON.stringify({ environments: [asked] })}'\n`, {
		mode: 0o755,
	})
	const address = `http://127.0.0.1:${npm.address().port}`
	const check = async (had, ref = 'refs/heads/main') => {
		const output = join(folder, 'output')
		rmSync(output, { force: true })
		const env = {
			...process.env,
			PATH: `${folder}:${process.env.PATH}`,
			GITHUB_REF: ref,
			GITHUB_REPOSITORY: 'a/b',
			GITHUB_OUTPUT: output,
			DNA_NPM_REGISTRY: `${address}/${had}`,
			DNA_NODE_SCHEDULE: `${address}/schedule`,
		}
		const ended = await promisify(execFile)(process.execPath, [here('client-check.mjs')], { env }).then(
			() => ({ status: 0 }),
			(error) => ({ status: error.code, said: error.stderr }),
		)
		return { ...ended, output: existsSync(output) ? readFileSync(output, 'utf8') : '' }
	}
	try {
		const yes = await check('0.0.0')
		assert.equal(yes.status, 0, yes.said)
		assert.equal(yes.output, `version=${manifest.version}\nnode=[24]\n`)
		for (const [had, ref] of [[manifest.version], ['999.0.0'], ['none'], ['0.0.0', 'refs/heads/x']]) {
			const no = await check(had, ref)
			assert.equal(no.status, 1, `${had} ${ref}`)
			assert.equal(no.output, '')
		}
	} finally {
		npm.close()
	}
})

test('R954, R955, R953: the workflow asks, keeps no token, and publishes the file that was tested', () => {
	const workflow = readFileSync(here('../../../.github/workflows/publish-client.yml'), 'utf8')
	const [before, publish] = workflow.split('\n  publish:\n')
	assert.match(publish, /needs: \[pack, test\]/, 'R953')
	assert.match(publish, /\n {4}environment: release\n/, 'R954')
	assert.match(publish, /id-token: write/)
	assert.doesNotMatch(before, /id-token|environment:/, 'R954: no other job can publish')
	assert.doesNotMatch(workflow, /secrets\.|NODE_AUTH_TOKEN|NPM_TOKEN|_authToken/, 'R955')
	assert.equal(workflow.match(/npm pack/g).length, 1, 'R953')
	assert.doesNotMatch(publish, /npm pack/, 'R953: what is published was packed before the tests')
	const downloads = workflow.split('uses: actions/download-artifact@').slice(1)
	assert.equal(downloads.length, 2)
	for (const download of downloads)
		assert.match(
			download,
			/^\S+\n\s+with:\n\s+artifact-ids: \$\{\{ needs\.pack\.outputs\.packed \}\}\n/,
			'R953: that very file',
		)
})

test('R956, R959: the package names its repository, and its readme says how to add and use it', () => {
	assert.equal(manifest.private, undefined)
	assert.equal(manifest.repository.url, 'git+https://github.com/cyberuni/dna.git', 'R956: npm compares it')
	const readme = readFileSync(here('../README.md'), 'utf8')
	for (const said of ['npm install @cyberuni/dna', 'install.sh | sh', "from '@cyberuni/dna'"])
		assert.ok(readme.includes(said), `R959: ${said}`)
})

test('R950, R951: the packed client works in an empty project outside the repository', () => {
	execFileSync('npm', ['pack', '--pack-destination', folder], { cwd: here('..'), stdio: 'pipe' })
	const program = process.env.DNA ?? here('../target/debug/dna')
	tryPacked(join(folder, `cyberuni-dna-${manifest.version}.tgz`), program)
})
