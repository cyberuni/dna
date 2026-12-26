import { type FormEvent, type ReactNode, useEffect, useId, useRef, useState } from 'react'
import { useApp, useDna } from './app.ts'
import { datumSearch, draftTerminal, type Page, type Summary } from './dna/index.ts'
import { datumHref } from './route.ts'

export function Name({ of }: { of: { id: string; name: string } }) {
	return <a href={datumHref(of.id)}>{of.name}</a>
}

export function Refusal({ error }: { error?: string }) {
	return error ? (
		<p className="refusal" role="alert">
			{error}
		</p>
	) : null
}

export function Pager({ page, to, what }: { page: Page<unknown>; to: (cursor?: string) => void; what: string }) {
	const first = page.rows.length ? page.from + 1 : 0
	const last = page.from + page.rows.length
	return (
		<nav className="pager" aria-label={`Pages of ${what}`}>
			<span>
				{first.toLocaleString('en-US')} to {last.toLocaleString('en-US')} of{' '}
				<strong>{page.total.toLocaleString('en-US')}</strong> {what}
			</span>
			{(page.previous !== undefined || page.next !== undefined) && (
				<span className="buttons">
					<button type="button" disabled={page.previous === undefined} onClick={() => to(undefined)}>
						First page
					</button>
					<button type="button" disabled={page.previous === undefined} onClick={() => to(page.previous)}>
						Previous
					</button>
					<button type="button" disabled={page.next === undefined} onClick={() => to(page.next)}>
						Next
					</button>
				</span>
			)}
		</nav>
	)
}

/** A row of a table that becomes a card on a narrow screen reads its column from `label`. */
export function Cell({ label, children }: { label: string; children: ReactNode }) {
	return <td data-label={label}>{children}</td>
}

export function Dialog({ title, onClose, children }: { title: string; onClose: () => void; children: ReactNode }) {
	const dialog = useRef<HTMLDialogElement>(null)
	const heading = useId()
	useEffect(() => {
		const opener = document.activeElement as HTMLElement | null
		dialog.current?.showModal()
		return () => opener?.focus()
	}, [])
	return (
		<dialog ref={dialog} aria-labelledby={heading} onClose={onClose}>
			<h2 id={heading}>{title}</h2>
			{children}
		</dialog>
	)
}

/** A confirmation of something that loses data: the person types a word. */
export function Confirm({
	word,
	action,
	onConfirm,
	onCancel,
}: {
	word: string
	action: string
	onConfirm: () => void
	onCancel: () => void
}) {
	const [typed, setTyped] = useState('')
	const submit = (event: FormEvent) => {
		event.preventDefault()
		if (typed === word) onConfirm()
	}
	return (
		<form onSubmit={submit}>
			<label>
				To confirm, type <strong>{word}</strong>
				<input value={typed} onChange={(e) => setTyped(e.target.value)} autoComplete="off" />
			</label>
			<span className="buttons">
				<button type="submit" className="danger" disabled={typed !== word}>
					{action}
				</button>
				<button type="button" onClick={onCancel}>
					Cancel
				</button>
			</span>
		</form>
	)
}

/**
 * A confirmation with the code that only the terminal shows. A refusal stays in the dialog.
 */
export function CodeConfirm({
	action,
	onConfirm,
	onCancel,
}: {
	action: string
	onConfirm: (code: string) => Promise<unknown>
	onCancel: () => void
}) {
	const [code, setCode] = useState('')
	const [refused, setRefused] = useState<string>()
	const terminal = draftTerminal()
	return (
		<form
			onSubmit={async (event: FormEvent) => {
				event.preventDefault()
				setRefused(undefined)
				try {
					await onConfirm(code)
				} catch (error) {
					setRefused((error as Error).message)
					setCode('')
				}
			}}
		>
			<p>
				Run <code>dna open --code</code> in your terminal, and type the code it shows. A program that only controls this
				browser cannot read it.
			</p>
			{terminal && (
				<figure className="sample">
					<figcaption>
						Sample for this draft: what your terminal would print. The real portal never gets the code.
					</figcaption>
					<pre data-testid="terminal">{terminal}</pre>
				</figure>
			)}
			<label>
				Code from your terminal
				<input value={code} onChange={(e) => setCode(e.target.value)} autoComplete="off" spellCheck={false} />
			</label>
			<Refusal error={refused} />
			<span className="buttons">
				<button type="submit" className="danger" disabled={code.trim().length !== 6}>
					{action}
				</button>
				<button type="button" onClick={onCancel}>
					Cancel
				</button>
			</span>
		</form>
	)
}

/**
 * The buttons of a row, in one of two ways. `always` shows them all. `quiet` shows them on the row that has the
 * pointer or the focus, keeps what deletes in a menu, and on a phone shows one button that opens them.
 * Quiet buttons are only unseen, so the keyboard and a screen reader always reach them.
 */
export function RowActions({ what, children, erase }: { what: string; children?: ReactNode; erase?: ReactNode }) {
	const { buttons } = useApp()
	const [open, setOpen] = useState(false)
	if (!children && !erase) return null
	if (buttons === 'always') {
		return (
			<span className="buttons">
				{children}
				{erase}
			</span>
		)
	}
	return (
		<div className="quiet">
			<button
				type="button"
				className="opener"
				aria-expanded={open}
				aria-label={`Actions for ${what}`}
				onClick={() => setOpen(!open)}
			>
				Actions
			</button>
			<span className="buttons">
				{children}
				{erase && (
					<details
						className="rowmenu"
						onKeyDown={(e) => {
							if (e.key !== 'Escape') return
							e.currentTarget.open = false
							e.currentTarget.querySelector('summary')?.focus()
						}}
						onBlur={(e) => {
							if (!e.currentTarget.contains(e.relatedTarget)) e.currentTarget.open = false
						}}
					>
						<summary aria-label={`More for ${what}`}>⋯</summary>
						<div>{erase}</div>
					</details>
				)}
			</span>
		</div>
	)
}

export interface Chosen {
	id?: string
	name: string
}

/**
 * A box that finds a datum while the person types. With `create`, a text that fits nothing can be made new.
 * Arrow keys move, Enter chooses, Escape closes.
 */
export function Picker({
	label,
	onChoose,
	create,
	skip,
}: {
	label: string
	onChoose: (chosen: Summary | { name: string }) => void
	create?: string
	skip?: string
}) {
	const { reading } = useApp()
	const [text, setText] = useState('')
	const [at, setAt] = useState(0)
	const [open, setOpen] = useState(false)
	const id = useId()
	const words = text.trim()
	const { data } = useDna(
		() => (words ? datumSearch({ words, limit: 8 }, reading) : Promise.resolve(undefined)),
		[words, reading],
	)
	const found = words ? (data?.rows.filter((r) => r.id !== skip) ?? []) : []
	const exact = found.some((r) => r.name.toLowerCase() === words.toLowerCase())
	const options = [
		...found.map((r) => ({ key: r.id, label: r.name, about: r.about || r.id, value: r as Summary | { name: string } })),
		...(create && words && data && !exact
			? [{ key: 'new', label: `${create} “${words}”`, about: '', value: { name: words } }]
			: []),
	]
	const choose = (i: number) => {
		const option = options[i]
		if (!option) return
		setText('')
		setOpen(false)
		setAt(0)
		onChoose(option.value)
	}
	const showing = open && options.length > 0
	return (
		<div className="picker">
			<label htmlFor={id}>{label}</label>
			<input
				id={id}
				role="combobox"
				aria-expanded={showing}
				aria-controls={`${id}-list`}
				aria-autocomplete="list"
				aria-activedescendant={showing ? `${id}-${at}` : undefined}
				autoComplete="off"
				value={text}
				onChange={(e) => {
					setText(e.target.value)
					setOpen(true)
					setAt(0)
				}}
				onBlur={() => setOpen(false)}
				onKeyDown={(e) => {
					if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
						e.preventDefault()
						const by = e.key === 'ArrowDown' ? 1 : -1
						setOpen(true)
						setAt((i) => (i + by + options.length) % Math.max(1, options.length))
					} else if (e.key === 'Enter') {
						e.preventDefault()
						if (showing) choose(at)
					} else if (e.key === 'Escape') setOpen(false)
				}}
			/>
			{showing && (
				<div id={`${id}-list`} role="listbox" tabIndex={-1} aria-label={label}>
					{options.map((o, i) => (
						<div
							key={o.key}
							id={`${id}-${i}`}
							role="option"
							tabIndex={-1}
							aria-selected={i === at}
							onMouseDown={(e) => {
								e.preventDefault()
								choose(i)
							}}
						>
							{o.label} <small>{o.about}</small>
						</div>
					))}
				</div>
			)}
		</div>
	)
}
