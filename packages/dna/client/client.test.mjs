// The client against a real store. Run it after `cargo build`.

import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { dna } from './index.js'

const here = dirname(fileURLToPath(import.meta.url))
const program = process.env.DNA ?? join(here, '../target/debug/dna')
const folder = mkdtempSync(join(tmpdir(), 'dna-client-'))
let count = 0
const places = []
function opened() {
  const store = join(folder, `${count++}.dna`)
  places.push(store)
  const door = () => JSON.parse(readFileSync(`${store}.door`, 'utf8'))
  return { store, ...dna({ store, program }), stop: () => process.kill(door().process, 'SIGKILL') }
}
after(() => {
  for (const store of places) {
    try {
      process.kill(JSON.parse(readFileSync(`${store}.door`, 'utf8')).process)
    } catch {}
  }
  rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
})

/** Sends every request there is, and gives each answer. */
async function everything({ ask }) {
  const answers = {}
  const keep = async (request) => (answers[request.do] = await ask(request))
  const asked = { instance: 'x' }
  await keep({ do: 'set-up', name: 'x', by: 'me', voices: ['me'] })
  const { by } = answers['set-up']
  await ask({ do: 'about' })
  const { keys } = await keep({
    do: 'capture',
    by,
    datums: [
      { key: 'ann' },
      { key: 'fact', content: 'Ann', connects: { subject: '#ann', field: 'name' } },
      { key: 'thread' },
      { key: 'handle', content: 'people/ann' },
      { connects: { alias: '#handle', of: '#ann' } },
      { key: 'line' },
      { connects: { subject: '#thread', timeline: '#line' } },
      { content: 1, connects: { member: '#ann', set: '#line' } },
      { key: 'gone', content: 'gone' },
    ],
  })
  await keep({ do: 'about' })
  await keep({ do: 'instances' })
  await keep({ do: 'post', thread: keys.thread, text: 'hello', by, direction: true })
  await keep({ do: 'edit', fact: keys.fact, content: 'Anna', meaning: 'recorded wrongly', by, instance: 'x' })
  await keep({ do: 'get', ids: [keys.ann, 'subject'], instance: 'x' })
  await keep({ do: 'state', thing: keys.ann, asked })
  await keep({ do: 'members', set: keys.thread, fields: ['text'], part: { from: 'last', most: 5 }, asked })
  await keep({ do: 'timeline', scope: keys.thread, asked })
  await keep({ do: 'threads', asked })
  await keep({ do: 'handle', handle: 'people/ann', asked })
  await keep({ do: 'connecting', connects: [{ to: keys.ann }], corrected_too: true, part: { most: 1 }, asked })
  await keep({ do: 'steps', from: keys.thread, ways: [{ pair: ['set', 'member'] }], asked })
  await keep({ do: 'erase', datums: [keys.gone], by })
  await keep({ do: 'drop', by, instance: 'x' }).catch((error) => {
    assert.equal(error.cause, 'nothing-may-drop')
    answers.drop = { dropped: [], record: null }
  })
  await keep({ do: 'recent', instance: 'x' })
  await keep({ do: 'changes', after: 'beginning', instance: 'x' })
  return answers
}

test('it sends every request, starts the service, and its types are what DNA says (R539, R540, R543)', async () => {
  const answers = await everything(opened())
  assert.equal(answers.state.state[0].facts[0].content, 'Anna')
  assert.equal(answers.members.sets[0].members[0].types[0], 'direction')
  // TypeScript refuses an answer that lacks a part, or has one that the types do not know.
  const lines = Object.entries(answers).map(([name, answer]) => `export const ${wordOf(name)}: Answers['${name}'] = ${JSON.stringify(answer)}`)
  const every = `type Left = Exclude<keyof Requests, ${Object.keys(answers).map((name) => `'${name}'`).join(' | ')}>\nexport const left: [Left] extends [never] ? true : Left = true`
  const checked = join(here, 'checked.gen.ts')
  writeFileSync(checked, `import type { Answers, Requests } from './index.js'\n${lines.join('\n')}\n${every}\n`)
  try {
    const compiler = join(dirname(createRequire(import.meta.url).resolve('typescript/package.json')), 'bin/tsc')
    const types = ['--noEmit', '--strict', '--target', 'es2022', '--module', 'nodenext', '--lib', 'es2023,dom,dom.asynciterable']
    execFileSync(process.execPath, [compiler, ...types, checked, join(here, 'types.check.ts')], { encoding: 'utf8', stdio: 'pipe' })
  } catch (error) {
    assert.fail(error.stdout || String(error))
  } finally {
    rmSync(checked)
  }
})
const wordOf = (name) => `of_${name.replaceAll('-', '_')}`

test('a refusal has its cause, and a missing program is told apart (R542)', async () => {
  const { ask, store } = opened()
  await assert.rejects(ask({ do: 'get', ids: ['nothing/1'] }), { name: 'DnaError', cause: 'another-store' })
  await assert.rejects(ask({ do: 'fly' }), { cause: 'not-understood' })
  await assert.rejects(dna({ store, program: join(folder, 'dna') }).ask({ do: 'about' }), { cause: 'no-dna' })
  await assert.rejects(dna({ store: '/proc/nowhere/a.dna', program }).ask({ do: 'about' }), (error) => error.cause !== 'no-dna' && error.message.length > 0)
})

test('it goes on when the service stopped, and nothing is done twice (R540)', async () => {
  const { ask, stop } = opened()
  const { by } = await ask({ do: 'set-up', name: 'x', by: 'me', voices: ['me'] })
  for (let at = 0; at < 5; at++) {
    stop()
    await Promise.all([0, 1, 2].map((one) => ask({ do: 'capture', by, datums: [{ content: at * 3 + one }] })))
  }
  const { changes } = await ask({ do: 'changes' })
  const said = changes.slice(1).map((change) => change.datums[0].content)
  assert.deepEqual(said.toSorted((a, b) => a - b), Array.from({ length: 15 }, (_, at) => at))
})

test('it follows changes from now, each once, also when the service is killed', async () => {
  const { ask, follow, stop } = opened()
  const { by } = await ask({ do: 'set-up', name: 'x', by: 'me', voices: ['me'] })
  const ending = new AbortController()
  const heard = []
  const following = (async () => {
    for await (const change of follow({ signal: ending.signal })) {
      heard.push(change.datums[0].content)
      if (heard.length === 6) ending.abort()
    }
  })()
  await new Promise((soon) => setTimeout(soon, 500))
  for (let at = 0; at < 6; at++) {
    if (at === 3) stop()
    await ask({ do: 'capture', by, datums: [{ content: at }] })
  }
  await following
  assert.deepEqual(heard, [0, 1, 2, 3, 4, 5])
})

test('a wait can be given up', async () => {
  const { ask } = opened()
  await ask({ do: 'about' })
  const since = Date.now()
  await assert.rejects(ask({ do: 'changes', after: 'now' }, { wait: 30_000, signal: AbortSignal.timeout(300) }), { name: 'TimeoutError' })
  assert.ok(Date.now() - since < 2000)
})

test('it installs nothing else (R541)', () => {
  const about = JSON.parse(readFileSync(join(here, '../package.json'), 'utf8'))
  assert.deepEqual([about.dependencies, about.peerDependencies, about.optionalDependencies], [undefined, undefined, undefined])
})
