import { useEffect, useRef, useState } from 'react'
import { useApp, useDna } from '../app.ts'
import { type ListItem, listChange, listMove, listRemove, listShow, type Place } from '../dna/index.ts'
import { Cell, ConfirmRemove, Name, Pager, Picker, Refusal } from '../parts.tsx'
import { go } from '../route.ts'

export function ListPage({ id }: { id: string }) {
	const { reading, acting, run } = useApp()
	const [removing, setRemoving] = useState(false)
	const [cursor, setCursor] = useState<string>()
	const [atEnd, setAtEnd] = useState<'first' | 'last'>('last')
	const { data, error } = useDna(() => listShow(id, { cursor }, reading), [id, cursor, reading])
	if (error) return <Refusal error={error} />
	if (!data) return null

	return (
		<>
			<div className="title">
				<h1>{data.name}</h1>
				<a href={`#/log?datum=${encodeURIComponent(id)}`}>Its steps in the log</a>
			</div>
			<form className="panel" aria-label="Add to the list" onSubmit={(e) => e.preventDefault()}>
				<div className="row">
					<Picker
						label="Add an item"
						create="Add new"
						skip={id}
						onChoose={async (chosen) => {
							const place = { [atEnd]: true } as Place
							let made = false
							await run(
								async () => {
									const add = ['id' in chosen ? chosen.id : chosen.name]
									made = (await listChange(id, { add, place }, acting)).made.length > 0
								},
								() => `Put ${chosen.name} on ${data.name}${made ? ', as a new item' : ''}.`,
							)
						}}
					/>
					<label>
						Where
						<select value={atEnd} onChange={(e) => setAtEnd(e.target.value as 'first' | 'last')}>
							<option value="last">At the end</option>
							<option value="first">At the start</option>
						</select>
					</label>
				</div>
			</form>
			{data.items.total === 0 && <p>Nothing is on this list.</p>}
			<table aria-label={`Items of ${data.name}`}>
				<thead>
					<tr>
						<th>Place</th>
						<th>Item</th>
						<th>About</th>
						<th>
							<span className="unseen">Actions</span>
						</th>
					</tr>
				</thead>
				<tbody>
					{data.items.rows.map((item, i) => (
						<Row key={item.id} listId={id} item={item} before={data.items.rows[i - 1]} after={data.items.rows[i + 1]} />
					))}
				</tbody>
			</table>
			<Pager page={data.items} to={setCursor} what="items" />
			<details className="more">
				<summary>More</summary>
				<div>
					<button type="button" onClick={() => setRemoving(true)}>
						Remove the list
					</button>
					<p className="hint">Its items stay.</p>
				</div>
			</details>
			{removing && (
				<ConfirmRemove
					name={data.name}
					command="dna list remove"
					onCancel={() => setRemoving(false)}
					onConfirm={async () => {
						if (await run(() => listRemove(id, acting), `Removed the list ${data.name}.`)) go('#/lists')
					}}
				/>
			)}
		</>
	)
}

function Row({ listId, item, before, after }: { listId: string; item: ListItem; before?: ListItem; after?: ListItem }) {
	const { acting, run } = useApp()
	const [moving, setMoving] = useState(false)
	const row = useRef<HTMLTableRowElement>(null)
	const wasAt = useRef(item.place)
	const moved = useRef<string>(undefined)

	// A row that moved keeps the focus, so a person can press again.
	useEffect(() => {
		if (wasAt.current === item.place || !moved.current) return
		wasAt.current = item.place
		const again = row.current?.querySelector<HTMLButtonElement>(`button[data-move="${moved.current}"]:not(:disabled)`)
		;(again ?? row.current?.querySelector<HTMLButtonElement>('button[data-move]:not(:disabled)'))?.focus()
		moved.current = undefined
	}, [item.place])

	const move = (which: string, place: Place) => {
		moved.current = which
		run(() => listMove(item.id, { in: listId, place }, acting), `Moved ${item.name}.`)
	}

	return (
		<tr ref={row}>
			<Cell label="Place">{item.place?.toLocaleString('en-US')}</Cell>
			<Cell label="Item">
				<Name of={item} />
			</Cell>
			<Cell label="About">{item.about}</Cell>
			<Cell label="Actions">
				<span className="buttons">
					<button
						type="button"
						data-move="up"
						aria-label={`Move ${item.name} up`}
						disabled={!before}
						onClick={() => before && move('up', { before: before.id })}
					>
						Up
					</button>
					<button
						type="button"
						data-move="down"
						aria-label={`Move ${item.name} down`}
						disabled={!after}
						onClick={() => after && move('down', { after: after.id })}
					>
						Down
					</button>
					<button
						type="button"
						aria-label={`Move ${item.name}…`}
						aria-expanded={moving}
						onClick={() => setMoving(!moving)}
					>
						Move…
					</button>
					<button
						type="button"
						aria-label={`Take ${item.name} off`}
						onClick={() => run(() => listChange(listId, { remove: [item.id] }, acting), `Took ${item.name} off.`)}
					>
						Take off
					</button>
				</span>
				{moving && (
					<div className="panel">
						<span className="buttons">
							<button type="button" data-move="first" onClick={() => move('first', { first: true })}>
								To the start
							</button>
							<button type="button" data-move="last" onClick={() => move('last', { last: true })}>
								To the end
							</button>
						</span>
					</div>
				)}
			</Cell>
		</tr>
	)
}
