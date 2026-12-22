// Asks DNA. The program itself starts the service and says how to reach it, so those rules live in one place.

import { execFile } from 'node:child_process'
import { request } from 'node:http'

/** The longest a request waits to hear that it cannot be taken. */
const PATIENCE = 18_000

export class DnaError extends Error {
  constructor(cause, message) {
    super(message)
    this.name = 'DnaError'
    this.cause = cause
  }
}

export function dna({ store, program = process.env.DNA_PROGRAM ?? 'dna' } = {}) {
  let door

  /** Several requests that find the service gone look for the next one together. */
  const find = () => (door ??= reach(program, store).catch((error) => {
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
      throw new DnaError(heard.told.cause, heard.told.message)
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

function reach(program, store) {
  return new Promise((done, failed) => {
    const args = [...(store ? ['--store', store] : []), 'door']
    execFile(program, args, { windowsHide: true }, (error, said, why) => {
      if (error?.code === 'ENOENT') {
        return failed(new DnaError('no-dna', `the program "${program}" is not on this machine, or not on the PATH`))
      }
      try {
        if (!error) return done(JSON.parse(said))
        const { cause, message } = JSON.parse(why.trim().split('\n').at(-1))
        failed(new DnaError(cause, message))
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
    const late = setTimeout(() => failed(new DnaError('not-reached', 'the service does not take requests')) || line.destroy(), PATIENCE)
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
