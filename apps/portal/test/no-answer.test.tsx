import { screen } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'
import { heading, open, status } from './portal.ts'

vi.mock('../src/dna/index.ts', async (original) => ({
	...(await original<typeof import('../src/dna/index.ts')>()),
	listAdd: async () => {
		throw new TypeError('Failed to fetch')
	},
}))

describe('a change that gets no answer', () => {
	it('says that it does not know, keeps what was typed, and offers to look', async () => {
		const user = await open('#/lists')
		await heading('Lists')
		await user.type(screen.getByLabelText('New list'), 'Books{Enter}')
		expect(status()).toHaveTextContent('does not know whether this was recorded')
		expect(screen.getByLabelText('New list')).toHaveValue('Books')
		await user.click(screen.getByRole('button', { name: 'Look' }))
		expect(status()).toHaveTextContent('')
	})
})
