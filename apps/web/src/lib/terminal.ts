/** Text of a terminal, with colour written as `[[dim:words]]`. */

export const TONES = ['dim', 'good', 'warn', 'bad', 'key', 'bold', 'pick'] as const
export type Tone = (typeof TONES)[number]

export interface Run {
	text: string
	tone?: Tone
}

export function runs(line: string): Run[] {
	return line
		.split(/(\[\[\w+:.*?\]\])/)
		.filter(Boolean)
		.map((part) => {
			const marked = /^\[\[(\w+):(.*)\]\]$/.exec(part)
			if (!marked) return { text: part }
			if (!TONES.includes(marked[1] as Tone)) throw new Error(`no tone is called ${marked[1]}`)
			return { text: marked[2], tone: marked[1] as Tone }
		})
}

export function plain(line: string): string {
	return runs(line)
		.map((run) => run.text)
		.join('')
}

/** Pads or refuses: a line that is too long would break the frame around it. */
export function pad(line: string, width: number): string {
	const long = [...plain(line)].length
	if (long > width) throw new Error(`"${plain(line)}" is ${long} wide, and has room for ${width}`)
	return line + ' '.repeat(width - long)
}

export interface Pane {
	title: string
	width: number
	lines: string[]
}

/** Panes side by side in one frame, all as tall as the tallest. */
export function frame(panes: Pane[], foot?: string): string[] {
	const tall = Math.max(...panes.map((pane) => pane.lines.length))
	const across = (left: string, between: string, right: string) =>
		left + panes.map((pane) => '─'.repeat(pane.width + 2)).join(between) + right
	const head =
		'┌' +
		panes.map((pane) => `─ [[bold:${pane.title}]] ${'─'.repeat(pane.width - pane.title.length - 1)}`).join('┬') +
		'┐'
	const rows = Array.from(
		{ length: tall },
		(_, at) => `│${panes.map((pane) => ` ${pad(pane.lines[at] ?? '', pane.width)} `).join('│')}│`,
	)
	if (!foot) return [head, ...rows, across('└', '┴', '┘')]
	const inner = panes.reduce((sum, pane) => sum + pane.width + 3, -1)
	return [head, ...rows, across('├', '┴', '┤'), `│ ${pad(foot, inner - 2)} │`, `└${'─'.repeat(inner)}┘`]
}
