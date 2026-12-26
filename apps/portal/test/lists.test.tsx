import { screen, waitFor, within } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import { BULK, datumSearch, list, listShow, PAGE } from '../src/dna/index.ts'
import { heading, open, status, table } from './portal.ts'

const reading = { view: 'main' }

async function openList(name: string, bulk = 120) {
	const user = await open('#/lists', { bulk })
	await user.click(await screen.findByRole('link', { name }))
	await heading(name)
	await table(`Items of ${name}`)
	return user
}

const items = () =>
	within(screen.getByRole('table', { name: /^Items of/ }))
		.getAllByRole('row')
		.slice(1)
		.map((row) => within(row).getByRole('link').textContent)

describe('a list', () => {
	it('adds an item by name, new or known, and removes it', async () => {
		const user = await openList('Groceries')
		const add = screen.getByRole('combobox', { name: 'Add an item' })
		await user.type(add, 'Bread')
		await user.click(await screen.findByRole('option', { name: 'Add new “Bread”' }))
		await waitFor(() => expect(items()).toContain('Bread'))
		expect(status()).toHaveTextContent('Put Bread on Groceries, as a new item.')

		await user.type(add, 'Bread')
		await screen.findByRole('option', { name: /^Bread/ })
		await user.keyboard('{Enter}')
		await waitFor(() => expect(status()).toHaveTextContent('Bread is already on Groceries.'))

		await user.click(screen.getByRole('button', { name: 'Take Bread off' }))
		await waitFor(() => expect(items()).not.toContain('Bread'))
	})

	it('moves items', async () => {
		const user = await openList('Groceries')
		expect(items()).toEqual(['Milk', 'Eggs', 'Apples', 'Coffee', 'Rice'])
		await user.click(screen.getByRole('button', { name: 'Move Apples up' }))
		await waitFor(() => expect(items()).toEqual(['Milk', 'Apples', 'Eggs', 'Coffee', 'Rice']))
		await waitFor(() => expect(screen.getByRole('button', { name: 'Move Apples up' })).toHaveFocus())
		await user.keyboard('{Enter}')
		await waitFor(() => expect(items()[0]).toBe('Apples'))

		await user.click(screen.getByRole('button', { name: 'Move Apples…' }))
		await user.click(screen.getByRole('button', { name: 'To the end' }))
		await waitFor(() => expect(items().at(-1)).toBe('Apples'))
	})

	it('adds and removes a list', async () => {
		const user = await open('#/lists')
		await user.type(await screen.findByLabelText('New list'), 'Books{Enter}')
		await heading('Books')
		await user.click(screen.getByText('More', { selector: 'main summary' }))
		await user.click(screen.getByRole('button', { name: 'Remove the list' }))
		await user.click(screen.getByRole('button', { name: 'Yes, remove it' }))
		await heading('Lists')
		await waitFor(() => expect(screen.queryByRole('link', { name: 'Books' })).toBeNull())
	})
})

describe('a list of 100,000 items', () => {
	it('shows one page and the total, and goes on to the next', async () => {
		const user = await openList('Seed catalogue', BULK)
		expect(items()).toHaveLength(PAGE)
		expect(screen.getByRole('navigation', { name: 'Pages of items' })).toHaveTextContent('1 to 50 of 100,000 items')
		await user.click(screen.getByRole('button', { name: 'Next' }))
		await waitFor(() => expect(items()[0]).toBe('Seed 000051'))
	})

	it('answers each question quickly', async () => {
		await open('', { bulk: BULK })
		const catalog = (await list(reading)).find((l) => l.name === 'Seed catalogue')
		const within_ = async (ms: number, ask: () => Promise<unknown>) => {
			const start = performance.now()
			await ask()
			expect(performance.now() - start).toBeLessThan(ms)
		}
		// Generous, so a slow machine does not fail: the point is that no answer takes seconds.
		await within_(1500, () => listShow(catalog?.id as string, { cursor: '50000' }, reading))
		await within_(1500, () => datumSearch({ words: 'seed 0999' }, reading))
	})
})
