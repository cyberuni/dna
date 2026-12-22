// Drives a real browser over its own protocol, so the tests need no package.

import { spawn } from 'node:child_process'
import { existsSync, mkdtempSync, readdirSync, rmSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { join } from 'node:path'

function browser() {
  const kept = join(homedir(), '.cache/ms-playwright')
  const shells = existsSync(kept) ? readdirSync(kept).filter((one) => one.startsWith('chromium_headless_shell')).sort() : []
  const known = [
    process.env.CHROME,
    ...shells.reverse().map((one) => join(kept, one, 'chrome-headless-shell-linux64/chrome-headless-shell')),
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
  ]
  return known.find((one) => one && existsSync(one))
}

export async function launch() {
  const program = browser()
  if (!program) throw new Error('No browser is here. Say where one is with CHROME.')
  const folder = mkdtempSync(join(tmpdir(), 'dna-browser-'))
  const running = spawn(program, ['--headless', '--remote-debugging-port=0', `--user-data-dir=${folder}`, '--no-first-run', 'about:blank'])
  const address = await new Promise((found, failed) => {
    let said = ''
    running.stderr.on('data', (more) => {
      said += more
      const at = /ws:\/\/\S+/.exec(said)
      if (at) found(at[0])
    })
    running.on('exit', () => failed(new Error(`the browser ended: ${said}`)))
  })
  const line = new WebSocket(address)
  await new Promise((open) => line.addEventListener('open', open))
  const waiting = new Map()
  const heard = []
  let count = 0
  line.addEventListener('message', ({ data }) => {
    const told = JSON.parse(data)
    if (!told.id) return void heard.forEach((hear) => hear(told))
    const { done, failed } = waiting.get(told.id)
    waiting.delete(told.id)
    told.error ? failed(new Error(told.error.message)) : done(told.result)
  })
  const send = (method, params = {}, sessionId) =>
    new Promise((done, failed) => {
      waiting.set(++count, { done, failed })
      line.send(JSON.stringify({ id: count, method, params, sessionId }))
    })

  return {
    async page() {
      const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
      const tell = (method, params) => send(method, params, sessionId)
      const page = { requests: [], errors: [], tell }
      heard.push(({ method, params, sessionId: of }) => {
        if (of !== sessionId) return
        if (method === 'Network.requestWillBeSent') page.requests.push(params.request.url)
        if (method === 'Runtime.exceptionThrown') page.errors.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text)
        if (method === 'Runtime.consoleAPICalled' && params.type === 'error') page.errors.push(params.args.map((one) => one.description ?? one.value).join(' '))
        if (method === 'Log.entryAdded' && params.entry.level === 'error') page.errors.push(params.entry.text)
      })
      for (const part of ['Network', 'Runtime', 'Page', 'Log']) await tell(`${part}.enable`)
      page.run = async (code) => {
        const { result, exceptionDetails } = await tell('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true })
        if (exceptionDetails) throw new Error(`${code}: ${exceptionDetails.exception?.description ?? exceptionDetails.text}`)
        return result.value
      }
      page.go = async (to) => {
        await tell('Page.navigate', { url: to })
      }
      page.until = async (code, within = 5000) => {
        const end = Date.now() + within
        for (;;) {
          const found = await page.run(code).catch(() => undefined)
          if (found) return found
          if (Date.now() > end) throw new Error(`never came true: ${code}\n${await page.run('document.body.innerText')}`)
          await new Promise((soon) => setTimeout(soon, 30))
        }
      }
      page.sees = (words, within) => page.until(`document.body.innerText.includes(${JSON.stringify(words)})`, within)
      page.click = (words) =>
        page.run(`(() => {
          const one = [...document.querySelectorAll('a, button')].find((one) => one.checkVisibility() && one.textContent.trim() === ${JSON.stringify(words)})
          if (!one) throw new Error('nothing to click says ' + ${JSON.stringify(words)})
          one.click()
        })()`)
      page.type = async (where, words) => {
        await page.run(`document.querySelector(${JSON.stringify(where)}).focus()`)
        await tell('Input.insertText', { text: words })
      }
      page.press = async (key, code = key, windowsVirtualKeyCode = { Tab: 9, Enter: 13 }[key]) => {
        const about = { key, code, windowsVirtualKeyCode, text: key === 'Enter' ? '\r' : undefined }
        await tell('Input.dispatchKeyEvent', { type: 'keyDown', ...about })
        await tell('Input.dispatchKeyEvent', { type: 'keyUp', ...about })
      }
      page.size = (width, height) => tell('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
      page.picture = async () => Buffer.from((await tell('Page.captureScreenshot', { format: 'png' })).data, 'base64')
      return page
    },
    async close() {
      const ended = new Promise((end) => running.on('exit', end))
      running.kill()
      await ended
      rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
    },
  }
}
