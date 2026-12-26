// What every page knows: who is acting, how to read, and how to tell the person what happened.
import { createContext, useContext, useEffect, useState, useSyncExternalStore } from 'react'
import { type Acting, follow, followed, type Reading } from './dna/index.ts'

export interface AppState {
	acting: Acting
	reading: Reading
	/** How the buttons of a row are shown. The Council chooses one. */
	buttons: 'always' | 'quiet'
	/** Runs a change. Says what happened, or why DNA refused. Tells whether it worked. */
	run: (change: () => Promise<unknown>, done: string | (() => string)) => Promise<boolean>
}

export const AppContext = createContext<AppState | undefined>(undefined)

export function useApp(): AppState {
	const app = useContext(AppContext)
	if (!app) throw new Error('No app around this part.')
	return app
}

/** Asks DNA, and asks again after anything was recorded. */
export function useDna<T>(ask: () => Promise<T>, deps: unknown[]): { data?: T; error?: string } {
	const version = useSyncExternalStore(follow, followed)
	const [answer, setAnswer] = useState<{ data?: T; error?: string }>({})
	useEffect(() => {
		let wanted = true
		ask().then(
			(data) => wanted && setAnswer({ data }),
			(error: Error) => wanted && setAnswer({ error: error.message }),
		)
		return () => {
			wanted = false
		}
	}, [version, ...deps])
	return answer
}

export const day = (at: string) => new Date(at).toLocaleDateString('en-CA')
export const time = (at: string) => `${day(at)} ${new Date(at).toLocaleTimeString('en-GB').slice(0, 5)}`
export const count = (n: number, one: string, many = `${one}s`) =>
	`${n.toLocaleString('en-US')} ${n === 1 ? one : many}`

/** Kept in cookies, which all ports of this machine share (D64). Nothing secret. */
export function remembered(key: string): string | undefined {
	const found = document.cookie.split('; ').find((c) => c.startsWith(`dna-${key}=`))
	return found ? decodeURIComponent(found.slice(key.length + 5)) : undefined
}

export function remember(key: string, value: string) {
	// biome-ignore lint/suspicious/noDocumentCookie: the store of cookies has no other way in every browser
	document.cookie = `dna-${key}=${encodeURIComponent(value)}; path=/; max-age=31536000; samesite=strict`
}
