// Issues of GitHub in DNA. GitHub stays their home: this only reads them, and says so in every fact.

import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { dna } from '@cyberuni/dna'

const [store, action, about, ...words] = process.argv.slice(2)
const { ask } = dna({ store })
const asked = { instance: 'work' }

/** The datum with a handle, or a new one for the capture that is being made. */
async function find(handle) {
  return (await ask({ do: 'handle', handle, asked })).datums[0]
}
const make = (key, handle, ...about) => [{ key }, { key: `${key}-handle`, content: handle }, { connects: { alias: `#${key}-handle`, of: `#${key}` } }, ...about]

async function start() {
  if ((await ask({ do: 'instances' })).instances.length === 0) {
    const { by } = await ask({ do: 'set-up', name: 'work', by: 'me', voices: ['me'] })
    const datums = [
      ...make('github', 'github.com', { content: 'GitHub', connects: { subject: '#github', field: 'name' } }),
      ...['state', 'mentions', 'note'].flatMap((field) => make(field, `field:${field}`, { content: field, connects: { subject: `#${field}`, field: 'name' } })),
    ]
    await ask({ do: 'capture', by, datums })
    // An issue mentions several others, and has several notes. They do not contradict each other.
    const [{ id }] = (await ask({ do: 'instances' })).instances
    const several = await Promise.all(['mentions', 'note'].map((field) => find(`field:${field}`)))
    const rules = several.map((field) => ({ connects: { instance: id, reads: field, 'by rule': 'every' } }))
    await ask({ do: 'capture', by, datums: rules })
  }
  const [{ voices }] = (await ask({ do: 'instances' })).instances
  const fields = { name: 'name' }
  for (const field of ['state', 'mentions', 'note']) fields[field] = await find(`field:${field}`)
  return { me: voices[0], github: await find('github.com'), fields }
}

const { me, github, fields } = await start()

/** What holds for a thing now, by field. */
async function stateOf(thing) {
  const { state, names } = await ask({ do: 'state', thing, asked })
  return { names, facts: new Map(state.map((one) => [one.field, one.facts ?? []])) }
}

/** The issues of a repository, from the GitHub CLI, or from a file with the same JSON. */
function issues(repository) {
  if (words[0]) return JSON.parse(readFileSync(words[0], 'utf8'))
  const args = ['issue', 'list', '--repo', repository, '--state', 'all', '--limit', '1000', '--json', 'number,title,state,updatedAt,body']
  return JSON.parse(execFileSync('gh', args, { encoding: 'utf8', maxBuffer: 1 << 28 }))
}

async function read(repository) {
  const found = issues(repository).toSorted((a, b) => a.number - b.number)
  const known = new Map()
  for (const { number } of found) known.set(number, await find(`${repository}#${number}`))
  // Issues mention each other in any order, so each gets its identity first.
  const fresh = found.filter(({ number }) => !known.get(number))
  if (fresh.length) {
    const datums = fresh.flatMap(({ number }) => make(`i${number}`, `${repository}#${number}`))
    const { keys } = await ask({ do: 'capture', by: me, from: github, datums })
    for (const { number } of fresh) known.set(number, keys[`i${number}`])
  }
  let changed = 0
  for (const issue of found) {
    const subject = known.get(issue.number)
    const { facts } = await stateOf(subject)
    const says = (field) => (facts.get(field) ?? []).map((fact) => fact.content ?? fact.connects.value?.[0])
    const datums = [{ key: 'when', content: issue.updatedAt }]
    // GitHub says since when only for the whole issue. That is when DNA takes a change to hold from.
    const fact = (field, value) => datums.push({ ...value, connects: { subject, field, 'starts at': '#when', ...value.connects } })
    if (says(fields.name)[0] !== issue.title) fact(fields.name, { content: issue.title })
    if (says(fields.state)[0] !== issue.state.toLowerCase()) fact(fields.state, { content: issue.state.toLowerCase() })
    const mentioned = new Set([...(issue.body ?? '').matchAll(/(?<![\w/])#(\d+)\b/g)].map(([, number]) => known.get(Number(number))))
    for (const other of mentioned) {
      if (other && other !== subject && !says(fields.mentions).includes(other)) fact(fields.mentions, { connects: { value: other } })
    }
    if (datums.length === 1) continue
    changed++
    await ask({ do: 'capture', by: me, from: github, datums })
  }
  console.log(`${found.length} issues read, ${changed} of them new or changed.`)
}

async function wanted(handle) {
  const thing = await find(handle)
  if (!thing) throw new Error(`DNA knows nothing with the handle ${handle}. Read its repository first.`)
  return thing
}

async function show(handle) {
  const { facts, names } = await stateOf(await wanted(handle))
  for (const [field, all] of facts) {
    for (const fact of all) console.log(`${names[field] ?? field}: ${fact.content ?? names[fact.connects.value[0]]}`)
  }
}

/** A note rests on what GitHub said of the issue at that moment. */
async function note(handle) {
  const subject = await wanted(handle)
  const { facts } = await stateOf(subject)
  const rests = [fields.name, fields.state].flatMap((field) => (facts.get(field) ?? []).map((fact) => fact.id))
  await ask({ do: 'capture', by: me, datums: [{ content: words.join(' '), connects: { subject, field: fields.note, 'derived from': rests } }] })
  console.log('Noted.')
}

/** A note is stale when a fact that it rests on does not hold any more. */
async function stale() {
  const { answers } = await ask({ do: 'connecting', connects: [{ to: fields.note, role: 'field' }], asked })
  let count = 0
  for (const one of answers[0].datums) {
    const { facts, names } = await stateOf(one.connects.subject[0])
    const holds = new Set([...facts.values()].flat().map((fact) => fact.id))
    const gone = one.connects['derived from'].filter((id) => !holds.has(id))
    if (!gone.length) continue
    count++
    const was = (await ask({ do: 'get', ids: gone })).datums.map((fact) => `it said “${fact.content}”`)
    console.log(`“${one.content}” about “${names[one.connects.subject[0]]}”: ${was.join(', ')}`)
  }
  console.log(count === 1 ? '1 note is stale.' : `${count} notes are stale.`)
}

const actions = { read, show, note, stale }
if (!actions[action]) throw new Error('Say what to do: read, show, note or stale.')
await actions[action](about)
