import type { Meta, StoryObj } from '@storybook/react-vite'
import { Confirm, Pager, Picker } from '../parts.tsx'
import { Welcome } from '../Welcome.tsx'
import { Frame } from './frame.tsx'

const meta: Meta = { title: 'Parts' }
export default meta

const nothing = () => {}

export const PagerOfALongList: StoryObj = {
	render: () => <Pager what="items" page={{ rows: Array(50), total: 100_000, from: 0, next: '50' }} to={nothing} />,
}
export const Confirmation: StoryObj = {
	render: () => <Confirm word="restore" action="Restore" onConfirm={nothing} onCancel={nothing} />,
}
export const PickADatum: StoryObj = {
	render: () => (
		<Frame>
			<Picker label="Add an item" create="Add new" onChoose={nothing} />
		</Frame>
	),
}
export const FirstStart: StoryObj = { render: () => <Welcome /> }
