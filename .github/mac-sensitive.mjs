// Reads the names of changed files, one a line, and prints the systems that a pull request is tested on (D135).
// A file that is missing here is still tested on macOS each night, and before a release.
import { text } from 'node:stream/consumers'
import { pathToFileURL } from 'node:url'

// What works in another way on macOS, or can break only there.
const sensitive = [
	/^\.github\//,
	/^apps\/web\/public\/install\.sh$/,
	/^packages\/dna\/(Cargo\.(toml|lock)|build\.rs|build\/.*)$/,
	/^packages\/dna\/client\/index\.js$/,
	/^packages\/dna\/release\//,
	/^packages\/dna\/src\/(copy|install|service|sqlite)\//,
	/^packages\/dna\/src\/cli\/browser\.rs$/,
	/^packages\/dna\/tests\/(copy|crash|install|service)\.rs$/,
	/^packages\/dna\/tests\/(run|browse\/browser)\.mjs$/,
]

export function needsMac(files) {
	return files.some((file) => sensitive.some((pattern) => pattern.test(file)))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
	const files = (await text(process.stdin)).split('\n').filter(Boolean)
	// Without a list nobody knows what changed, so do not guess that macOS can be left out.
	const mac = files.length === 0 || needsMac(files)
	process.stdout.write(`${JSON.stringify(mac ? ['ubuntu-latest', 'macos-15'] : ['ubuntu-latest'])}\n`)
}
