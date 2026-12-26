// What the flows share: the portal with a small sample store, used as a person uses it.
import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { createElement } from 'react'
import { App } from '../src/App.tsx'
import { loadSample } from '../src/dna/index.ts'

export async function open(path = '', options: { bulk?: number; empty?: boolean } = { bulk: 120 }) {
	loadSample(options)
	// The view that a test starts in, as if it was used last.
	// biome-ignore lint/suspicious/noDocumentCookie: the store of cookies has no other way in every browser
	document.cookie = 'dna-views=main; path=/'
	location.hash = path
	const user = userEvent.setup()
	render(createElement(App))
	// The first page shows when DNA has answered.
	await screen.findByRole('main')
	return user
}

export const search = () => screen.getByRole('searchbox', { name: 'Search everything' })
export const goTo = async (user: ReturnType<typeof userEvent.setup>, page: string) =>
	user.click(within(screen.getByRole('navigation', { name: 'Pages' })).getByRole('link', { name: page }))
export const heading = (name: string | RegExp) => screen.findByRole('heading', { level: 1, name })
export const status = () => screen.getByRole('status')
export const openDatumMore = (user: ReturnType<typeof userEvent.setup>) =>
	user.click(within(screen.getByRole('region', { name: 'The datum itself' })).getByText('More'))
/** The code, as a person reads it in the terminal. */
export const terminalCode = async () =>
	/type this in the portal: (\w{6})/.exec((await screen.findByTestId('terminal')).textContent ?? '')?.[1] as string
export const table = (name: string | RegExp) => screen.findByRole('table', { name })
