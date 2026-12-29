// A store of its own for a test, with something of everything in it.

import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '../..')
const program = process.env.DNA ?? join(root, 'target/debug/dna')

export function store() {
	const folder = mkdtempSync(join(tmpdir(), 'dna-browse-'))
	const env = { ...process.env, DNA_STORE: join(folder, 'a.dna'), HOME: folder }
	const run = (...args) => execFileSync(program, args, { env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
	// Something is recorded in the view that the request names. Nearly all of it is in the first view here.
	let first
	const isRecorded = (request) => ['capture', 'post'].includes(request.do) && !('view' in request)
	const ask = (request) => {
		const sent = isRecorded(request) ? { ...request, view: first } : request
		const answer = JSON.parse(run('request', JSON.stringify(sent), '--format', 'json'))
		if (request.do === 'new-view') first ??= request.name
		return answer
	}
	// No view is taken for a person, so an address names one (R633).
	const inView = (page) =>
		first && !/[?&]view=/.test(page) ? `${page}${page.includes('?') ? '&' : '?'}view=${first}` : page
	const door = () => JSON.parse(readFileSync(`${env.DNA_STORE}.door`, 'utf8'))
	return {
		ask,
		inView,
		run,
		open: (...page) =>
			run('gui', '--no-browser', '--format', 'text', ...page)
				.trim()
				.replace(/^address: /, ''),
		refusal: (request) =>
			JSON.parse(
				spawnSync(program, ['request', JSON.stringify(request), '--format', 'json'], { env, encoding: 'utf8' }).stderr,
			),
		door,
		stop: () => process.kill(door().process),
		remove() {
			try {
				process.kill(door().process)
			} catch {}
			rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
		},
	}
}

export function story({ ask }) {
	const { by: ann, view } = ask({ do: 'new-view', name: 'chat', by: 'ann', include: ['ann'] })
	const [bot] = ask({ do: 'capture', by: ann, datums: [{ content: 'bot' }] }).ids
	ask({ do: 'change-view', view, by: ann, include: [bot] })
	const made = ask({
		do: 'capture',
		by: ann,
		datums: [
			{ key: 'thread' },
			{ content: 'Release plan', connects: { subject: '#thread', field: 'dna:name' } },
			{ key: 'age', content: 'age' },
			{ key: 'home', content: 'home' },
			{ key: 'eve' },
			{ content: 'Eve', connects: { subject: '#eve', field: 'dna:name' } },
			{ content: 30, connects: { subject: '#eve', field: '#age' } },
			{ key: 'moved', content: 'Oslo', connects: { subject: '#eve', field: '#home' } },
			{ key: 'alias', content: 'people/eve' },
			{ connects: { alias: '#alias', of: '#eve' } },
		],
	}).keys
	ask({ do: 'capture', by: bot, datums: [{ content: 31, connects: { subject: made.eve, field: made.age } }] })
	// The application says that an age is one value, so two that hold are a disagreement.
	ask({ do: 'capture', by: ann, datums: [{ connects: { view, reads: made.age, by_rule: 'dna:current' } }] })
	ask({ do: 'edit', fact: made.moved, content: 'Rome', meaning: 'recorded_wrongly', by: ann, view: 'chat' })
	const first = ask({ do: 'post', thread: made.thread, text: 'Shall we ship?', by: ann })
	const second = ask({
		do: 'post',
		thread: made.thread,
		text: 'Yes, <b>today</b><img src=x onerror="window.hurt=1">',
		by: bot,
		answers: first.message,
	})
	ask({ do: 'post', thread: made.thread, text: 'Then run the checks.', by: ann, direction: true })
	const tale = ask({
		do: 'capture',
		by: ann,
		datums: [
			{ key: 'tale' },
			{ content: 'The long night', connects: { subject: '#tale', field: 'dna:name' } },
			{ key: 'line' },
			{ connects: { subject: '#tale', timeline: '#line' } },
			...[1, 2, 3].flatMap((at) => [
				{ key: `c${at}`, content: `chapter ${at}` },
				{ content: at, connects: { member: `#c${at}`, set: '#line' } },
			]),
			{
				content: 'whole',
				connects: { subject: made.eve, field: made.home, claimed_in: '#tale', starts_at: '#c1', ends_at: '#c2' },
			},
			{ content: 'lost', connects: { subject: made.eve, field: made.home, claimed_in: '#tale', starts_at: '#c2' } },
			{ key: 'secret', content: 'a secret' },
			{ key: 'empty', content: '' },
		],
	}).keys
	ask({ do: 'erase', datums: [tale.secret], by: ann })
	return { ann, bot, ...made, ...tale, first: first.message, second: second.message }
}
