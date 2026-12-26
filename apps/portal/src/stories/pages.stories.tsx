import type { Meta, StoryObj } from '@storybook/react-vite'
import { useDna } from '../app.ts'
import { DatumPage } from '../datum/DatumPage.tsx'
import { datumSearch, list } from '../dna/index.ts'
import { ListPage } from '../lists/ListPage.tsx'
import { ListsPage } from '../lists/ListsPage.tsx'
import { LogPage } from '../log/LogPage.tsx'
import { SearchPage } from '../search/SearchPage.tsx'
import { StorePage } from '../store/StorePage.tsx'
import { ViewsPage } from '../views/ViewsPage.tsx'
import { Frame } from './frame.tsx'

const meta: Meta = {
	title: 'Pages',
	decorators: [
		(Story) => (
			<Frame>
				<Story />
			</Frame>
		),
	],
}
export default meta

/** Finds the id of a sample datum, which a story cannot know ahead. */
function Ann() {
	const { data } = useDna(() => datumSearch({ words: 'ann job=nurse' }, { view: 'main', history: true }), [])
	const id = data?.rows[0]?.id
	return id ? <DatumPage id={id} /> : null
}

function Groceries() {
	const { data } = useDna(() => list({ view: 'main' }), [])
	const id = data?.find((l) => l.name === 'Groceries')?.id
	return id ? <ListPage id={id} /> : null
}

export const Search: StoryObj = { render: () => <SearchPage words="" /> }
export const NothingFound: StoryObj = { render: () => <SearchPage words="zzzz" /> }
export const Datum: StoryObj = { render: () => <Ann /> }
export const DatumQuiet: StoryObj = {
	render: () => (
		<Frame buttons="quiet">
			<Ann />
		</Frame>
	),
}
export const Lists: StoryObj = { render: () => <ListsPage /> }
export const List: StoryObj = { render: () => <Groceries /> }
export const Views: StoryObj = { render: () => <ViewsPage /> }
export const Log: StoryObj = { render: () => <LogPage /> }
export const Store: StoryObj = { render: () => <StorePage /> }
