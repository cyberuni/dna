import { screen, waitFor, within } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import { goTo, heading, open, openDatumMore, search, table, terminalCode } from './portal.ts'

async function openAnn() {
	const user = await open()
	await user.type(search(), 'head nurse')
	await user.click(await screen.findByRole('link', { name: 'Ann' }))
	await heading('Ann')
	return user
}

const facts = () => table('Facts')
const fill = async (user: Awaited<ReturnType<typeof open>>, form: string, field: string, value: string) => {
	const within_ = within(await screen.findByRole('form', { name: form }))
	await user.type(within_.getByLabelText('Field'), field)
	await user.type(within_.getByLabelText('Value'), value)
	await user.click(within_.getByRole('button', { name: 'Add fact' }))
}

describe('search', () => {
	it('starts with the newest things, and finds from any page', async () => {
		const user = await open()
		await heading('Newest')
		expect(within(await table('Things and notes')).getByRole('link', { name: 'Idea: a shelf for tools' })).toBeVisible()

		await goTo(user, 'Views')
		await heading('Views')
		await user.type(search(), 'trip')
		await heading('Found')
		expect(await screen.findByRole('link', { name: 'Trip to the lake' })).toBeVisible()
	})
})

describe('one datum', () => {
	it('shows facts and what links to it', async () => {
		const user = await openAnn()
		expect(within(await facts()).getByText('head nurse')).toBeVisible()
		expect(screen.queryByText('Rome')).toBeNull()

		await user.click(screen.getByRole('link', { name: 'Bob' }))
		await heading('Bob')
		expect(
			within(screen.getByRole('region', { name: 'What links to it' })).getByRole('link', { name: 'Ann' }),
		).toBeVisible()
	})

	it('adds, changes, corrects and removes a fact, and each shows at once, also in search and the log', async () => {
		const user = await openAnn()
		await fill(user, 'Add a fact', 'pet', 'a parrot')
		expect(await within(await facts()).findByText('a parrot')).toBeVisible()

		await user.click(screen.getByRole('button', { name: 'Change pet a parrot' }))
		await user.clear(screen.getByLabelText('New value'))
		await user.type(screen.getByLabelText('New value'), 'a heron{Enter}')
		expect(await within(await facts()).findByText('a heron')).toBeVisible()

		await user.click(screen.getByRole('button', { name: 'Correct pet a heron' }))
		await user.clear(screen.getByLabelText('What is right'))
		await user.type(screen.getByLabelText('What is right'), 'a crane{Enter}')
		await user.click(await screen.findByRole('button', { name: 'Remove pet a crane' }))
		await waitFor(() => expect(within(screen.getByRole('table', { name: 'Facts' })).queryByText('a crane')).toBeNull())

		await goTo(user, 'Log')
		const steps = await table('Steps, newest first')
		const rows = within(steps).getAllByRole('row')
		expect(rows[1]).toHaveTextContent(/removed.*Ann.*pet.*a crane/)
		expect(rows[2]).toHaveTextContent(/corrected.*a crane.*a heron/)
		expect(rows[3]).toHaveTextContent(/changed.*a heron.*a parrot/)
	})

	it('renames a thing', async () => {
		const user = await openAnn()
		await user.click(screen.getByRole('button', { name: 'Rename' }))
		await user.clear(screen.getByLabelText('Name'))
		await user.type(screen.getByLabelText('Name'), 'Ann Lee{Enter}')
		await heading('Ann Lee')
	})

	it('adds a thing with facts, removes it and brings it back', async () => {
		const user = await open()
		await user.click(screen.getByRole('button', { name: 'Add a thing or a note' }))
		const form = within(screen.getByRole('form', { name: 'New thing or note' }))
		await user.type(form.getByLabelText('Name, or the note itself'), 'Fix the gate')
		await user.type(form.getByLabelText('Field'), 'assignee')
		await user.type(form.getByLabelText('Value'), '@Bob')
		await user.click(form.getByRole('button', { name: 'Add' }))
		await heading('Fix the gate')
		expect(within(await facts()).getByRole('link', { name: 'Bob' })).toBeVisible()

		await openDatumMore(user)
		await user.click(screen.getByRole('button', { name: 'Remove' }))
		await user.click(await screen.findByRole('button', { name: 'Bring back' }))
		await waitFor(() => expect(screen.queryByRole('button', { name: 'Bring back' })).toBeNull())
	})
})

describe('erasing', () => {
	it('says what will be lost, and does nothing without the typed confirmation', async () => {
		const user = await openAnn()
		await openDatumMore(user)
		await user.click(screen.getByRole('button', { name: 'Erase for good…' }))
		const dialog = await screen.findByRole('dialog', { name: 'Erase Ann for good' })
		expect(dialog).toHaveTextContent('This cannot be undone')
		expect(dialog).toHaveTextContent('job: head nurse')
		expect(dialog).toHaveTextContent('Copies keep it: dna-2026-12-01.dna')
		const erase = within(dialog).getByRole('button', { name: 'Erase for good' })
		expect(erase).toBeDisabled()
		await user.click(within(dialog).getByRole('button', { name: 'Cancel' }))
		await heading('Ann')

		await user.click(screen.getByRole('button', { name: 'Erase for good…' }))
		const code = await screen.findByLabelText('Code from your terminal')
		await user.type(code, 'aaaaaa')
		await user.click(screen.getByRole('button', { name: 'Erase for good' }))
		expect(await screen.findByRole('alert')).toHaveTextContent('That is not the code. Nothing was changed.')
		await user.type(code, (await terminalCode()).toLowerCase())
		await user.click(screen.getByRole('button', { name: 'Erase for good' }))
		await heading(/^erased/)
		await goTo(user, 'Log')
		expect(await table('Steps, newest first')).not.toHaveTextContent('head nurse')
	})

	it('ends the code after three wrong tries, so nothing is erased', async () => {
		const user = await openAnn()
		await openDatumMore(user)
		await user.click(screen.getByRole('button', { name: 'Erase for good…' }))
		const right = await terminalCode()
		for (const wrong of ['AAAAAA', 'BBBBBB', 'CCCCCC', right]) {
			await user.type(screen.getByLabelText('Code from your terminal'), wrong)
			await user.click(screen.getByRole('button', { name: 'Erase for good' }))
		}
		expect(await screen.findByRole('alert')).toHaveTextContent('That code no longer holds.')
		await user.click(screen.getByRole('button', { name: 'Cancel' }))
		expect(screen.getByText('head nurse')).toBeVisible()
	})
})
