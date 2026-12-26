import { useState } from 'react'
import { count, time, useApp, useDna } from '../app.ts'
import {
	loadSample,
	type RestorePlan,
	service,
	storeBackup,
	storeCheck,
	storeRestore,
	storeShow,
} from '../dna/index.ts'
import { Cell, CodeConfirm, Dialog, Pager, Refusal, RowActions } from '../parts.tsx'
import { go } from '../route.ts'

const size = (bytes: number) => `${(bytes / 1_000_000).toFixed(1)} MB`
const ROWS = 10

export function StorePage() {
	const { run } = useApp()
	const { data: store, error } = useDna(storeShow, [])
	const { data: running } = useDna(service, [])
	const [checked, setChecked] = useState('')
	const [plan, setPlan] = useState<RestorePlan>()
	const [from, setFrom] = useState(0)
	if (error) return <Refusal error={error} />
	if (!store) return null
	const rows = store.backups.slice(from, from + ROWS)

	return (
		<>
			<h1>Store</h1>
			<p>
				<strong>{count(store.datums, 'datum')}</strong>, {size(store.bytes)}, in <code>{store.file}</code>
			</p>
			<span className="buttons">
				<button type="button" onClick={async () => setChecked((await storeCheck()).says)}>
					Check the store
				</button>
				<button type="button" onClick={() => run(storeBackup, 'Made a backup.')}>
					Back up now
				</button>
			</span>
			{checked && <p>{checked}</p>}

			<section aria-labelledby="backups">
				<h2 id="backups">Backups</h2>
				<p className="hint">
					DNA writes them to <code>{store.backupFolder}</code> and names them itself. This page cannot write or read a
					file anywhere else. To keep a copy somewhere else, use <code>dna store backup &lt;file&gt;</code>.
				</p>
				{store.backups.length === 0 ? (
					<p>No backups yet.</p>
				) : (
					<>
						<table aria-label="Backups">
							<thead>
								<tr>
									<th>Backup</th>
									<th>Made</th>
									<th>Holds</th>
									<th>
										<span className="unseen">Actions</span>
									</th>
								</tr>
							</thead>
							<tbody>
								{rows.map((backup) => (
									<tr key={backup.name}>
										<Cell label="Backup">
											{backup.name}
											{backup.replaced && <span className="tag">replaced by a restore</span>}
										</Cell>
										<Cell label="Made">{time(backup.at)}</Cell>
										<Cell label="Holds">
											{count(backup.datums, 'datum')}, {size(backup.bytes)}
										</Cell>
										<Cell label="">
											<RowActions what={backup.name}>
												<button
													type="button"
													aria-label={`Restore ${backup.name}`}
													onClick={async () => setPlan(await storeRestore(backup.name, false))}
												>
													Restore…
												</button>
											</RowActions>
										</Cell>
									</tr>
								))}
							</tbody>
						</table>
						<Pager
							what="backups"
							page={{
								rows,
								from,
								total: store.backups.length,
								previous: from > 0 ? String(from - ROWS) : undefined,
								next: from + ROWS < store.backups.length ? String(from + ROWS) : undefined,
							}}
							to={(cursor) => setFrom(Number(cursor ?? 0))}
						/>
					</>
				)}
			</section>

			<details className="more">
				<summary>More</summary>
				<div>
					{running && (
						<p>
							The service {running.running ? 'runs' : 'does not run'}, version {running.version}.
							{running.wrong && ` ${running.wrong}`}
						</p>
					)}
					<p className="hint">Erasing is on the page of each thing, under More.</p>
					<button
						type="button"
						onClick={() => {
							loadSample({ empty: true })
							go('#/')
						}}
					>
						Draft only: see an empty store
					</button>
				</div>
			</details>

			{plan && <Restore plan={plan} close={() => setPlan(undefined)} />}
		</>
	)
}

/** `store restore`: first what would be lost, then a confirmation. */
function Restore({ plan, close }: { plan: RestorePlan; close: () => void }) {
	const { run } = useApp()
	return (
		<Dialog title={`Restore ${plan.backup.name}`} onClose={close}>
			<p>
				The store goes back to {time(plan.backup.at)}.{' '}
				<strong>{count(plan.steps, 'step')} recorded since then would be lost.</strong>
				{plan.steps > plan.latest.length && ` The latest ${plan.latest.length}:`}
			</p>
			<ul>
				{plan.latest.map((s) => (
					<li key={s.seq}>
						{s.by.name} {s.did} {s.about.name}
						{s.field && `, ${s.field}`}
						{s.value && `: ${s.value}`}
					</li>
				))}
			</ul>
			{plan.comesBack.length > 0 && (
				<>
					<p>
						<strong>What was erased since then comes back:</strong>
					</p>
					<ul>
						{plan.comesBack.map((line) => (
							<li key={line}>{line}</li>
						))}
					</ul>
				</>
			)}
			<p>The store of now is kept as a backup.</p>
			<CodeConfirm
				action="Restore"
				onCancel={close}
				onConfirm={async (code) => {
					await storeRestore(plan.backup.name, true, code)
					await run(async () => {}, `Restored ${plan.backup.name}.`)
					close()
				}}
			/>
		</Dialog>
	)
}
