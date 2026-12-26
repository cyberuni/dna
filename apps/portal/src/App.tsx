import { type RefObject, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { AppContext, type AppState, remember, remembered, useDna } from './app.ts'
import { DatumPage } from './datum/DatumPage.tsx'
import { lookAgain, type Ref, Refused, viewList } from './dna/index.ts'
import { ListPage } from './lists/ListPage.tsx'
import { ListsPage } from './lists/ListsPage.tsx'
import { LogPage } from './log/LogPage.tsx'
import { Refusal, said } from './parts.tsx'
import { go, useRoute } from './route.ts'
import { SearchPage } from './search/SearchPage.tsx'
import { StorePage } from './store/StorePage.tsx'
import { NoView, ViewsPage } from './views/ViewsPage.tsx'
import { Welcome } from './Welcome.tsx'

const PAGES = [
	['', 'Search'],
	['lists', 'Lists'],
	['views', 'Views'],
	['log', 'Log'],
	['store', 'Store'],
] as const

/**
 * The heading of the page that is drawn. It names the page in the title. After a move to another page, the keyboard
 * goes to it once its heading is there, and not while the old page still stands.
 */
function usePageHeading(where: string, main: RefObject<HTMLElement | null>) {
	const [heading, setHeading] = useState('')
	const at = useRef(where)
	const waiting = useRef(false)
	useEffect(() => {
		if (at.current !== where) {
			at.current = where
			waiting.current = true
		}
		const drawn = () => {
			const text = document.querySelector('main h1')?.textContent
			if (!text) return
			setHeading(text)
			document.title = `${text} - DNA`
			if (!waiting.current) return
			waiting.current = false
			if (document.activeElement?.id !== 'search') main.current?.focus()
		}
		const watch = new MutationObserver(drawn)
		watch.observe(document.body, { childList: true, subtree: true, characterData: true })
		drawn()
		return () => watch.disconnect()
	})
	return heading
}

const unique = (refs: Ref[]) => [...new Map(refs.map((r) => [r.id, r])).values()]

export function App() {
	const route = useRoute()
	const { data: views, error } = useDna(() => viewList(), [])
	const [byChoice, setBy] = useState(remembered('by'))
	// The views used in this browser, the last one first.
	const [recent, setRecent] = useState(() => remembered('views')?.split('\n') ?? [])
	const [theme, setTheme] = useState(remembered('theme') ?? 'auto')
	const [news, setNews] = useState<{ text: string; refused: boolean; unknown?: boolean }>({ text: '', refused: false })
	const main = useRef<HTMLElement>(null)

	// Who can be chosen: everyone who made a view or whom some view includes.
	const people = unique(views?.flatMap((v) => [v.madeBy, ...v.includes]) ?? [])
	const by =
		people.find((p) => p.id === byChoice) ??
		views?.flatMap((v) => v.excluded).find((e) => e.who.id === byChoice)?.who ??
		people[0]
	const actors = by ? unique([...people, by]) : people
	const viewsOf = (who: string) =>
		views?.filter((v) => v.madeBy.id === who || v.includes.some((p) => p.id === who)) ?? []
	const theirs = by ? viewsOf(by.id) : []
	/** The one of these used last in this browser, else the first by name. */
	const lastUsed = (seen: typeof theirs) =>
		recent.map((name) => seen.find((v) => v.name === name)).find((v) => v !== undefined) ??
		[...seen].sort((a, b) => a.name.localeCompare(b.name))[0]
	const view = lastUsed(theirs)
	const inView = !!view?.includes.some((p) => p.id === by?.id)

	const chooseView = useCallback((name: string) => {
		setRecent((before) => {
			const next = [name, ...before.filter((n) => n !== name)]
			remember('views', next.join('\n'))
			return next
		})
	}, [])
	useEffect(() => {
		if (view && recent[0] !== view.name) chooseView(view.name)
	})
	const chooseBy = (who: string) => {
		setBy(who)
		remember('by', who)
		setNews({ text: '', refused: false })
		const next = viewsOf(who)
		if (!view || next.some((v) => v.name === view.name)) return
		const to = lastUsed(next)
		const name = actors.find((p) => p.id === who)?.name
		if (to) setNews({ text: `${name} does not see ${view.name}. The view is now ${to.name}.`, refused: false })
	}

	// Says so when the view in use is one they no longer see.
	const inUse = useRef({ by: by?.id, view: view?.name })
	useEffect(() => {
		const before = inUse.current
		inUse.current = { by: by?.id, view: view?.name }
		if (before.by !== by?.id || !before.view || !view || theirs.some((v) => v.name === before.view)) return
		setNews({ text: `You no longer see ${before.view}. The view is now ${view.name}.`, refused: false })
	})

	useEffect(() => {
		document.documentElement.dataset.theme = theme
	}, [theme])

	const where = `${route.page}/${route.id ?? ''}`
	const heading = usePageHeading(where, main)
	useEffect(() => {
		if (where) setNews({ text: '', refused: false })
	}, [where])

	useEffect(() => {
		const slash = (e: KeyboardEvent) => {
			const typing = (e.target as HTMLElement).closest('input, textarea, select, dialog')
			if (e.key !== '/' || typing) return
			e.preventDefault()
			document.getElementById('search')?.focus()
		}
		addEventListener('keydown', slash)
		return () => removeEventListener('keydown', slash)
	}, [])

	const run = useCallback<AppState['run']>(async (change, done) => {
		try {
			await change()
			setNews({ text: typeof done === 'string' ? done : done(), refused: false })
			return true
		} catch (error) {
			setNews({ text: said(error), refused: true, unknown: !(error instanceof Refused) })
			return false
		}
	}, [])

	const viewName = view?.name ?? ''
	const byId = by?.id
	const app = useMemo<AppState | undefined>(
		() =>
			byId
				? {
						acting: { by: byId, view: viewName },
						reading: { view: viewName },
						run,
					}
				: undefined,
		[viewName, byId, run],
	)

	if (error) return <Refusal error={error} />
	if (!views) return null
	if (!app || !by) return <Welcome />

	const page = () => {
		if (!view) return <NoView />
		if (route.page === 'd' && route.id) return <DatumPage key={route.id} id={route.id} />
		if (route.page === 'lists') return route.id ? <ListPage key={route.id} id={route.id} /> : <ListsPage />
		if (route.page === 'views') return <ViewsPage />
		if (route.page === 'log') return <LogPage datum={route.query.get('datum') ?? undefined} />
		if (route.page === 'store') return <StorePage />
		return <SearchPage words={route.query.get('q') ?? ''} />
	}

	return (
		<AppContext.Provider value={app}>
			<button type="button" className="skip" onClick={() => main.current?.focus()}>
				Skip to the page
			</button>
			<header>
				<nav aria-label="Pages">
					<a href="#/" className="brand">
						DNA
					</a>
					{PAGES.map(([name, label]) => (
						<a key={name} href={`#/${name}`} aria-current={route.page === name ? 'page' : undefined}>
							{label}
						</a>
					))}
				</nav>
				<SearchBox words={route.page === '' ? (route.query.get('q') ?? '') : ''} onPage={route.page === ''} />
				<div className="who">
					<label>
						Acting as
						<select value={by.id} onChange={(e) => chooseBy(e.target.value)}>
							{actors.map((p) => (
								<option key={p.id} value={p.id}>
									{p.name}
								</option>
							))}
						</select>
					</label>
					<label>
						View
						<select value={viewName} disabled={!view} onChange={(e) => chooseView(e.target.value)}>
							{!view && <option value="">None yet</option>}
							{theirs.map((v) => (
								<option key={v.name}>{v.name}</option>
							))}
						</select>
					</label>
					<details className="more">
						<summary>More</summary>
						<div>
							<label>
								Colours
								<select
									value={theme}
									onChange={(e) => {
										setTheme(e.target.value)
										remember('theme', e.target.value)
									}}
								>
									<option value="auto">As the computer</option>
									<option value="light">Light</option>
									<option value="dark">Dark</option>
								</select>
							</label>
						</div>
					</details>
				</div>
			</header>
			{view && !inView && (
				<p className="notice">
					Only somebody {view.name} includes can change it. You can read it, and record nothing in it.
				</p>
			)}
			<main ref={main} tabIndex={-1}>
				{page()}
			</main>
			<p className={news.refused ? 'news refusal' : 'news'} role="status">
				{news.text}{' '}
				{news.unknown && (
					<button
						type="button"
						onClick={() => {
							setNews({ text: '', refused: false })
							lookAgain()
						}}
					>
						Look
					</button>
				)}
			</p>
			<p className="unseen" aria-live="polite" data-testid="page">
				{heading}
			</p>
		</AppContext.Provider>
	)
}

/** One search box, on every page. Typing in it opens the search. */
function SearchBox({ words, onPage }: { words: string; onPage: boolean }) {
	const [text, setText] = useState(words)
	const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
	// The address is the truth when somebody followed a link or went back.
	const sent = useRef(words)
	useEffect(() => {
		if (words !== sent.current) {
			sent.current = words
			setText(words)
		}
	}, [words])
	const search = (value: string) => {
		clearTimeout(timer.current)
		sent.current = value
		go(value ? `#/?q=${encodeURIComponent(value)}` : '#/', onPage)
	}
	return (
		<search>
			<form
				onSubmit={(e) => {
					e.preventDefault()
					search(text)
				}}
			>
				<input
					id="search"
					type="search"
					aria-label="Search everything"
					placeholder="Search"
					value={text}
					onChange={(e) => {
						const value = e.target.value
						setText(value)
						clearTimeout(timer.current)
						timer.current = setTimeout(() => search(value), 150)
					}}
				/>
			</form>
		</search>
	)
}
