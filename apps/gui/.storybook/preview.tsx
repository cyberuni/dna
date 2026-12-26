import type { Preview } from '@storybook/react-vite'
import { useEffect } from 'react'
import { loadSample } from '../src/dna/index.ts'
import '../src/styles.css'

const preview: Preview = {
	globalTypes: {
		theme: {
			description: 'Colours',
			toolbar: { title: 'Colours', items: ['light', 'dark'], dynamicTitle: true },
		},
	},
	initialGlobals: { theme: 'light' },
	// Each story starts from the same small store.
	beforeEach: () => loadSample({ bulk: 200 }),
	decorators: [
		(Story, context) => {
			useEffect(() => {
				document.documentElement.dataset.theme = context.globals.theme
			}, [context.globals.theme])
			return <Story />
		},
	],
}

export default preview
