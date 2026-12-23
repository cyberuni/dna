/** Scales and texts for the charts. Positions are fractions from 0 to 1, so a component can draw at any size. */

export interface Series {
	name: string
	/** One value for each position on the horizontal axis. */
	values: number[]
}

export interface Range {
	name: string
	/** Half of the requests were at least this fast. */
	typical: number
	/** 99 of 100 were at least this fast. */
	slow: number
}

export interface Bar {
	name: string
	value: number
}

/** Rounds up to 1, 2 or 5 times a power of ten, so that the axis ends on a clean number. */
export function cleanTop(value: number): number {
	if (!(value > 0)) throw new Error('an axis needs a value above zero')
	const power = 10 ** Math.floor(Math.log10(value))
	const step = [1, 2, 5, 10].find((one) => one * power >= value * (1 - 1e-9)) ?? 10
	return step * power
}

/** Evenly spread marks from zero to `top`. */
export function ticks(top: number, count = 4): number[] {
	return Array.from({ length: count + 1 }, (_, at) => (top * at) / count)
}

/** Every power of ten from the one at or below `low` to the one at or above `high`. */
export function decades(low: number, high: number): number[] {
	if (!(low > 0 && high >= low)) throw new Error('a logarithmic axis needs values above zero')
	const from = Math.floor(Math.log10(low) + 1e-9)
	const to = Math.max(from + 1, Math.ceil(Math.log10(high) - 1e-9))
	return Array.from({ length: to - from + 1 }, (_, at) => Number(`1e${from + at}`))
}

/** Where a value lies between two others, when each step multiplies. */
export function onLog(value: number, low: number, high: number): number {
	return Math.log(value / low) / Math.log(high / low)
}

/** Two digits that count, or all of a larger number: 0.05, 1.2, 126, 9,664. */
export function figure(value: number): string {
	const digits = value >= 10 ? 0 : value >= 1 ? 1 : 2
	return value.toLocaleString('en-US', { maximumFractionDigits: digits })
}

/** A count in words: 1.3 million. */
export function inMillions(count: number): string {
	return `${(count / 1e6).toLocaleString('en-US', { maximumFractionDigits: count < 1e7 ? 1 : 0 })} million`
}
