import { screen, waitFor, within } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import { goTo, heading, open, openDatumMore, search, status, table, terminalCode } from './portal.ts'

describe('views', () => {
	it('shows whom each includes, and changes it, also for what is read', async () => {
		const user = await open('#/views')
		const family = () => within(screen.getByRole('region', { name: 'View family' }))
		await screen.findByRole('region', { name: 'View family' })
		expect(family().queryByRole('link', { name: 'Scout' })).toBeNull()

		await user.selectOptions(screen.getByLabelText('View'), 'family')
		await user.click(screen.getByRole('button', { name: 'Exclude John from family' }))
		await waitFor(() => expect(family().queryByRole('link', { name: 'John' })).toBeNull())
		await user.click(screen.getByLabelText('Show who used to be included'))
		expect(family().getByText(/excluded by Ada/)).toBeVisible()

		await user.type(search(), 'plumber')
		expect(await screen.findByText('Nothing fits. Add it as a thing or a note.')).toBeVisible()
	})

	it('adds and removes a view', async () => {
		const user = await open('#/views')
		await user.type(await screen.findByLabelText(/^New view/), 'work{Enter}')
		await screen.findByRole('region', { name: 'View work' })
		const work = within(screen.getByRole('region', { name: 'View work' }))
		await user.click(work.getByText('More'))
		await user.click(work.getByRole('button', { name: 'Remove the view work' }))
		await waitFor(() => expect(screen.queryByRole('region', { name: 'View work' })).toBeNull())
	})

	it('records as the one who is chosen as acting', async () => {
		const user = await open('#/lists')
		await user.selectOptions(await screen.findByLabelText('Acting as'), 'John')
		await user.type(screen.getByLabelText('New list'), 'Books{Enter}')
		await heading('Books')
		await goTo(user, 'Log')
		const rows = within(await table('Steps, newest first')).getAllByRole('row')
		expect(rows[1]).toHaveTextContent('John')
		expect(rows[1]).toHaveTextContent('Books')
	})
})

describe('the store', () => {
	it('backs up, then restores after saying what will be lost and a confirmation', async () => {
		const user = await open('#/store')
		await user.click(await screen.findByRole('button', { name: 'Check the store' }))
		expect(await screen.findByText('The store is whole.')).toBeVisible()
		await user.click(screen.getByRole('button', { name: 'Back up now' }))
		const restore = await screen.findByRole('button', { name: /^Restore dna-(?!2026-12-01)/ })

		await goTo(user, 'Lists')
		await user.type(await screen.findByLabelText('New list'), 'Books{Enter}')
		await heading('Books')
		await goTo(user, 'Store')

		await user.click(await screen.findByRole('button', { name: restore.getAttribute('aria-label') as string }))
		const dialog = await screen.findByRole('dialog')
		expect(dialog).toHaveTextContent('1 step recorded since then would be lost')
		expect(dialog).toHaveTextContent('Ada added Books')
		expect(within(dialog).getByRole('button', { name: 'Restore' })).toBeDisabled()
		await user.type(within(dialog).getByLabelText('Code from your terminal'), await terminalCode())
		await user.click(within(dialog).getByRole('button', { name: 'Restore' }))
		await waitFor(() => expect(status()).toHaveTextContent('Restored'))
		expect(screen.getByText('replaced by a restore')).toBeVisible()

		await goTo(user, 'Lists')
		await heading('Lists')
		await screen.findByRole('link', { name: 'Groceries' })
		expect(screen.queryByRole('link', { name: 'Books' })).toBeNull()
	})

	it('warns that a restore brings back what was erased since', async () => {
		const user = await open()
		await user.click(await screen.findByRole('link', { name: 'Idea: a shelf for tools' }))
		await heading('Idea: a shelf for tools')
		await openDatumMore(user)
		await user.click(screen.getByRole('button', { name: 'Erase for good…' }))
		await user.type(await screen.findByLabelText('Code from your terminal'), await terminalCode())
		await user.click(screen.getByRole('button', { name: 'Erase for good' }))
		await goTo(user, 'Store')
		await user.click(await screen.findByRole('button', { name: 'Back up now' }))
		await user.click(screen.getByRole('button', { name: 'Restore dna-2026-12-01.dna' }))
		expect(await screen.findByRole('dialog')).toHaveTextContent('What was erased since then comes back')
	})
})

describe('a new store and the keyboard', () => {
	it('asks who you are first', async () => {
		const user = await open('', { empty: true })
		await user.type(await screen.findByLabelText('Your name'), 'Ada{Enter}')
		await heading('Newest')
		expect(screen.getByLabelText('Acting as')).toHaveDisplayValue('Ada')
	})

	it('reaches search with a slash, and picks in a list of suggestions with arrows', async () => {
		const user = await open('#/lists')
		await heading('Lists')
		await user.keyboard('/')
		expect(search()).toHaveFocus()
		await user.click(screen.getByRole('link', { name: 'Groceries' }))
		const add = await screen.findByRole('combobox', { name: 'Add an item' })
		await user.type(add, 'sail')
		await screen.findByRole('option', { name: /Learn to sail/ })
		await user.keyboard('{ArrowDown}{ArrowUp}{Enter}')
		expect(await screen.findByRole('link', { name: 'Learn to sail' })).toBeVisible()
	})
})
