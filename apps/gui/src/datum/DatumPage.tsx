import { type FormEvent, useState } from 'react'
import { day, time, useApp, useDna } from '../app.ts'
import {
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
} from '../dna/index.ts'
import { Cell, CodeConfirm, Dialog, Name, Pager, Refusal } from '../parts.tsx'
import { listHref } from '../route.ts'

/** Keeps the facts of one field together, in the order the fields were first said. */
function byField(facts: Fact[]): Fact[] {
	const fields = [...new Set(facts.map((f) => f.field))]
	return fields.flatMap((field) => facts.filter((f) => f.field === field))
}

export function DatumPage({ id }: { id: string }) {
	const { reading, acting, run } = useApp()
	const [cursor, setCursor] = useState<string>()
	const [erasing, setErasing] = useState(false)
	const { data: datum, error } = useDna(() => datumShow(id, reading, { cursor, limit: 20 }), [id, reading, cursor])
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
			{datum.removed && !datum.isList && (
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
			{datum.isList && (
				<p>
					This is a list. <a href={listHref(datum.id)}>Open its items</a>.
				</p>
			)}

			<section aria-labelledby="facts">
				<h2 id="facts">Facts</h2>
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
								<FactRow key={fact.id} fact={fact} />
							))}
						</tbody>
					</table>
				) : (
					<p>This view reads no fact about it.</p>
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
						{!datum.removed && !datum.isList && (
							<>
								<button type="button" onClick={() => run(() => datumRemove(id, acting), `Removed ${datum.name}.`)}>
									Remove
								</button>
								<p className="hint">It no longer turns up. All stays recorded, and you can bring it back.</p>
							</>
						)}
						<button type="button" className="danger" onClick={() => setErasing(true)}>
							Erase for good…
						</button>
					</div>
				</details>
			</section>
			{erasing && <Erase id={id} close={() => setErasing(false)} />}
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

function FactRow({ fact }: { fact: Fact }) {
	const { acting, run } = useApp()
	const [mode, setMode] = useState<'change' | 'correct'>()
	const [value, setValue] = useState('')
	const open = (next: 'change' | 'correct') => {
		setMode(next)
		setValue(fact.link ? `@${fact.link.id}` : fact.value)
	}
	const save = async (event: FormEvent) => {
		event.preventDefault()
		const change = mode === 'correct' ? factCorrect : factChange
		if (await run(() => change(fact.id, value, acting), `Saved ${fact.field}.`)) setMode(undefined)
	}
	const said = `${fact.field} ${fact.value}`
	return (
		<tr>
			<Cell label="Field">{fact.field}</Cell>
			<Cell label="Value">
				{mode ? (
					<form className="row" onSubmit={save} onKeyDown={(e) => e.key === 'Escape' && setMode(undefined)}>
						<label>
							{mode === 'change' ? 'New value' : 'What is right'}
							{/* biome-ignore lint/a11y/noAutofocus: the person just asked for this form */}
							<input value={value} onChange={(e) => setValue(e.target.value)} autoFocus />
						</label>
						<button type="submit">Save</button>
						<button type="button" onClick={() => setMode(undefined)}>
							Cancel
						</button>
					</form>
				) : fact.link ? (
					<Name of={fact.link} />
				) : (
					<span className="value">{fact.value}</span>
				)}
			</Cell>
			<Cell label="Said by">
				{fact.by.name} <small>{day(fact.at)}</small>
			</Cell>
			<Cell label="Actions">
				<span className="buttons">
					{!mode && !fact.erased && (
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
								onClick={() => run(() => factRemove(fact.id, acting), `Removed ${said}.`)}
							>
								Remove
							</button>
						</>
					)}
				</span>
			</Cell>
		</tr>
	)
}

function AddFact({ id }: { id: string }) {
	const { acting, run } = useApp()
	const [field, setField] = useState('')
	const [value, setValue] = useState('')
	const save = async (event: FormEvent) => {
		event.preventDefault()
		if (!(await run(() => factAdd(id, { field, value }, acting), `Added ${field}.`))) return
		setField('')
		setValue('')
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
		</form>
	)
}

/** `datum erase`: first what it deletes and leaves, then a confirmation. */
function Erase({ id, close }: { id: string; close: () => void }) {
	const { acting, run } = useApp()
	const { data: plan, error } = useDna<ErasePlan>(() => datumErase(id, {}, acting), [id])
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
					<CodeConfirm
						action="Erase for good"
						onCancel={close}
						onConfirm={async (code) => {
							await datumErase(id, { yes: true, code }, acting)
							await run(async () => {}, `Erased ${plan.what}.`)
							close()
						}}
					/>
				</>
			)}
		</Dialog>
	)
}
