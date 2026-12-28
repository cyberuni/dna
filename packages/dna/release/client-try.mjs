// Tries the packed client as an application meets it: installed in an empty project outside the repository, with a
// `dna` program. Run as `node client-try.mjs <package.tgz> <dna program>`.

import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const manifest = JSON.parse(readFileSync(join(here, '../package.json'), 'utf8'))

/** What an application does first: it captures a datum, and reads it back. It runs as TypeScript and as JavaScript. */
const application = (types) => `import { dna${types ? ', type Id' : ''} } from '@cyberuni/dna'

const { ask } = dna({ store: 'try.dna' })
const { by } = await ask({ do: 'new-view', name: 'try', by: 'Ada', include: ['Ada'] })
const { keys } = await ask({
	do: 'capture',
	by,
	view: 'try',
	datums: [{ key: 'mara' }, { content: 'Mara', connects: { subject: '#mara', field: 'dna:name' } }],
})
const thing${types ? ': Id' : ''} = keys.mara
const { state } = await ask({ do: 'state', thing, asked: { view: 'try' } })
if (state[0]?.facts?.[0]?.content !== 'Mara') throw new Error('the datum was not read back')
`

export function tryPacked(packed, program) {
	const project = mkdtempSync(join(tmpdir(), 'dna-client-try-'))
	const run = (command, args, options) =>
		execFileSync(command, args, { cwd: project, encoding: 'utf8', stdio: 'pipe', ...options })
	const env = { ...process.env, DNA_PROGRAM: program, DNA: program }
	// Nothing of the person who runs this is found or changed.
	delete env.DNA_STORE
	delete env.NODE_TEST_CONTEXT
	try {
		writeFileSync(join(project, 'package.json'), '{ "name": "try", "private": true, "type": "module" }')
		run('npm', ['install', '--no-audit', '--no-fund', resolve(packed)])

		const installed = join(project, 'node_modules/@cyberuni/dna')
		assert.deepEqual(
			readdirSync(join(project, 'node_modules')).filter((one) => !one.startsWith('.')),
			['@cyberuni'],
			'R541: it installs no other package',
		)
		assert.deepEqual(
			readdirSync(installed, { recursive: true }).sort(),
			['LICENSE', 'README.md', 'client', 'client/index.d.ts', 'client/index.js', 'package.json'],
			'R951: only the client, its types, and what describes the package',
		)
		const { scripts = {}, bin, gypfile } = JSON.parse(readFileSync(join(installed, 'package.json'), 'utf8'))
		for (const hook of ['preinstall', 'install', 'postinstall'])
			assert.equal(scripts[hook], undefined, `R951: adding it runs nothing, and not ${hook}`)
		assert.equal(bin ?? gypfile, undefined, 'R951')

		writeFileSync(join(project, 'application.js'), application(false))
		env.HOME = project
		run(process.execPath, ['application.js'], { env })
		kill(join(project, 'try.dna.door'))

		// The compiler of the repository, or else the same one from npm.
		const compiler = join(project, 'node_modules/typescript')
		try {
			const found = createRequire(import.meta.url).resolve('typescript/package.json')
			symlinkSync(dirname(found), compiler)
		} catch {
			run('npm', ['install', '--no-audit', '--no-fund', `typescript@${manifest.devDependencies.typescript}`])
		}
		writeFileSync(join(project, 'application.ts'), application(true))
		const types = ['--noEmit', '--strict', '--target', 'es2023', '--module', 'nodenext']
		const libraries = ['--lib', 'es2023,dom,dom.asynciterable']
		run(process.execPath, [join(compiler, 'bin/tsc'), ...types, ...libraries, 'application.ts'])

		// The tests of the client, beside the files that npm gave and not those of the repository.
		const under = join(project, 'under-test')
		cpSync(installed, under, { recursive: true })
		for (const file of ['client.test.mjs', 'types.check.ts'])
			cpSync(join(here, '../client', file), join(under, 'client', file))
		run(process.execPath, ['--test', join(under, 'client/client.test.mjs')], { env })
		assert.ok(!existsSync(join(under, 'client/checked.gen.ts')))
	} catch (error) {
		if (error.stdout) error.message += `\n${error.stdout}\n${error.stderr}`
		throw error
	} finally {
		kill(join(project, 'try.dna.door'))
		rmSync(project, { recursive: true, force: true, maxRetries: 5 })
	}
}

/** Stops the service that left this door, when one did. */
function kill(door) {
	try {
		process.kill(JSON.parse(readFileSync(door, 'utf8')).process)
	} catch {}
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
	const [packed, program] = process.argv.slice(2)
	tryPacked(packed, resolve(program))
	process.stdout.write(`The client in ${packed} works on Node ${process.versions.node} with ${program}.\n`)
}
