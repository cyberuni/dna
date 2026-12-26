import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { AppContext, type AppState, remember, remembered, useDna } from './app.ts'
import { DatumPage } from './datum/DatumPage.tsx'
import { viewList } from './dna/index.ts'
import { ListPage } from './lists/ListPage.tsx'
import { ListsPage } from './lists/ListsPage.tsx'
import { LogPage } from './log/LogPage.tsx'
import { go, useRoute } from './route.ts'
import { SearchPage } from './search/SearchPage.tsx'
import { StorePage } from './store/StorePage.tsx'
import { ViewsPage } from './views/ViewsPage.tsx'
import { Welcome } from './Welcome.tsx'

const PAGES = [
	['', 'Search'],
	['lists', 'Lists'],
	['views', 'Views'],
	['log', 'Log'],
	['store', 'Store'],
] as const

export function App() {
	const route = useRoute()
	const { data: views } = useDna(viewList, [])
	const [viewChoice, setView] = useState(remembered('view') ?? 'main')
	const [byChoice, setBy] = useState(remembered('by'))
	const [only, setOnly] = useState<string>()
	const [all, setAll] = useState(false)
	const [theme, setTheme] = useState(remembered('theme') ?? 'auto')
	const [buttons, setButtons] = useState<AppState['buttons']>(remembered('buttons') === 'quiet' ? 'quiet' : 'always')
	const [news, setNews] = useState<{ text: string; refused: boolean }>({ text: '', refused: false })
	const main = useRef<HTMLElement>(null)

	const view = views?.find((v) => v.name === viewChoice) ?? views?.[0]
	const by = view?.includes.find((p) => p.id === byChoice) ?? view?.includes[0]

	useEffect(() => {
		document.documentElement.dataset.theme = theme
	}, [theme])

	// On a new page, what a reader hears and where Tab goes start at its top.
	const where = `${route.page}/${route.id ?? ''}`
	const before = useRef(where)
	useEffect(() => {
		if (before.current === where) return
		before.current = where
		setNews({ text: '', refused: false })
		if (document.activeElement?.id !== 'search') main.current?.focus()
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
			setNews({ text: (error as Error).message, refused: true })
			return false
		}
	}, [])

	const app = useMemo<AppState | undefined>(
		() =>
			view && by
				? {
						acting: { by: by.id, view: view.name },
						reading: { view: view.name, only: all ? undefined : only, all },
						buttons,
						run,
					}
				: undefined,
		[view, by, only, all, buttons, run],
	)

	if (!views) return null
	if (!app || !view || !by) return <Welcome />

	const page = () => {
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
						<select
							value={by.id}
							onChange={(e) => {
								setBy(e.target.value)
								remember('by', e.target.value)
							}}
						>
							{view.includes.map((p) => (
								<option key={p.id} value={p.id}>
									{p.name}
								</option>
							))}
						</select>
					</label>
					<label>
						View
						<select
							value={view.name}
							onChange={(e) => {
								setView(e.target.value)
								remember('view', e.target.value)
							}}
						>
							{views.map((v) => (
								<option key={v.name}>{v.name}</option>
							))}
						</select>
					</label>
					<details className="more">
						<summary>More</summary>
						<div>
							<label>
								Read what was recorded by
								<select
									value={all ? '*' : (only ?? '')}
									onChange={(e) => {
										setAll(e.target.value === '*')
										setOnly(e.target.value === '*' ? undefined : e.target.value || undefined)
									}}
								>
									<option value="">Those the view includes</option>
									<option value="*">Anyone</option>
									{view.includes.map((p) => (
										<option key={p.id} value={p.id}>
											Only {p.name}
										</option>
									))}
								</select>
							</label>
							<label>
								Buttons of a row
								<select
									value={buttons}
									onChange={(e) => {
										const next = e.target.value as AppState['buttons']
										setButtons(next)
										remember('buttons', next)
									}}
								>
									<option value="always">Always shown</option>
									<option value="quiet">Shown on the row in use</option>
								</select>
							</label>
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
			{(only || all) && (
				<p className="notice">
					Reading{' '}
					{all ? 'what anyone recorded' : `only what ${view.includes.find((p) => p.id === only)?.name} recorded`}.{' '}
					<button
						type="button"
						onClick={() => {
							setAll(false)
							setOnly(undefined)
						}}
					>
						Read the view again
					</button>
				</p>
			)}
			<main ref={main} tabIndex={-1}>
				{page()}
			</main>
			<p className={news.refused ? 'news refusal' : 'news'} role="status">
				{news.text}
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
					placeholder="Search: nurse, job=nurse"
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
