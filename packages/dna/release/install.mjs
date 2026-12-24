// Installs the program in `target/offer` with the install command, as a person would, and uses it. The releases are
// served from here, and the home is a new one. So it is seen that the system starts what curl brought (install#R874).

import { execFileSync, spawn } from 'node:child_process'
import { createReadStream, mkdtempSync, openSync, readdirSync, readFileSync, realpathSync, rmSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const offer = fileURLToPath(new URL('../target/offer/', import.meta.url))
const script = fileURLToPath(new URL('../../../apps/web/public/install.sh', import.meta.url))
const name = readdirSync(offer).find((file) => !file.endsWith('.sha256'))
const version = execFileSync(join(offer, name), ['--version'], { encoding: 'utf8' }).trim().replace('dna ', '')

const site = createServer((request, answer) => {
	const file = {
		[`/download/v${version}/${name}`]: name,
		[`/download/v${version}/SHA256SUMS`]: `${name}.sha256`,
	}[request.url]
	if (file) createReadStream(join(offer, file)).pipe(answer)
	else if (request.url === '/latest') answer.writeHead(302, { location: `/tag/v${version}` }).end()
	else answer.writeHead(request.url === `/tag/v${version}` ? 200 : 404).end()
})
await new Promise((listening) => site.listen(0, '127.0.0.1', listening))

const home = realpathSync(mkdtempSync(join(tmpdir(), 'dna-install-')))
// Only what the system itself brings, and not what else this machine has.
const env = {
	HOME: home,
	PATH: '/usr/bin:/bin:/usr/sbin:/sbin',
	DNA_RELEASES: `http://127.0.0.1:${site.address().port}`,
}
const place = join(home, '.local/bin/dna')
const dna = (...typed) => execFileSync(place, typed, { env, encoding: 'utf8' })
let isUsed = false
try {
	// The script comes on standard input, as it does from curl.
	const install = spawn('sh', [], { env, stdio: [openSync(script), 'inherit', 'inherit'] })
	const code = await new Promise((ended) => install.on('close', ended))
	if (code !== 0) throw new Error(`the install command ended with ${code}`)
	if (!readFileSync(place).equals(readFileSync(join(offer, name)))) throw new Error('another program was installed')
	isUsed = true
	dna('instance', 'set-up', 'chat', '--by', 'me')
	const { names } = JSON.parse(dna('store', 'show', '--format', 'json'))
	if (!Object.values(names).includes('me')) throw new Error('the installed program does not answer')
	// macOS asks about a file only when the program that brought it marked it so.
	if (
		process.platform === 'darwin' &&
		execFileSync('xattr', [realpathSync(place)], { encoding: 'utf8' }).includes('quarantine')
	)
		throw new Error('macOS would ask before it starts the installed program')
	process.stdout.write(`The install command installed ${name} ${version}, and it answers.\n`)
} finally {
	if (isUsed) dna('service', 'stop')
	site.close()
	rmSync(home, { recursive: true, force: true, maxRetries: 5 })
}
