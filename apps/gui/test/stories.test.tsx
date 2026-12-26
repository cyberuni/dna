import { composeStories } from '@storybook/react-vite'
import { render, waitFor } from '@testing-library/react'
import type { ComponentType } from 'react'
import { describe, expect, it } from 'vitest'
import preview from '../.storybook/preview.tsx'
import { loadSample } from '../src/dna/index.ts'
import * as pages from '../src/stories/pages.stories.tsx'
import * as parts from '../src/stories/parts.stories.tsx'

// Every story of Storybook still draws something.
for (const [group, stories] of Object.entries({ pages, parts })) {
	describe(group, () => {
		const composed = composeStories(stories, preview) as unknown as Record<string, ComponentType>
		for (const [name, Story] of Object.entries(composed)) {
			it(name, async () => {
				loadSample({ bulk: 200 })
				const { container } = render(<Story />)
				await waitFor(() => expect(container.textContent).not.toBe(''))
			})
		}
	})
}
