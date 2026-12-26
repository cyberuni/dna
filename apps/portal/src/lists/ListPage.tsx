import { useEffect, useRef, useState } from 'react'
import { day, useApp, useDna } from '../app.ts'
import { type ListItem, list, listChange, listMove, listRemove, listShow, type Place } from '../dna/index.ts'
import { Cell, Name, Pager, Picker, Refusal, RowActions } from '../parts.tsx'
import { go } from '../route.ts'

export function ListPage({ id }: { id: string }) {
	const { reading, acting, run } = useApp()
	const [sort, setSort] = useState('')
	const [reverse, setReverse] = useState(false)
	const [history, setHistory] = useState(false)
	const [cursor, setCursor] = useState<string>()
	const [atEnd, setAtEnd] = useState<'first' | 'last'>('last')
	const { data, error } = useDna(
		() => listShow(id, { cursor, reverse, sort: sort || undefined }, { ...reading, history }),
		[id, cursor, reverse, sort, history, reading],
	)
	const { data: lists } = useDna(() => list(reading), [reading])
	if (error) return <Refusal error={error} />
	if (!data) return null
	const others = lists?.filter((l) => l.id !== id) ?? []
	const ordered = !sort && !reverse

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
			<div className="row">
				<label>
					Order by
					<select
						value={sort}
						onChange={(e) => {
							setSort(e.target.value)
							setCursor(undefined)
						}}
					>
						<option value="">Place in the list</option>
						{data.fields.map((f) => (
							<option key={f} value={f}>
								{f}
							</option>
						))}
					</select>
				</label>
				<label className="check">
					<input
						type="checkbox"
						checked={reverse}
						onChange={(e) => {
							setReverse(e.target.checked)
							setCursor(undefined)
						}}
					/>
					Reverse
				</label>
				<label className="check">
					<input type="checkbox" checked={history} onChange={(e) => setHistory(e.target.checked)} />
					Show what was taken off
				</label>
			</div>
			{data.items.total === 0 && <p>Nothing is on this list.</p>}
			<table aria-label={`Items of ${data.name}`}>
				<thead>
					<tr>
						<th>Place</th>
						<th>Item</th>
						<th>{sort && sort !== 'name' ? sort : 'About'}</th>
						<th>
							<span className="unseen">Actions</span>
						</th>
					</tr>
				</thead>
				<tbody>
					{data.items.rows.map((item, i) => (
						<Row
							key={item.id}
							listId={id}
							item={item}
							before={ordered ? data.items.rows[i - 1] : undefined}
							after={ordered ? data.items.rows[i + 1] : undefined}
							ordered={ordered}
							others={others}
							sorted={!!sort && sort !== 'name'}
						/>
					))}
				</tbody>
			</table>
			<Pager page={data.items} to={setCursor} what="items" />
			<details className="more">
				<summary>More</summary>
				<div>
					<button
						type="button"
						onClick={async () => {
							if (await run(() => listRemove(id, acting), `Removed the list ${data.name}.`)) go('#/lists')
						}}
					>
						Remove the list
					</button>
					<p className="hint">Its items stay.</p>
				</div>
			</details>
		</>
	)
}

function Row({
	listId,
	item,
	before,
	after,
	ordered,
	others,
	sorted,
}: {
	listId: string
	item: ListItem
	before?: ListItem
	after?: ListItem
	ordered: boolean
	others: { id: string; name: string }[]
	sorted: boolean
}) {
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

	if (item.left) {
		return (
			<tr className="ended">
				<Cell label="Place">off</Cell>
				<Cell label="Item">
					<Name of={item} />
				</Cell>
				<Cell label="About">
					Taken off by {item.left.by.name} on {day(item.left.at)}
				</Cell>
				<Cell label="">
					<RowActions what={item.name}>
						<button
							type="button"
							aria-label={`Put ${item.name} back`}
							onClick={() => run(() => listChange(listId, { add: [item.id] }, acting), `Put ${item.name} back.`)}
						>
							Put back
						</button>
					</RowActions>
				</Cell>
			</tr>
		)
	}

	return (
		<tr ref={row}>
			<Cell label="Place">{item.place?.toLocaleString('en-US')}</Cell>
			<Cell label="Item">
				<Name of={item} />
			</Cell>
			<Cell label="About">{sorted ? item.sortValue : item.about}</Cell>
			<Cell label="">
				<RowActions what={item.name}>
					{ordered && (
						<>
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
						</>
					)}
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
				</RowActions>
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
						<Picker label="Before the item" onChoose={(c) => 'id' in c && move('first', { before: c.id })} />
						{others.length > 0 && (
							<label>
								To another list
								<select
									value=""
									onChange={(e) => {
										const to = others.find((l) => l.id === e.target.value)
										if (to)
											run(
												() => listMove(item.id, { from: listId, to: to.id }, acting),
												`Moved ${item.name} to ${to.name}.`,
											)
									}}
								>
									<option value="">Choose a list</option>
									{others.map((l) => (
										<option key={l.id} value={l.id}>
											{l.name}
										</option>
									))}
								</select>
							</label>
						)}
					</div>
				)}
			</Cell>
		</tr>
	)
}
