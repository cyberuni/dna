// Asks DNA. The program itself starts the service and says how to reach it, so those rules live in one place.

import { execFile } from 'node:child_process'
import { request } from 'node:http'

/** How DNA is installed, on Linux and macOS. */
const INSTALL = 'curl -fsSL https://cyberuni.github.io/dna/install.sh | sh'
/** The longest a request waits to hear that it cannot be taken. */
const PATIENCE = 15_000

/** What this client and a service say to each other. It rises only when that changes, and not with the version. */
const SPEAKS = 14
/** The lowest number of a service that this client can work with. One that tells no number is too old. */
const OLDEST_SERVICE = 14

export class DnaError extends Error {
	constructor(cause, message, found, missing) {
		super(message)
		this.name = 'DnaError'
		this.cause = cause
		if (found) this.found = found
		if (missing) this.missing = missing
	}
}

export function dna({ store, program = process.env.DNA_PROGRAM ?? 'dna' } = {}) {
	let door

	/** Several requests that find the service gone look for the next one together. */
	const find = () =>
		(door ??= reach(program, store).catch((error) => {
			door = undefined
			throw error
		}))

	async function ask(asked, { wait = 0, signal } = {}) {
		const body = Buffer.from(JSON.stringify(asked))
		const until = Date.now() + PATIENCE
		while (Date.now() < until) {
			signal?.throwIfAborted()
			const now = find()
			const heard = await send(await now, `/do?wait=${Math.round(wait)}`, body, signal)
			if (heard?.status === 200) return heard.told
			// The service of this store is gone or going, or another store got its port. It did nothing.
			if (!heard || heard.status === 401 || heard.status === 503) {
				if (door === now) door = undefined
				continue
			}
			const { cause, message, found, missing } = heard.told
			throw new DnaError(
				cause,
				heard.status === 400 ? message + (await advice(program, store, message)) : message,
				found,
				missing,
			)
		}
		throw new DnaError('not-reached', 'the service does not take requests')
	}

	async function* follow({ after = 'now', signal, ...rest } = {}) {
		// "now" is settled first, so nothing recorded since is left out when DNA stops later.
		let point = after
		let wait = after === 'now' ? 0 : 30_000
		while (!signal?.aborted) {
			let told
			try {
				told = await ask({ do: 'changes', after: point, ...rest }, { wait, signal })
			} catch (error) {
				if (signal?.aborted) return
				// Asking for changes changes nothing, so it is safe to ask again.
				if (error.cause === 'result-not-known') continue
				throw error
			}
			wait = 30_000
			point = told.point
			yield* told.changes
		}
	}

	return { ask, follow }
}

/** The door of a service that this client can work with. The program replaces one that is too old, when it can. */
async function reach(program, store) {
	const door = await run(program, store, ['door'])
	// A program from before the numbers does not compare them.
	if (!(door.speaks >= OLDEST_SERVICE)) {
		throw new DnaError(
			'dna-too-old',
			`the program "${program}" is too old for this client. Update DNA: run \`${program} update\``,
		)
	}
	if (SPEAKS < door.oldest_program) {
		throw new DnaError('program-too-old', 'this client is too old for DNA. Start the application again, or update it')
	}
	return door
}

/** What may help when the service does not know a part of a request. Any other mistake gets no advice. */
async function advice(program, store, why) {
	// The words of the service for a part that it has no name for. A request that is wrong in another way has others.
	if (!/^unknown (variant|field) `/.test(why)) return ''
	const { newer_version } = await run(program, store, ['service', '--format', 'json']).catch(() => ({}))
	return newer_version
		? '. The DNA that is on the machine now is newer and may have it: after `dna service stop`, the next command starts it'
		: `. If that part is spelled right, a newer DNA may have it: run \`${program} update\``
}

function run(program, store, typed) {
	return new Promise((done, failed) => {
		const args = [...(store ? ['--store', store] : []), ...typed]
		const env = { ...process.env, DNA_CLIENT_SPEAKS: SPEAKS, DNA_CLIENT_OLDEST_SERVICE: OLDEST_SERVICE }
		execFile(program, args, { env, windowsHide: true }, (error, said, why) => {
			if (error?.code === 'ENOENT') {
				const message =
					`DNA was not found: no program "${program}" is on this machine, or on the PATH. ` +
					`Install DNA with \`${INSTALL}\`. When it is installed elsewhere, name its program in the ` +
					'environment variable DNA_PROGRAM, or as dna({ program })'
				return failed(new DnaError('no-dna', message))
			}
			try {
				if (!error) return done(JSON.parse(said))
				const { cause, message } = JSON.parse(why.trim().split('\n').at(-1))
				// DNA 0.1.0 says that it is too old, and not how to update it.
				const isUnsaid = cause === 'dna-too-old' && !message.includes(' update`')
				failed(new DnaError(cause, isUnsaid ? `${message}. Run \`${program} update\`` : message))
			} catch {
				failed(new DnaError('trouble', why.trim() || String(error)))
			}
		})
	})
}

/** Sends the body only once the service takes the request. `undefined` means that it did not, so nothing was done. */
function send({ port, key }, path, body, signal) {
	return new Promise((done, failed) => {
		let taken = false
		const lost = () => {
			if (signal?.aborted) return failed(signal.reason)
			if (taken) return failed(new DnaError('result-not-known', 'DNA stopped before it answered'))
			done(undefined)
		}
		const headers = {
			authorization: `Bearer ${key}`,
			'content-type': 'application/json',
			'content-length': body.length,
			expect: '100-continue',
		}
		const line = request({ host: '127.0.0.1', port, path, method: 'POST', headers, agent: false, signal })
		const late = setTimeout(
			() => failed(new DnaError('not-reached', 'the service does not take requests')) || line.destroy(),
			PATIENCE,
		)
		line.on('continue', () => {
			clearTimeout(late)
			taken = true
			line.end(body)
		})
		line.on('response', (answer) => {
			clearTimeout(late)
			const parts = []
			answer.on('data', (part) => parts.push(part))
			answer.on('error', lost)
			answer.on('end', () => {
				try {
					done({ status: answer.statusCode, told: JSON.parse(Buffer.concat(parts)) })
				} catch {
					lost()
				}
				line.destroy()
			})
		})
		line.on('error', () => {
			clearTimeout(late)
			lost()
		})
		line.flushHeaders()
	})
}
