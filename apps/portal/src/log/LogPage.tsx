import { useEffect, useState } from 'react'
import { time, useApp, useDna } from '../app.ts'
import { datumShow, log, viewShow } from '../dna/index.ts'
import { Cell, Name, Pager, Refusal } from '../parts.tsx'

export function LogPage({ datum }: { datum?: string }) {
	const { reading, acting } = useApp()
	const [only, setOnly] = useState('')
	const [since, setSince] = useState('')
	const [cursor, setCursor] = useState<string>()
	useEffect(() => setCursor(undefined), [datum, only, since])
	const { data, error } = useDna(
		() => log({ datum, only: only || undefined, since: since || undefined, cursor }),
		[datum, only, since, cursor],
	)
	const { data: about } = useDna(
		() => (datum ? datumShow(datum, { ...reading, history: true }) : Promise.resolve(undefined)),
		[datum, reading],
	)
	const { data: views } = useDna(() => viewShow(acting.view), [acting.view])
	return (
		<>
			<h1>Log</h1>
			{about && (
				<p>
					Only steps about <Name of={about} />. <a href="#/log">Show all steps</a>
				</p>
			)}
			<div className="row">
				<label>
					Done by
					<select value={only} onChange={(e) => setOnly(e.target.value)}>
						<option value="">Anyone</option>
						{views?.includes.map((p) => (
							<option key={p.id} value={p.id}>
								{p.name}
							</option>
						))}
					</select>
				</label>
				<label>
					Since
					<input type="date" value={since} onChange={(e) => setSince(e.target.value)} />
				</label>
			</div>
			<Refusal error={error} />
			{data && (
				<>
					<table aria-label="Steps, newest first">
						<thead>
							<tr>
								<th>When</th>
								<th>Who</th>
								<th>Did</th>
								<th>About</th>
								<th>Field</th>
								<th>Value</th>
								<th>Was</th>
							</tr>
						</thead>
						<tbody>
							{data.rows.map((step) => (
								<tr key={step.seq}>
									<Cell label="When">{time(step.at)}</Cell>
									<Cell label="Who">{step.by.name}</Cell>
									<Cell label="Did">{step.did}</Cell>
									<Cell label="About">
										<Name of={step.about} />
									</Cell>
									<Cell label="Field">{step.field}</Cell>
									<Cell label="Value">{step.value}</Cell>
									<Cell label="Was">{step.was}</Cell>
								</tr>
							))}
						</tbody>
					</table>
					<Pager page={data} to={setCursor} what="steps" />
				</>
			)}
		</>
	)
}
