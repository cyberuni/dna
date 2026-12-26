import { useState } from 'react'
import { count, useApp, useDna } from '../app.ts'
import { list, listAdd } from '../dna/index.ts'
import { Refusal } from '../parts.tsx'
import { go, listHref } from '../route.ts'

export function ListsPage() {
	const { reading, acting, run } = useApp()
	const { data, error } = useDna(() => list(reading), [reading])
	const [name, setName] = useState('')
	return (
		<>
			<h1>Lists</h1>
			<Refusal error={error} />
			{data && (
				<ul className="cards">
					{data.map((l) => (
						<li key={l.id}>
							<a href={listHref(l.id)}>{l.name}</a> <small>{count(l.count, 'item')}</small>
						</li>
					))}
				</ul>
			)}
			{data?.length === 0 && <p>No lists yet.</p>}
			<form
				className="row"
				onSubmit={async (e) => {
					e.preventDefault()
					let made = ''
					const ok = await run(async () => {
						made = (await listAdd(name, acting)).id
					}, `Added the list ${name}.`)
					if (ok) go(listHref(made))
				}}
			>
				<label>
					New list
					<input value={name} onChange={(e) => setName(e.target.value)} placeholder="Groceries" />
				</label>
				<button type="submit">Add list</button>
			</form>
		</>
	)
}
