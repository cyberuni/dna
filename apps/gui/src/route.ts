// The address after `#` says which page is shown, so DNA's service needs no rule for it.
import { useMemo, useSyncExternalStore } from 'react'

export interface Route {
	page: '' | 'd' | 'lists' | 'views' | 'log' | 'store'
	id?: string
	query: URLSearchParams
}

const listen = (on: () => void) => {
	addEventListener('hashchange', on)
	return () => removeEventListener('hashchange', on)
}

export function useRoute(): Route {
	const hash = useSyncExternalStore(listen, () => location.hash)
	return useMemo(() => {
		const [path = '', query = ''] = hash.replace(/^#\/?/, '').split('?')
		const [page = '', ...rest] = path.split('/')
		return {
			page: page as Route['page'],
			id: rest.length ? decodeURIComponent(rest.join('/')) : undefined,
			query: new URLSearchParams(query),
		}
	}, [hash])
}

export const datumHref = (id: string) => `#/d/${encodeURIComponent(id)}`
export const listHref = (id: string) => `#/lists/${encodeURIComponent(id)}`

export function go(href: string, replace = false) {
	if (replace) location.replace(href)
	else location.hash = href
}
