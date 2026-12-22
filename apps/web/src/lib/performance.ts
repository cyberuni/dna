/**
 * What was measured, on a Ryzen 9 5900XT with 32 GB of memory under WSL2, on 2026-12-22, with `benches/scale.rs` of the
 * package. Times are in milliseconds. Copy numbers here only from a run, and say which one.
 */
import { type Bar, inMillions, onLog, type Range, type Series } from './chart'

/** The time that every common question should stay under. */
export const goal = 50

/** Through the TypeScript client and the service, on 10 million datums, 300 of each. */
export const requests: Range[] = [
	{ name: 'The state of a datum', typical: 0.6, slow: 1.0 },
	{ name: 'What connects a datum, the first 100', typical: 0.7, slow: 1.2 },
	{ name: 'The 20 newest changes', typical: 1.3, slow: 1.7 },
	{ name: 'The 100 newest messages of a thread, with their texts', typical: 2.0, slow: 8.5 },
]

/** Inside the store (`ask`), on 10 million datums, after the file was read into memory, 300 of each. */
export const questions: Range[] = [
	{ name: 'The state of a thing with 100 facts', typical: 1.0, slow: 1.3 },
	{ name: '100 members of a set of 1 million, from anywhere in it', typical: 1.8, slow: 2.4 },
	{ name: 'Three steps out, reaching 1,000 datums', typical: 11, slow: 15 },
	{ name: 'Two steps out from anything, very popular things included', typical: 0.05, slow: 126 },
]

/** Every datum of each store, recordings included. The largest file was 2.1 GB. */
export const sizes = [1_918_850, 3_366_326, 10_000_000, 29_999_050]
export const sizeNames = sizes.map(inMillions)
export const sizePlaces = sizes.map((size) => onLog(size, sizes[0], sizes[sizes.length - 1]))

/** The median inside the store (`ask`), after reading ahead: 300 questions each, but 81 to 286 at the largest size. */
export const speedBySize: Series[] = [
	{ name: 'Three steps, 1,000 datums', values: [9.47, 8.91, 10.54, 12.33] },
	{ name: 'A thread of 100 messages', values: [1.39, 1.38, 1.94, 1.92] },
	{ name: 'A thing with 100 facts', values: [0.73, 0.74, 1.12, 1.24] },
]

/** Captures confirmed in a second on 10 million datums (`capture`), the median of three runs of 10 seconds. */
export const flushes: Bar[] = [
	{ name: '1 at a time', value: 533 },
	{ name: '8 together', value: 3517 },
	{ name: '32 together', value: 9827 },
]
