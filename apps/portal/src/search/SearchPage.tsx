import { useEffect, useState } from 'react'
import { day, useApp, useDna } from '../app.ts'
import { datum, datumAdd, datumSearch, type Page, type Summary } from '../dna/index.ts'
import { Cell, Name, Pager, Picker, Refusal } from '../parts.tsx'
import { datumHref, go, listHref } from '../route.ts'

export function SearchPage({ words }: { words: string }) {
	const { reading } = useApp()
	const [history, setHistory] = useState(false)
	const [stale, setStale] = useState(false)
	const [from, setFrom] = useState<{ id: string; name: string }>()
	const [cursor, setCursor] = useState<string>()
	const [adding, setAdding] = useState(false)
	const searching = !!(words.trim() || stale || from)

	useEffect(() => setCursor(undefined), [words, stale, from, history, reading])

	const { data, error } = useDna(
		() =>
			searching
				? datumSearch({ words, stale, derivedFrom: from?.id, cursor }, { ...reading, history })
				: datum({ ...reading, history }, { cursor }),
		[words, stale, from, history, cursor, reading],
	)

	return (
		<>
			<div className="title">
				<h1>{searching ? 'Found' : 'Newest'}</h1>
				<button type="button" aria-expanded={adding} onClick={() => setAdding(!adding)}>
					Add a thing or a note
				</button>
			</div>
			{adding && <AddDatum name={words} />}
			<details className="more">
				<summary>More ways to search</summary>
				<div>
					<label className="check">
						<input type="checkbox" checked={history} onChange={(e) => setHistory(e.target.checked)} />
						Also what no longer holds, and what was removed
					</label>
					<label className="check">
						<input type="checkbox" checked={stale} onChange={(e) => setStale(e.target.checked)} />
						Only what needs another look
					</label>
					<Picker label="Only what was worked out from" onChoose={(c) => 'id' in c && setFrom(c)} />
					{from && (
						<button type="button" onClick={() => setFrom(undefined)}>
							Stop filtering by {from.name}
						</button>
					)}
				</div>
			</details>
			<Refusal error={error} />
			{data && <Results page={data} to={setCursor} />}
		</>
	)
}

function Results({ page, to }: { page: Page<Summary>; to: (cursor?: string) => void }) {
	if (!page.total) return <p>Nothing fits. Add it as a thing or a note.</p>
	return (
		<>
			<table aria-label="Things and notes">
				<thead>
					<tr>
						<th>Name</th>
						<th>About</th>
						<th>Added</th>
					</tr>
				</thead>
				<tbody>
					{page.rows.map((row) => (
						<tr key={row.id}>
							<Cell label="Name">
								{row.isList ? <a href={listHref(row.id)}>{row.name}</a> : <Name of={row} />}
								{row.isList && <span className="tag">list</span>}
								{row.removed && <span className="tag">removed</span>}
							</Cell>
							<Cell label="About">{row.about}</Cell>
							<Cell label="Added">{day(row.addedAt)}</Cell>
						</tr>
					))}
				</tbody>
			</table>
			<Pager page={page} to={to} what="things" />
		</>
	)
}

/** `datum add`: a name, then facts, all or none. */
function AddDatum({ name: start }: { name: string }) {
	const { acting, run } = useApp()
	const [name, setName] = useState(start.includes('=') ? '' : start)
	const [facts, setFacts] = useState([{ field: '', value: '' }])
	const [alias, setAlias] = useState('')
	const [source, setSource] = useState<{ id: string; name: string }>()

	const submit = async () => {
		let made = ''
		const ok = await run(async () => {
			const added = await datumAdd(
				{ name, alias, derivedFrom: source?.id, facts: facts.filter((f) => f.field || f.value) },
				acting,
			)
			made = added.id
		}, `Added ${name}.`)
		if (ok) go(datumHref(made))
	}
	const set = (i: number, part: Partial<{ field: string; value: string }>) =>
		setFacts(facts.map((f, j) => (i === j ? { ...f, ...part } : f)))

	return (
		<form
			className="panel"
			aria-label="New thing or note"
			onSubmit={(e) => {
				e.preventDefault()
				submit()
			}}
		>
			<label>
				Name, or the note itself
				{/* biome-ignore lint/a11y/noAutofocus: the person just asked for this form */}
				<input value={name} onChange={(e) => setName(e.target.value)} autoFocus />
			</label>
			{facts.map((fact, i) => (
				// biome-ignore lint/suspicious/noArrayIndexKey: rows are only added at the end
				<div className="row" key={i}>
					<label>
						Field
						<input value={fact.field} onChange={(e) => set(i, { field: e.target.value })} placeholder="city" />
					</label>
					<label>
						Value
						<input value={fact.value} onChange={(e) => set(i, { value: e.target.value })} placeholder="Rome, or @Ben" />
					</label>
				</div>
			))}
			<p className="hint">Start a value with @ to link to a datum by name or alias.</p>
			<details className="more">
				<summary>More</summary>
				<div>
					<label>
						Alias
						<input value={alias} onChange={(e) => setAlias(e.target.value)} />
					</label>
					<Picker label="Worked out from" onChoose={(c) => 'id' in c && setSource(c)} />
					{source && <p>Worked out from {source.name}</p>}
				</div>
			</details>
			<span className="buttons">
				<button type="button" onClick={() => setFacts([...facts, { field: '', value: '' }])}>
					Another fact
				</button>
				<button type="submit">Add</button>
			</span>
		</form>
	)
}
