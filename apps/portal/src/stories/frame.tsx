// What a story needs around a page or a part: who is acting and how to read.
import type { ReactNode } from 'react'
import { AppContext, type AppState, useDna } from '../app.ts'
import { viewList } from '../dna/index.ts'

export function Frame({ children, buttons = 'always' }: { children: ReactNode; buttons?: AppState['buttons'] }) {
	const { data } = useDna(() => viewList(), [])
	const view = data?.[0]
	const by = view?.includes[0]
	if (!view || !by) return null
	return (
		<AppContext.Provider
			value={{
				acting: { by: by.id, view: view.name },
				reading: { view: view.name },
				buttons,
				run: async (change) => {
					await change()
					return true
				},
			}}
		>
			<main>{children}</main>
		</AppContext.Provider>
	)
}
