import { type FormEvent, useState } from 'react'
import { count, day, time, useApp, useDna } from '../app.ts'
import {
	aliasAdd,
	aliasChange,
	aliasRemove,
	type Datum,
	datumErase,
	datumRemove,
	datumShow,
	type ErasePlan,
	type Fact,
	factAdd,
	factChange,
	factCorrect,
	factRemove,
	list,
	listChange,
} from '../dna/index.ts'
import { Cell, CodeConfirm, Confirm, Dialog, Name, Pager, Picker, Refusal, RowActions } from '../parts.tsx'
import { listHref } from '../route.ts'

type Erasing = { field?: string; fact?: string }

/** Keeps the facts of one field together, in the order the fields were first said. */
function byField(facts: Fact[]): Fact[] {
	const fields = [...new Set(facts.map((f) => f.field))]
	return fields.flatMap((field) => facts.filter((f) => f.field === field))
}

export function DatumPage({ id }: { id: string }) {
	const { reading, acting, run } = useApp()
	const [history, setHistory] = useState(false)
	const [cursor, setCursor] = useState<string>()
	const [erasing, setErasing] = useState<Erasing>()
	const { data: datum, error } = useDna(
		() => datumShow(id, { ...reading, history }, { cursor, limit: 20 }),
		[id, reading, history, cursor],
	)
	if (error) return <Refusal error={error} />
	if (!datum) return null

	if (datum.erased) {
		return (
			<>
				<h1>{datum.name}</h1>
				<p>
					{datum.erased.by.name} erased this on {day(datum.erased.at)}. Only the id is left.
				</p>
				<p>
					<a href={`#/log?datum=${encodeURIComponent(datum.id)}`}>Its steps in the log</a>
				</p>
			</>
		)
	}

	return (
		<>
			<Heading datum={datum} />
			{datum.removed && (
				<p className="notice">
					{datum.removed.by.name} removed this on {day(datum.removed.at)}. It no longer turns up.{' '}
					<button
						type="button"
						onClick={() => run(() => datumRemove(datum.removed?.id ?? id, acting), 'Brought back.')}
					>
						Bring back
					</button>
				</p>
			)}
			{datum.stale && <p className="notice">Needs another look: {datum.stale}.</p>}
			{datum.derivedFrom && (
				<p>
					Worked out from <Name of={datum.derivedFrom} />.
				</p>
			)}
			{datum.derived > 0 && <p>{count(datum.derived, 'thing was', 'things were')} worked out from this.</p>}
			{datum.isList && (
				<p>
					This is a list. <a href={listHref(datum.id)}>Open its items</a>.
				</p>
			)}
			<Aliases datum={datum} />

			<section aria-labelledby="facts">
				<div className="title">
					<h2 id="facts">Facts</h2>
					<label className="check">
						<input type="checkbox" checked={history} onChange={(e) => setHistory(e.target.checked)} />
						Show history
					</label>
				</div>
				{datum.facts.length ? (
					<table aria-label="Facts">
						<thead>
							<tr>
								<th>Field</th>
								<th>Value</th>
								<th>Said by</th>
								<th>
									<span className="unseen">Actions</span>
								</th>
							</tr>
						</thead>
						<tbody>
							{byField(datum.facts).map((fact) => (
								<FactRow key={fact.id} fact={fact} erase={setErasing} />
							))}
						</tbody>
					</table>
				) : (
					<p>No facts yet.</p>
				)}
				<AddFact id={id} />
			</section>

			<section aria-labelledby="links">
				<h2 id="links">What links to it</h2>
				{datum.links.total ? (
					<>
						<ul>
							{datum.links.rows.map((link) => (
								<li key={`${link.from.id} ${link.field}`}>
									{link.from.isList ? <a href={listHref(link.from.id)}>{link.from.name}</a> : <Name of={link.from} />}{' '}
									<small>{link.field}</small>
								</li>
							))}
						</ul>
						<Pager page={datum.links} to={setCursor} what="links" />
					</>
				) : (
					<p>Nothing links to it.</p>
				)}
				{!datum.isList && <PutOnList datum={datum} />}
			</section>

			<section aria-labelledby="rest">
				<h2 id="rest">The datum itself</h2>
				<p>
					Added by <Name of={datum.addedBy} /> on {time(datum.addedAt)}. Its id is <code>{datum.id}</code>.{' '}
					<a href={`#/log?datum=${encodeURIComponent(datum.id)}`}>Its steps in the log</a>
				</p>
				<details className="more">
					<summary>More</summary>
					<div>
						{!datum.removed && (
							<>
								<button type="button" onClick={() => run(() => datumRemove(id, acting), `Removed ${datum.name}.`)}>
									Remove
								</button>
								<p className="hint">It no longer turns up. All stays recorded, and you can bring it back.</p>
							</>
						)}
						<button type="button" className="danger" onClick={() => setErasing({})}>
							Erase for good…
						</button>
					</div>
				</details>
			</section>
			{erasing && <Erase id={id} what={erasing} close={() => setErasing(undefined)} />}
		</>
	)
}

function Heading({ datum }: { datum: Datum }) {
	const { acting, run } = useApp()
	const [name, setName] = useState<string>()
	const save = async (event: FormEvent) => {
		event.preventDefault()
		if (
			name !== undefined &&
			(await run(() => factChange({ datum: datum.id, field: 'name' }, name, acting), 'Renamed.'))
		)
			setName(undefined)
	}
	if (name === undefined) {
		return (
			<div className="title">
				<h1>{datum.name}</h1>
				<button type="button" onClick={() => setName(datum.name)}>
					Rename
				</button>
			</div>
		)
	}
	return (
		<form className="row" onSubmit={save} onKeyDown={(e) => e.key === 'Escape' && setName(undefined)}>
			<label>
				Name
				{/* biome-ignore lint/a11y/noAutofocus: the person just asked for this form */}
				<input value={name} onChange={(e) => setName(e.target.value)} autoFocus />
			</label>
			<button type="submit">Save name</button>
			<button type="button" onClick={() => setName(undefined)}>
				Cancel
			</button>
		</form>
	)
}

function Aliases({ datum }: { datum: Datum }) {
	const { acting, run } = useApp()
	/** The alias being changed. An empty text means a new one. */
	const [editing, setEditing] = useState<string>()
	const [text, setText] = useState('')
	const edit = (alias: string) => {
		setEditing(alias)
		setText(alias)
	}
	const save = async (event: FormEvent) => {
		event.preventDefault()
		const ok = await run(
			() => (editing ? aliasChange(editing, text, acting) : aliasAdd(datum.id, text, acting)),
			'Alias saved.',
		)
		if (ok) setEditing(undefined)
	}
	return (
		<div className="aliases">
			<span>Also called:</span>
			{datum.aliases.map((alias) => (
				<span key={alias} className="chip">
					{alias}
					<button type="button" aria-label={`Change the alias ${alias}`} onClick={() => edit(alias)}>
						Change
					</button>
					<button
						type="button"
						aria-label={`Remove the alias ${alias}`}
						onClick={() => run(() => aliasRemove(alias, acting), 'Alias removed.')}
					>
						Remove
					</button>
				</span>
			))}
			{editing === undefined ? (
				<button type="button" onClick={() => edit('')}>
					Add an alias
				</button>
			) : (
				<form className="row" onSubmit={save} onKeyDown={(e) => e.key === 'Escape' && setEditing(undefined)}>
					<input
						aria-label="Alias"
						value={text}
						onChange={(e) => setText(e.target.value)}
						// biome-ignore lint/a11y/noAutofocus: the person just asked for this form
						autoFocus
					/>
					<button type="submit">Save alias</button>
					<button type="button" onClick={() => setEditing(undefined)}>
						Cancel
					</button>
				</form>
			)}
		</div>
	)
}

function FactRow({ fact, erase }: { fact: Fact; erase: (what: Erasing) => void }) {
	const { acting, run } = useApp()
	const [mode, setMode] = useState<'change' | 'correct'>()
	const [value, setValue] = useState('')
	const [since, setSince] = useState('')
	const open = (next: 'change' | 'correct') => {
		setMode(next)
		setValue(fact.link ? `@${fact.link.id}` : fact.value)
		setSince('')
	}
	const save = async (event: FormEvent) => {
		event.preventDefault()
		const change = mode === 'correct' ? factCorrect : factChange
		if (await run(() => change(fact.id, value, acting, since), `Saved ${fact.field}.`)) setMode(undefined)
	}
	const said = `${fact.field} ${fact.value}`
	return (
		<tr className={fact.ended ? 'ended' : undefined}>
			<Cell label="Field">{fact.field}</Cell>
			<Cell label="Value">
				{mode ? (
					<form className="row" onSubmit={save} onKeyDown={(e) => e.key === 'Escape' && setMode(undefined)}>
						<label>
							{mode === 'change' ? 'New value' : 'What is right'}
							{/* biome-ignore lint/a11y/noAutofocus: the person just asked for this form */}
							<input value={value} onChange={(e) => setValue(e.target.value)} autoFocus />
						</label>
						<label>
							Since
							<input type="date" value={since} onChange={(e) => setSince(e.target.value)} />
						</label>
						<button type="submit">Save</button>
						<button type="button" onClick={() => setMode(undefined)}>
							Cancel
						</button>
					</form>
				) : (
					<>
						{fact.link ? <Name of={fact.link} /> : <span className="value">{fact.value}</span>}
						{fact.since && <small> since {fact.since}</small>}
						{fact.derivedFrom && (
							<small>
								{' '}
								worked out from <Name of={fact.derivedFrom} />
							</small>
						)}
						{fact.stale && <p className="stale">Needs another look: {fact.stale}.</p>}
						{fact.ended && (
							<p className="hint">
								{fact.ended.how} by {fact.ended.by.name} on {day(fact.ended.at)}
								{fact.ended.now !== undefined && `, now ${fact.ended.now}`}
							</p>
						)}
					</>
				)}
			</Cell>
			<Cell label="Said by">
				{fact.by.name} <small>{day(fact.at)}</small>
			</Cell>
			<Cell label="">
				<RowActions
					what={said}
					erase={
						!fact.erased &&
						!mode && (
							<button
								type="button"
								className="danger"
								aria-label={`Erase ${said}`}
								onClick={() => erase({ fact: fact.id })}
							>
								Erase…
							</button>
						)
					}
				>
					{!fact.ended && !mode && (
						<>
							<button type="button" aria-label={`Change ${said}`} onClick={() => open('change')}>
								Change
							</button>
							<button type="button" aria-label={`Correct ${said}`} onClick={() => open('correct')}>
								Correct
							</button>
							<button
								type="button"
								aria-label={`Remove ${said}`}
								onClick={() => run(() => factRemove(fact.id, acting), `Removed ${said}. History keeps it.`)}
							>
								Remove
							</button>
						</>
					)}
				</RowActions>
			</Cell>
		</tr>
	)
}

function AddFact({ id }: { id: string }) {
	const { acting, run } = useApp()
	const [field, setField] = useState('')
	const [value, setValue] = useState('')
	const [since, setSince] = useState('')
	const [source, setSource] = useState<{ id: string; name: string }>()
	const save = async (event: FormEvent) => {
		event.preventDefault()
		const ok = await run(() => factAdd(id, { field, value, since, derivedFrom: source?.id }, acting), `Added ${field}.`)
		if (!ok) return
		setField('')
		setValue('')
		setSince('')
		setSource(undefined)
	}
	return (
		<form className="panel" aria-label="Add a fact" onSubmit={save}>
			<div className="row">
				<label>
					Field
					<input value={field} onChange={(e) => setField(e.target.value)} placeholder="city" />
				</label>
				<label>
					Value
					<input value={value} onChange={(e) => setValue(e.target.value)} placeholder="Rome, or @Ben" />
				</label>
				<button type="submit">Add fact</button>
			</div>
			<details className="more">
				<summary>More</summary>
				<div>
					<label>
						Since
						<input type="date" value={since} onChange={(e) => setSince(e.target.value)} />
					</label>
					<Picker label="Worked out from" onChoose={(c) => 'id' in c && setSource(c)} />
					{source && <p>Worked out from {source.name}</p>}
				</div>
			</details>
		</form>
	)
}

function PutOnList({ datum }: { datum: Datum }) {
	const { acting, reading, run } = useApp()
	const { data: lists } = useDna(() => list(reading), [reading])
	const [chosen, setChosen] = useState('')
	if (!lists?.length) return null
	return (
		<form
			className="row"
			onSubmit={(e) => {
				e.preventDefault()
				const to = lists.find((l) => l.id === chosen)
				if (to) run(() => listChange(to.id, { add: [datum.id] }, acting), `Put on ${to.name}.`)
			}}
		>
			<label>
				Put on a list
				<select value={chosen} onChange={(e) => setChosen(e.target.value)}>
					<option value="">Choose a list</option>
					{lists.map((l) => (
						<option key={l.id} value={l.id}>
							{l.name}
						</option>
					))}
				</select>
			</label>
			<button type="submit" disabled={!chosen}>
				Put on
			</button>
		</form>
	)
}

/** `datum erase`: first what it deletes and leaves, then a confirmation. */
function Erase({ id, what, close }: { id: string; what: Erasing; close: () => void }) {
	const { acting, run } = useApp()
	const { data: plan, error } = useDna<ErasePlan>(() => datumErase(id, what, acting), [id])
	const whole = what.fact === undefined
	return (
		<Dialog title={plan ? `Erase ${plan.what} for good` : 'Erase for good'} onClose={close}>
			<Refusal error={error} />
			{plan && (
				<>
					<p>
						<strong>This cannot be undone.</strong> It deletes:
					</p>
					<ul>
						{plan.deletes.map((line, i) => (
							// biome-ignore lint/suspicious/noArrayIndexKey: two facts can read the same
							<li key={i}>{line}</li>
						))}
					</ul>
					<p>What stays:</p>
					<ul>
						{plan.leaves.map((line) => (
							<li key={line}>{line}</li>
						))}
					</ul>
					{whole ? (
						<CodeConfirm
							action="Erase for good"
							onCancel={close}
							onConfirm={async (code) => {
								await datumErase(id, { ...what, yes: true, code }, acting)
								await run(async () => {}, `Erased ${plan.what}.`)
								close()
							}}
						/>
					) : (
						<Confirm
							word="erase"
							action="Erase for good"
							onCancel={close}
							onConfirm={async () => {
								await run(() => datumErase(id, { ...what, yes: true }, acting), `Erased ${plan.what}.`)
								close()
							}}
						/>
					)}
				</>
			)}
		</Dialog>
	)
}
