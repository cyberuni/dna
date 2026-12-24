import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { needsMac } from './mac-sensitive.mjs'

const root = fileURLToPath(new URL('..', import.meta.url))
const script = fileURLToPath(new URL('mac-sensitive.mjs', import.meta.url))
const systems = (input) => JSON.parse(execFileSync(process.execPath, [script], { input, encoding: 'utf8' }))

test('a change to words alone needs no Mac', () => {
	assert.deepEqual(systems('README.md\napps/web/src/content/docs/start.mdx\npackages/dna/src/ask/words.rs\n'), [
		'ubuntu-latest',
	])
})

test('one file that works in another way on macOS is enough', () => {
	assert.deepEqual(systems('README.md\npackages/dna/src/service/door.rs\n'), ['ubuntu-latest', 'macos-15'])
})

test('without a list of files, macOS is tested', () => {
	assert.deepEqual(systems(''), ['ubuntu-latest', 'macos-15'])
})

test('each file that asks which system it runs on is in the list', () => {
	const depends =
		/target_os|target_vendor|cfg!?\((\w+\()*(unix|windows)|consts::(OS|FAMILY)|\bplatform\b|\buname\b|\bflock\b|\blibc::|std::os::|macOS|darwin/
	const files = execFileSync('git', ['ls-files', 'packages/dna', 'apps/web/public'], { cwd: root, encoding: 'utf8' })
		.split('\n')
		.filter((file) => /\.(rs|toml|mjs|js|ts|sh)$/.test(file))
	assert.ok(files.length > 50)
	const missing = files.filter((file) => depends.test(readFileSync(`${root}/${file}`, 'utf8')) && !needsMac([file]))
	assert.deepEqual(missing, [], 'add these to .github/mac-sensitive.mjs')
})
