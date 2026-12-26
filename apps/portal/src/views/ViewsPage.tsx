import { useState } from 'react'
import { day, useApp, useDna } from '../app.ts'
import { datumAdd, type ViewSummary, viewAdd, viewChange, viewList, viewRemove } from '../dna/index.ts'
import { Name, Picker, Refusal } from '../parts.tsx'

export function ViewsPage() {
	const { acting, run } = useApp()
	const { data, error } = useDna(() => viewList(acting.by), [acting.by])
	const [history, setHistory] = useState(false)
	const [name, setName] = useState('')
	return (
		<>
			<div className="title">
				<h1>Views</h1>
				<label className="check">
					<input type="checkbox" checked={history} onChange={(e) => setHistory(e.target.checked)} />
					Show who used to be included
				</label>
			</div>
			<p>
				A view includes what chosen people and agents recorded. Changing it deletes nothing. Here are the views that you
				made or that include you.
			</p>
			<Refusal error={error} />
			{data?.map((view) => (
				<View key={view.name} view={view} history={history} />
			))}
			<form
				className="row"
				onSubmit={async (e) => {
					e.preventDefault()
					if (await run(() => viewAdd(name, [], acting), `Added the view ${name}.`)) setName('')
				}}
			>
				<label>
					New view, starting from {acting.view}
					<input value={name} onChange={(e) => setName(e.target.value)} />
				</label>
				<button type="submit">Add view</button>
			</form>
		</>
	)
}

function View({ view, history }: { view: ViewSummary; history: boolean }) {
	const { acting, run } = useApp()
	return (
		<section aria-label={`View ${view.name}`} className="panel">
			<h2>
				{view.name} {view.name === acting.view && <span className="tag">in use</span>}
			</h2>
			<p className="hint">
				{view.madeBy.id === acting.by ? 'You made it' : `Made by ${view.madeBy.name}`}.{' '}
				{view.includes.some((p) => p.id === acting.by) ? 'It includes you.' : 'It does not include you.'}
			</p>
			<ul>
				{view.includes.map((who) => (
					<li key={who.id}>
						<Name of={who} />{' '}
						<button
							type="button"
							aria-label={`Exclude ${who.name} from ${view.name}`}
							onClick={() => run(() => viewChange(view.name, { exclude: [who.id] }, acting), `Excluded ${who.name}.`)}
						>
							Exclude
						</button>
					</li>
				))}
				{history &&
					view.excluded.map((e) => (
						<li key={e.who.id} className="ended">
							<Name of={e.who} />{' '}
							<small>
								excluded by {e.by.name} on {day(e.at)}
							</small>
						</li>
					))}
			</ul>
			<Picker
				label={`Include in ${view.name}`}
				create="Include a new one called"
				onChoose={(chosen) =>
					run(async () => {
						const who = 'id' in chosen ? chosen.id : (await datumAdd({ name: chosen.name }, acting)).id
						await viewChange(view.name, { include: [who] }, acting)
					}, `Included ${chosen.name}.`)
				}
			/>
			<details className="more">
				<summary>More</summary>
				<div>
					<button type="button" onClick={() => run(() => viewRemove(view.name, acting), `Removed ${view.name}.`)}>
						Remove the view {view.name}
					</button>
					<p className="hint">All that was recorded stays.</p>
				</div>
			</details>
		</section>
	)
}

/** Somebody whom no view includes, and who made none, can make one. */
export function NoView() {
	const { acting, run } = useApp()
	const [name, setName] = useState('')
	return (
		<>
			<h1>No view yet</h1>
			<p>No view includes you, and you made none. Make one to record and to read. It includes you.</p>
			<form
				className="row"
				onSubmit={(e) => {
					e.preventDefault()
					run(() => viewAdd(name, [], acting), `Added the view ${name}.`)
				}}
			>
				<label>
					Name of your view
					<input value={name} onChange={(e) => setName(e.target.value)} />
				</label>
				<button type="submit">Make the view</button>
			</form>
		</>
	)
}
