// The dashboard in a real browser, against its criteria. Run it with `node --test tests/browse/dashboard.test.mjs` after `cargo build`.

import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { after, before, test } from 'node:test'
import { launch } from './browser.mjs'
import { store, story } from './story.mjs'

let browser
const stores = []
before(async () => (browser = await launch()))
after(async () => {
	for (const one of stores) one.remove()
	await browser?.close()
})

/** A page on a store of its own. */
async function opened(at, fill = story) {
	const dna = store()
	stores.push(dna)
	const told = fill(dna)
	const page = await browser.page()
	await page.size(1000, 800)
	await page.go(dna.open(...(at ? [`#${dna.inView(at(told))}`] : [])))
	const { port } = dna.door()
	const go = (to) => page.run(`void (location.hash = ${JSON.stringify(to)})`)
	const visit = (to) => go(dna.inView(to))
	return { dna, told, page, go, visit, origin: `http://127.0.0.1:${port}` }
}
const datum = (id, query = '') => `/datum/${id}${query}`
const main = 'document.getElementById("main").innerText'
const has = (words) => `${main}.includes(${JSON.stringify(words)})`

test('it opens without a key in sight, once, and asks nobody else (R600 to R605)', async () => {
	const { dna, page, origin } = await opened()
	await page.sees('erasure')
	assert.equal(await page.run('location.href'), `${origin}/#/changes`.replace('#/changes', ''))
	const { key } = dna.door()
	assert.ok(!page.requests.some((one) => one.includes(key)))
	assert.ok(
		page.requests.every((one) => one.startsWith(origin)),
		page.requests.join('\n'),
	)
	assert.equal(await page.run('document.cookie'), '', 'a script cannot read the session')
	const address = dna.open()
	await page.go(address)
	await page.sees('erasure')
	await page.go('about:blank')
	await page.go(address)
	await page.sees('This page is not open')
	assert.ok(!(await page.run('document.body.innerText')).includes('Release plan'))
	assert.deepEqual(
		page.errors.filter((one) => !one.includes('403')),
		[],
	)
})

test('it wears the same icon as the site', async () => {
	const { page } = await opened()
	await page.until(`document.querySelector('.brand img').naturalWidth > 0`)
	const worn = await page.run(`fetch('/icon.svg').then((one) => one.text())`)
	assert.equal(worn, readFileSync(new URL('../../../../apps/web/public/favicon.svg', import.meta.url), 'utf8'))
	assert.deepEqual(page.errors, [])
})

test('a datum is shown whole, and everything on it leads on (R608 to R617, R664)', async () => {
	const { told, page, visit } = await opened(({ eve }) => datum(eve))
	// Each part of the page is asked for on its own, and comes when it is ready.
	for (const words of [
		'disagreement',
		'Eve',
		told.eve,
		'no content',
		'30',
		'31',
		'ann',
		'bot',
		'Rome',
		'Oslo',
		'corrected',
	])
		await page.until(has(words))
	await page.click('home')
	await page.until(`location.hash.includes(${JSON.stringify(encodeURIComponent(told.home.split('/')[1]))})`)
	await visit(datum(told.secret))
	await page.until(has('erased'))
	await visit(datum(told.empty))
	await page.until(has('empty text'))
	await visit(datum('dna:subject'))
	await page.until(has('part of the starting vocabulary'))
})

test('a fact that was removed is shown as removed, not as corrected (R612)', async () => {
	const { page } = await opened(
		({ thing }) => datum(thing),
		({ ask, run }) => {
			const { by } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			const made = ask({
				do: 'capture',
				by,
				datums: [
					{ key: 'thing', content: 'thing' },
					{ key: 'pet', content: 'pet' },
					{ content: 'cat', connects: { subject: '#thing', field: '#pet' } },
				],
			}).keys
			run('fact', 'remove', made.thing, made.pet, '--by', by, '--view', 'x')
			return made
		},
	)
	await page.until(has('removed'))
	const shown = await page.run(main)
	assert.ok(shown.includes('cat'), shown)
	assert.ok(!shown.includes('corrected'), shown)
	assert.ok(shown.includes('No fact holds for it'), shown)
	assert.match(shown, /removed by me/)
})

test('several values with no rule are shown with who said each, and not as a disagreement', async () => {
	const { page } = await opened(
		({ shop }) => datum(shop),
		({ ask }) => {
			const { by } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			const [you] = ask({ do: 'capture', by, datums: [{ content: 'you' }] }).ids
			const made = ask({
				do: 'capture',
				by,
				datums: [
					{ key: 'shop', content: 'shop' },
					{ content: 'tea', connects: { subject: '#shop', field: 'dna:name' } },
				],
			}).keys
			ask({
				do: 'capture',
				by: you,
				datums: [{ content: 'coffee', connects: { subject: made.shop, field: 'dna:name' } }],
			})
			return made
		},
	)
	// The heading has both names before the facts are read.
	await page.until(`${has('coffee')} && !${has('Reading what holds for it')}`)
	const shown = await page.run(main)
	assert.ok(shown.includes('tea') && shown.includes('you'), shown)
	assert.ok(!shown.includes('disagreement'), shown)
})

test('what an answer is unsure of is said beside its field, each in its own words (R615)', async () => {
	const { told, page, visit } = await opened(
		({ shop }) => datum(shop),
		({ ask }) => {
			const { by, view } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			const rule = (field, rule) => ({ connects: { view, reads: field, by_rule: `dna:${rule}` } })
			const about = (field, content, more) => ({ content, connects: { subject: '#shop', field, ...more } })
			const told = ask({
				do: 'capture',
				by,
				datums: [
					...['shop', 'order', 'stock', 'weight', 'owner', 'colour', 'place', 'tale'].map((key) => ({
						key,
						content: key,
					})),
					rule('#stock', 'sum'),
					rule('#weight', 'sum'),
					rule('#colour', 'sum'),
					rule('#colour', 'every'),
					{ ...about('#stock', 5, { because: '#order' }), key: 'bought' },
					about('#stock', 2),
					{ ...about('#weight', 'heavy'), key: 'heavy' },
					{ ...about('#owner', 'Ann', { because: '#order' }), key: 'ann' },
					about('#colour', 'red'),
					{ ...about('#place', 'Oslo', { starts_at: '#tale' }), key: 'nowhere' },
				],
			}).keys
			ask({ do: 'capture', by, datums: [{ connects: { withdraws: told.order } }] })
			return told
		},
	)
	await page.until(has('the sum'))
	const shown = await page.run(main)
	for (const words of [
		'7 the sum',
		'no total',
		'these are no numbers',
		'unplaced',
		'not on the timeline',
		'rule not usable',
	])
		assert.ok(shown.includes(words), `${words}\n${shown}`)
	assert.equal(shown.split('in doubt').length - 1, 2, 'the total and the owner')
	for (const cause of [told.bought, told.heavy, told.nowhere]) {
		await visit(datum(told.shop))
		await page.until(has('the sum'))
		await page.run(
			`[...document.querySelectorAll('main a')].find((one) => one.hash.includes(${JSON.stringify(encodeURIComponent(cause.split('/')[1]))})).click()`,
		)
		await page.until(`location.hash.includes(${JSON.stringify(encodeURIComponent(cause.split('/')[1]))})`)
	}
	assert.deepEqual(page.errors, [])
})

test('a page names the views that include a thing, and who took it out (R1315)', async () => {
	const { told, page, visit } = await opened(
		({ shop }) => datum(shop),
		({ ask }) => {
			const { by, view } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			const side = ask({ do: 'new-view', name: 'side', by, view: 'x', part_of: 'x' }).view
			const { shop, list, other } = ask({
				do: 'capture',
				by,
				view: 'x',
				datums: [
					{ key: 'shop', content: 'shop' },
					{ key: 'other', content: 'other' },
					{ key: 'list', content: 'list' },
					{ content: 1, connects: { member: '#shop', set: '#list' } },
				],
			}).keys
			ask({ do: 'change-view', view: 'side', by, include: [shop, list] })
			ask({ do: 'change-view', view: 'x', by, include: [shop], exclude: [other] })
			return { shop, list, other, side, view, by }
		},
	)
	const links = `[...document.querySelectorAll('main p')].filter((one) => one.textContent.startsWith('Included in'))
		.flatMap((one) => [...one.querySelectorAll('a')].map((link) => link.title))`
	await page.until(has('Included in'))
	assert.deepEqual(await page.run(links), [told.view, told.side])
	// Each is a way to the page of that view, which tells it too.
	await page.run(`document.querySelector('main a[title="${told.side}"]').click()`)
	await page.until(`document.querySelector('h1')?.textContent === 'side' && ${has('Included in')}`)
	assert.deepEqual(await page.run(links), [told.view])
	await visit(`/thread/${told.list.split('/').map(encodeURIComponent).join('/')}?view=x`)
	await page.until(has('Included in'))
	assert.deepEqual(await page.run(links), [told.side])
	await visit(datum(told.other))
	await page.until(has('taken out of this view'))
	const out = await page.run(main)
	assert.ok(out.includes('taken out of this view by me'), out)
	assert.deepEqual(page.errors, [])
})

test('an alias and an identity lead to a datum, and a wrong one is told apart (R608, R622)', async () => {
	const { told, page } = await opened(() => '/changes')
	const find = async (words) => {
		await page.run('document.getElementById("find-text").value = ""')
		await page.type('#find-text', words)
		await page.press('Enter')
	}
	await page.sees('erasure')
	await find('people/eve')
	await page.until(has('disagreement'))
	await find('nobody/here')
	await page.until(has('Nothing has the alias “nobody/here”'))
	await find(told.eve.replace(/\d+$/, '99999'))
	await page.until(has('does not exist'))
	await find(told.first)
	await page.until(has(told.first))
})

/** Lets the answer to each request that holds these words come late. */
const late = (page, words, by) => page.run(slowed(words, by))
const slowed = (words, by) =>
	`void (window.fetch = ((ask) => async (to, how) => {
		const answer = await ask(to, how)
		if (how?.body?.includes(${JSON.stringify(words)})) await new Promise((soon) => setTimeout(soon, ${by}))
		return answer
	})(window.fetch))`
/** The browser tells of each answer that is a refusal, such as that nothing has this alias. */
const isNoRefusal = (one) => !one.includes('the server responded with a status of 4')
const find = async (page, words) => {
	await page.run('document.getElementById("find-text").value = ""')
	await page.type('#find-text', words)
}

test('what a person types is not lost while a page is still read (R608, R659)', async () => {
	const { told, page, visit } = await opened()
	await page.sees('erasure')
	await late(page, '"role":"subject"', 700)
	await visit(datum(told.eve))
	await page.until(has('disagreement'))
	assert.ok(!(await page.run(has('Oslo'))), 'the page is still being read')
	await find(page, 'nobody/here')
	await page.until(has('Oslo'))
	// A page that took long to read rests as long again before it is done.
	await new Promise((soon) => setTimeout(soon, 1500))
	await page.press('Enter')
	await page.until(has('Nothing has the alias “nobody/here”'))
	assert.deepEqual(page.errors.filter(isNoRefusal), [])
})

test('the last thing that a person looked for is the one that is shown (R608, R622)', async () => {
	const { told, page, visit } = await opened(() => '/changes')
	await page.sees('erasure')
	await late(page, 'people/eve', 700)
	await find(page, 'people/eve')
	await page.press('Enter')
	await find(page, 'nobody/here')
	await page.press('Enter')
	await page.until(has('Nothing has the alias “nobody/here”'))
	await new Promise((soon) => setTimeout(soon, 1000))
	assert.ok(await page.run(has('Nothing has the alias “nobody/here”')), 'an older answer is not shown over it')
	// A page that was opened since is not left for it either.
	await find(page, 'people/eve')
	await page.press('Enter')
	await visit(datum(told.first))
	await new Promise((soon) => setTimeout(soon, 1000))
	assert.ok((await page.run('location.hash')).includes(told.first))
	// What is typed while the answer comes stays, and so does the keyboard.
	await find(page, 'people/eve')
	await page.press('Enter')
	await find(page, 'nobody')
	await page.until(has('disagreement'))
	await page.type('#find-text', '/here')
	assert.equal(
		await page.run('document.activeElement.id + " " + document.activeElement.value'),
		'find-text nobody/here',
	)
	// A link to the page that the address names already leads there from what was found.
	await find(page, 'nobody/here')
	await page.press('Enter')
	await page.until(has('Nothing has the alias'))
	await visit('/changes')
	await page.until(has('Release plan'))
	await find(page, 'nobody/here')
	await page.press('Enter')
	await page.until(has('Nothing has the alias'))
	await page.click('Changes')
	await page.until(has('Release plan'))
	await find(page, 'people/eve')
	await page.press('Enter')
	await page.click('Changes')
	await new Promise((soon) => setTimeout(soon, 1000))
	assert.ok(await page.run(has('Release plan')), 'an older search does not leave the page')
	// The keyboard is not lost with a link that goes.
	await late(page, 'nobody/here', 300)
	await find(page, 'nobody/here')
	await page.press('Enter')
	await page.run('document.querySelector("main a").focus()')
	await page.until(has('Nothing has the alias'))
	assert.equal(await page.run('document.activeElement.id'), 'main', 'R659')
	await find(page, 'people/eve')
	await page.press('Enter')
	await page.until(has('disagreement'))
	// To look for what is shown already leaves a page that still follows what is recorded.
	await find(page, 'people/eve')
	await page.press('Enter')
	await new Promise((soon) => setTimeout(soon, 1000))
	assert.equal(await page.run('document.activeElement.id'), 'main', 'the keyboard is at what was found')
	assert.deepEqual(page.errors.filter(isNoRefusal), [])
})

test('a page that is drawn again, or slow to begin, takes nothing from the person (R608, R659)', async () => {
	const { told, page, visit } = await opened(({ eve }) => datum(eve))
	await page.until(has('disagreement'))
	await page.run('document.getElementById("set-view").focus()')
	await visit(datum(told.first))
	await page.run('document.getElementById("set-view").focus()')
	await page.until(has('Shall we ship?'))
	assert.equal(await page.run('document.activeElement.id'), 'set-view', 'the settings keep the keyboard')
	await visit('/changes')
	await page.until(has('Release plan'))
	await new Promise((soon) => setTimeout(soon, 300))
	await page.run('void (document.querySelector("main h1").dataset.typed = "here")')
	await page.click('Changes')
	await new Promise((soon) => setTimeout(soon, 300))
	assert.ok(await page.run('Boolean(document.querySelector("main h1").dataset.typed)'), 'a page that is there stays')
	// The first answers come late, and the person was quicker.
	await page.tell('Page.addScriptToEvaluateOnNewDocument', { source: slowed('"about"', 1000) })
	await page.tell('Page.reload')
	await page.until('performance.now() < 900 && Boolean(document.getElementById("theme").textContent)')
	await find(page, 'nobody/here')
	await page.press('Enter')
	await page.until(has('Nothing has the alias'))
	await new Promise((soon) => setTimeout(soon, 500))
	assert.ok(await page.run(has('Nothing has the alias')))
	assert.deepEqual(page.errors.filter(isNoRefusal), [])
})

test('nothing that the store holds runs (R618)', async () => {
	const { page, told, visit } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('<b>today</b><img src=x'))
	await visit('/changes')
	await page.until(has('<b>today</b><img src=x'))
	await visit(datum(told.second))
	await page.until(has('<b>today</b><img src=x'))
	assert.equal(await page.run('typeof window.hurt'), 'undefined')
	assert.equal(await page.run('document.querySelectorAll("main img, main b").length'), 0)
	assert.deepEqual(page.errors, [])
})

test('a long text is shown in part until the person asks (R619)', async () => {
	const { page } = await opened(
		({ long }) => datum(long),
		({ ask }) => {
			const { by } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			return ask({ do: 'capture', by, datums: [{ key: 'long', content: `${'a'.repeat(10_000)}the end` }] }).keys
		},
	)
	await page.until(has('This is not the whole text'))
	assert.ok(!(await page.run(has('the end'))))
	await page.click('This is not the whole text. Show all 10,007 characters')
	await page.until(has('the end'))
})

test('settings are in the address, mark what they change, and lead back (R623 to R631)', async () => {
	const { dna, told, page } = await opened(({ eve }) => datum(eve))
	await page.until(has('Rome'))
	const bar = await page.run('document.getElementById("settings").innerText')
	for (const words of [
		'View in use',
		'Recorded by',
		'World time',
		'Scopes',
		'Who counts',
		'everybody, as far as it is in the view',
		'Default: now',
	])
		assert.ok(bar.includes(words), words)
	await page.type('#set-only', told.bot)
	await page.press('Enter')
	await page.until(has('not on this page any more'))
	await page.until(has('changed from the page before'))
	const address = await page.run('location.href')
	assert.ok(address.includes('only='))
	await page.run('history.back()')
	await page.until(`${has('Rome')} && !location.hash.includes('only')`)

	await page.click('when it was recorded')
	await page.sees('This is a page of the past')
	await page.until(`${has('Oslo')} && !${has('Rome')}`)
	await page.click('Back to now')
	await page.until(has('Rome'))

	// The command leads to the same page again.
	await page.go(dna.open(address))
	await page.until(`location.hash.includes('only=') && ${has('31')} && !${has('Rome')}`)
})

test('each recording on a page leads to that moment and to the one before it (R625)', async () => {
	const { told, page, visit } = await opened(({ eve }) => datum(eve))
	await page.until(has('Rome'))
	const recordings = 'document.querySelectorAll("main details.moments").length'
	// What is attached comes after the state, one role at a time.
	await page.until(`${recordings} > 5`)
	const open = (within) =>
		page.run(`(() => {
			for (const one of document.querySelectorAll('details[open]')) one.open = false
			const part = [...document.querySelectorAll('main dd > div, main li')].find((one) => one.innerText.includes(${JSON.stringify(within)}))
			part.querySelector('details.moments').open = true
		})()`)
	// The moment before the edit still holds what it replaced.
	await open('Rome')
	await page.click('before this recording')
	await page.until(`${has('Oslo')} && !${has('Rome')} && ${has('This page then')}`)
	await visit(`/datum/${told.eve}`)
	await page.until(has('Rome'))
	await open('Rome')
	await page.click('as of this recording')
	await page.until(`location.hash.includes('recorded_by') && ${has('Rome')}`)

	await visit(`/thread/${told.thread}`)
	await page.until(`${has('Then run the checks.')} && ${has('This page then')}`)
	await open('Then run the checks.')
	await page.click('before this recording')
	await page.until(`${has('Yes, <b>today</b>')} && !${has('Then run the checks.')}`)
})

test('a thread marks what a changed setting changes (R627)', async () => {
	const { dna, told, page, visit } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Then run the checks.'))
	const before = dna.ask({ do: 'recent', most: 1 }).changes[0].point
	const field = (thing, name) =>
		dna.ask({ do: 'state', thing, field: name, asked: { view: 'chat' } }).state[0].facts[0].id
	const edit = (fact, content) =>
		dna.ask({ do: 'edit', fact, content, meaning: 'recorded_wrongly', by: told.ann, view: 'chat' })
	edit(field(told.first, 'dna:text'), 'Shall we wait?')
	edit(field(told.thread, 'dna:name'), 'Another plan')
	dna.ask({ do: 'post', thread: told.thread, text: 'One more thing.', by: told.ann })
	await page.until(has('One more thing.'))
	await page.until(has('Shall we wait?'))
	assert.ok(!(await page.run(has('page before'))), 'what comes by itself is no change of a setting')

	await visit(`/thread/${told.thread}?recorded_by=${encodeURIComponent(before)}`)
	await page.until(has('Shall we ship?'))
	const inside = (part) => page.run(`document.querySelector(${JSON.stringify(part)}).innerText`)
	assert.match(await inside('main h1'), /Release plan\s+changed from the page before/)
	assert.match(await inside('main li:first-child'), /changed from the page before/)
	assert.doesNotMatch(await inside('main li:nth-child(2)'), /new on this page|changed from the page before/)
	assert.ok(await page.run(has('Not on this page any more: 1 message')))
	await page.click('Go to now')
	await page.until(has('One more thing.'))
	assert.match(await inside('main li:last-child'), /new on this page/)
})

test('a long thread marks only what the setting changed (R627)', async () => {
	const { dna, told, page, visit } = await opened(
		({ thread }) => `/thread/${thread}`,
		({ ask }) => {
			const { by } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			const datums = [{ key: 'thread' }, { key: 'old', content: 'written long ago.' }]
			for (let at = 0; at < 150; at++) {
				datums.push(
					{ key: `m${at}` },
					{ key: `t${at}`, content: `message ${at}.`, connects: { subject: `#m${at}`, field: 'dna:text' } },
					{ content: at, connects: { member: `#m${at}`, set: '#thread' } },
				)
			}
			const { keys, point } = ask({ do: 'capture', by, datums })
			return { ...keys, by, point }
		},
	)
	const { by, thread, point } = told
	dna.ask({ do: 'edit', fact: told.t20, content: 'better.', meaning: 'recorded_wrongly', by, view: 'x' })
	for (let at = 0; at < 9; at++) dna.ask({ do: 'post', thread, text: `later ${at}.`, by })
	// Written before all the others, and added after them.
	dna.ask({ do: 'capture', by, datums: [{ content: 500, connects: { member: told.old, set: thread } }] })
	await page.until(`${has('written long ago.')} && document.querySelectorAll('main li').length === 100`)
	const marked = async (words) => {
		const messages = await page.run("[...document.querySelectorAll('main li')].map((one) => one.innerText)")
		return messages.filter((one) => one.includes(words)).length
	}
	const past = `/thread/${thread}?recorded_by=${encodeURIComponent(point)}`
	const earlier = async (words) => {
		await page.click('Show earlier messages')
		await page.until(has(words))
	}
	await earlier('better.')
	await visit(past)
	await page.until(`${has('message 149.')} && !${has('later 8.')}`)
	assert.ok(await page.run(has('Not on this page any more: 10 messages')))
	assert.equal(await marked('new on this page'), 0)
	await earlier('message 20.')
	assert.equal(await marked('changed from the page before'), 1)
	assert.ok(await page.run(has('Not on this page any more: 10 messages')))
	await page.click('Go to now')
	await page.until(has('later 8.'))
	assert.equal(await marked('new on this page'), 10)
	assert.ok(!(await page.run(has('Not on this page'))))

	await visit(`/thread/${thread}?scopes=${encodeURIComponent(`none,${told.m0}`)}`)
	await page.until(has('In no scope'))
	assert.ok(!(await page.run(has('page before'))), 'the same name, and the same messages')
	await visit(`/thread/${thread}?scopes=${encodeURIComponent(told.m0)}`)
	await page.until(has('Not on this page any more: 100 messages'))
})

test('what a person opened stays open when the page is drawn again, and so does the keyboard (R659)', async () => {
	const { dna, told, page, visit } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Then run the checks.'))
	const at = 'document.activeElement.textContent'
	await page.run('document.querySelector("main h1 a").focus()')
	dna.ask({ do: 'post', thread: told.thread, text: 'One more thing.', by: told.ann })
	await page.until(has('One more thing.'))
	assert.equal(await page.run(at), 'Release plan')
	await visit('/threads')
	await page.until(has('newest message'))
	await page.run(
		'(() => { const one = document.querySelector("main summary"); one.parentElement.open = true; one.focus() })()',
	)
	const other = dna.ask({ do: 'capture', by: told.ann, datums: [{ key: 'thread', content: 'Another thread' }] }).keys
		.thread
	dna.ask({ do: 'post', thread: other, text: 'Hello.', by: told.ann })
	await page.until(has('Another thread'))
	assert.equal(await page.run('document.querySelectorAll("main details[open]").length'), 1)
	assert.equal(await page.run(at), 'This page then')
})

test('a story has a time of its own, and its points are offered in order (R626)', async () => {
	const { page, told } = await opened(({ eve, tale }) => datum(eve, `?scopes=${encodeURIComponent(tale)}`))
	await page.until(has('lost'))
	await page.until('document.querySelector("select#set-at")')
	assert.deepEqual(await page.run('[...document.querySelector("#set-at").options].map((one) => one.text)'), [
		'the last point',
		'chapter 1',
		'chapter 2',
		'chapter 3',
	])
	await page.run(
		`(() => { const one = document.querySelector('#set-at'); one.value = ${JSON.stringify(told.c1)}; one.dispatchEvent(new Event('change')) })()`,
	)
	await page.until(`${main}.split('As subject')[0].includes('whole')`)
})

test('a setting that is refused or not known says so, and shows no answer (R631, R632)', async () => {
	const { page, visit, told } = await opened(({ eve }) => datum(eve, '?at=chapter'))
	await page.until('document.getElementById("wrong-at")?.textContent')
	assert.ok(!(await page.run(has('Rome'))))
	await visit(datum(told.eve, '?recorded_by=1999-01-01'))
	await page.until(`document.getElementById('wrong-recorded_by')?.textContent.includes('not set up yet')`)
	await visit(datum(told.eve, '?colour=red'))
	await page.until(has('knows no setting “colour”'))
	await visit(datum(told.eve, '?voices=every'))
	await page.until(has('“voices” is now “only”'))
	await visit(datum(told.eve, '?at='))
	await page.until(has('“at” has no value'))
})

test('new changes come by themselves, and move nothing for a reader farther down (R634 to R639)', async () => {
	const { dna, told, page } = await opened()
	const add = (content) => dna.ask({ do: 'capture', by: told.ann, datums: [{ content }] })
	await page.sees('erasure')
	add('it came')
	await page.until(`document.querySelector('main li').innerText.includes('it came')`, 2000)
	await page.run('scrollTo(0, 600)')
	const seen = await page.run('document.querySelectorAll("main li")[2].getBoundingClientRect().top')
	add('one')
	add('two')
	await page.sees('Show 2 new changes', 2000)
	assert.ok(
		Math.abs((await page.run('document.querySelectorAll("main li")[2].getBoundingClientRect().top')) - seen) < 60,
	)
	await page.click('Show 2 new changes')
	await page.until(`scrollY === 0 && document.querySelector('main li').innerText.includes('two')`)
	dna.ask({ do: 'capture', by: told.ann, datums: Array.from({ length: 25 }, (_, content) => ({ content })) })
	await page.sees('20 of 25 datums')
})

test('the page of changes gives every change, whatever the address sets (R973)', async () => {
	const { dna, told, page, visit } = await opened()
	await visit(`/changes?recorded_by=${encodeURIComponent(told.first)}&only=${encodeURIComponent(told.bot)}`)
	await page.until(`location.hash.includes('recorded_by') && ${has('erasure')}`)
	dna.ask({ do: 'capture', by: told.ann, datums: [{ content: 'it came later' }] })
	await page.sees('it came later', 2000)
	const all = await page.run('document.body.innerText')
	assert.ok(!all.includes('This is a page of the past'), 'it shows everything, so it is no page of the past')
})

test('one can go back to the first change with none left out (R637)', async () => {
	const { page } = await opened(undefined, ({ ask }) => {
		const { by } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
		for (let at = 0; at < 60; at++) ask({ do: 'capture', by, datums: [{ content: `change ${at}.` }] })
	})
	await page.sees('change 59.')
	await page.click('Show earlier changes')
	await page.sees('This is the first change of the store.')
	const all = await page.run(
		'[...document.querySelectorAll("main li")].map((one) => /change (\\d+)\\./.exec(one.innerText)?.[1])',
	)
	assert.deepEqual(
		all.slice(0, 60),
		Array.from({ length: 60 }, (_, at) => String(59 - at)),
	)
	assert.equal(all.length, 61)
})

test('a page of now follows what is captured, and one of the past does not (R640)', async () => {
	const { dna, told, page } = await opened(({ eve }) => datum(eve))
	await page.until(has('Rome'))
	const { state } = dna.ask({ do: 'state', thing: told.eve, field: told.home, asked: { view: 'chat' } })
	dna.ask({
		do: 'edit',
		fact: state[0].facts[0].id,
		content: 'Lima',
		meaning: 'recorded_wrongly',
		by: told.ann,
		view: 'chat',
	})
	await page.until(has('Lima'), 2000)
	// A fact that begins later is shown when it does, with nothing recorded then.
	const soon = new Date(Date.now() + 2500).toISOString()
	dna.ask({
		do: 'capture',
		by: told.ann,
		datums: [
			{ key: 'job', content: 'job' },
			{ key: 'soon', content: soon },
			{ content: 'cook', connects: { subject: told.eve, field: '#job', starts_at: '#soon' } },
		],
	})
	await page.until(`${main}.split('As subject')[0].includes('cook')`, 6000)
	assert.ok(Date.now() - new Date(soon) < 2500 && Date.now() >= new Date(soon))
})

test('a page of what was recorded by then still follows the present (R640)', async () => {
	const { dna, told, page, visit } = await opened()
	const soon = new Date(Date.now() + 4000).toISOString()
	dna.ask({
		do: 'capture',
		by: told.ann,
		datums: [
			{ key: 'job', content: 'job' },
			{ key: 'soon', content: soon },
			{ content: 'cook', connects: { subject: told.eve, field: '#job', starts_at: '#soon' } },
		],
	})
	const { point } = dna.ask({ do: 'recent', most: 1 }).changes[0]
	await visit(`/datum/${told.eve}?recorded_by=${encodeURIComponent(point)}`)
	const holds = `${main}.split('As subject')[0]`
	await page.until(`${holds}.includes('Rome')`)
	// On a slow machine the page can come after the start, and then there is nothing to wait for.
	const cameFirst = Date.now() < new Date(soon) && !(await page.run(`${holds}.includes('cook')`))
	await page.until(`${holds}.includes('cook')`, 8000)
	assert.ok(Date.now() >= new Date(soon))
	if (cameFirst) assert.ok(Date.now() - new Date(soon) < 2500)
})

test('a person says who they are and posts at the end of a thread (R647 to R653, R658)', async () => {
	const { dna, told, page } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Then run the checks.'))
	await page.type('#say', 'my words')
	await page.click('Post')
	await page.until(has('Say who you are first'))
	dna.ask({ do: 'post', thread: told.thread, text: 'meanwhile', by: told.bot })
	await page.until(has('meanwhile'), 2000)
	assert.equal(await page.run('document.getElementById("say").value'), 'my words')
	await page.run(`(() => { document.getElementById('known').value = ${JSON.stringify(told.ann)} })()`)
	await page.click('This is me')
	await page.run('document.getElementById("direct").click()')
	// Pressed twice before the answer comes.
	await page.run(
		'(() => { const post = document.querySelector(".compose button.main"); post.click(); post.click() })()',
	)
	await page.until(`${has('my words')} && document.getElementById('say').value === ''`)
	const { sets } = dna.ask({ do: 'members', set: told.thread, fields: ['dna:text'], asked: { view: 'chat' } })
	const said = sets[0].members.map((one) => [one.state[0].facts[0].content, one.recording.by, one.types.join()])
	assert.deepEqual(said.slice(-2), [
		['meanwhile', told.bot, ''],
		['my words', told.ann, 'dna:direction'],
	])
	assert.equal(said.length, 5)
	// It is recorded in the view that the page shows, and the other words were in the only one.
	const [chat] = dna.ask({ do: 'views' }).views
	assert.deepEqual(new Set(sets[0].members.map((one) => one.recording.view)), new Set([chat.id]))
	await page.run('location.reload()')
	await page.sees('You are ann')
})

test('a post that cannot be shown, or is not possible, says so first (R654 to R657)', async () => {
	const { dna, told, page, visit } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Then run the checks.'))
	await page.type('#other', 'a stranger')
	await page.click('This is me')
	await page.sees('You are a stranger')
	// What is posted is in the view, so a page of all that the view has shows it, whoever says it (store#R1200).
	assert.ok(!(await page.run(has('will not show the message'))))
	await visit(`/thread/${told.thread}?only=${encodeURIComponent(told.bot)}`)
	await page.until(has('will not show the message'))
	await visit(`/thread/${told.thread}?recorded_by=${encodeURIComponent(told.first)}`)
	await page.until(has('Nothing can be posted or marked on a page of the past'))
	await visit(`/thread/${told.thread}?scopes=none,${encodeURIComponent(told.tale)}`)
	await page.until(has('more than one scope'))
	await visit(`/thread/${told.thread}?scopes=${encodeURIComponent(told.tale)}`)
	await page.until(has('Post a message'))
	await page.type('#say', 'inside')
	await page.click('Post')
	await page.until(`document.getElementById('say')?.value === ''`)
	const { sets } = dna.ask({
		do: 'members',
		set: told.thread,
		fields: ['dna:text'],
		asked: { view: 'chat', only: 'every', scopes: [told.tale] },
	})
	assert.deepEqual(
		sets[0].members.map((one) => one.state[0].facts[0].content),
		['inside'],
	)
})

test('a post whose answer is lost keeps its text and is not sent again (R654, R606)', async () => {
	const { dna, told, page } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Then run the checks.'))
	await page.run(`(() => { document.getElementById('known').value = ${JSON.stringify(told.ann)} })()`)
	await page.click('This is me')
	await page.type('#say', 'is it there')
	dna.stop()
	await page.until('!document.getElementById("connection").hidden', 10_000)
	await page.click('Post')
	await page.until(has('it is not known whether this was kept'))
	assert.equal(await page.run('document.getElementById("say").value'), 'is it there')
	assert.ok(await page.run(has('Then run the checks.')), 'what was shown stays')
	assert.ok((await page.run('document.getElementById("connection").textContent')).includes('dna gui'))
})

test('a long thread opens at its newest hundred, and an edited message says so (R643 to R646)', async () => {
	const { page } = await opened(
		({ thread }) => `/thread/${thread}`,
		({ ask }) => {
			const { by } = ask({ do: 'new-view', name: 'x', by: 'me', include: ['me'] })
			const datums = [{ key: 'thread' }]
			for (let at = 0; at < 130; at++) {
				datums.push(
					{ key: `m${at}` },
					{ key: `t${at}`, content: `message ${at}.`, connects: { subject: `#m${at}`, field: 'dna:text' } },
					{ content: at, connects: { member: `#m${at}`, set: '#thread' } },
				)
			}
			const { keys } = ask({ do: 'capture', by, datums })
			ask({ do: 'edit', fact: keys.t129, content: 'better words', meaning: 'recorded_wrongly', by, view: 'x' })
			return keys
		},
	)
	await page.until(has('better words'))
	const count = 'document.querySelectorAll("main li").length'
	assert.equal(await page.run(count), 100)
	assert.ok(
		await page.run(
			'scrollY > 0 && document.querySelector("main li:last-child").getBoundingClientRect().top < innerHeight',
		),
	)
	assert.ok(await page.run(has('edited, before: the earlier text')))
	await page.click('Show earlier messages')
	await page.until(`${count} === 130`)
	assert.ok(await page.run(has('message 0.')))
})

test('without a view datums are shown as captured, and nothing else is (R633, R641, R665 to R667)', async () => {
	const { dna, page, go } = await opened(undefined, () => {})
	await page.until(has('Nothing has been captured in this store yet.'))
	await go('/threads')
	await page.until(has('A view is needed'))
	const { by: ann } = dna.ask({ do: 'new-view', name: 'one', by: 'ann', include: ['ann'] })
	await go('/changes')
	await page.until(has('capture'))
	// The only view is not taken for the person either.
	await go('/threads')
	await page.until(has('Choose a view'))
	dna.ask({ do: 'new-view', name: 'two', by: ann, include: [ann] })
	await page.run('location.reload()')
	await page.until(has('Choose a view'))
	await page.click('two')
	await page.until(has('There is no thread here'))
})

/** With the Tab key alone every control is reached, and each has a name. */
async function reachesAll(page, controls) {
	await page.run('(() => { scrollTo(0, 0); document.activeElement.blur() })()')
	const reached = new Set()
	for (let at = 0; at < 60; at++) {
		await page.press('Tab')
		const found = await page.run(`(() => {
      const one = document.activeElement
      const place = [...${controls}].indexOf(one)
      return [place, one === document.body || getComputedStyle(one).outlineStyle !== 'none']
    })()`)
		assert.ok(found[1], 'the place of the keyboard can be seen')
		if (found[0] >= 0) reached.add(found[0])
	}
	const all = await page.run(`[...${controls}].flatMap((one, at) => (one.checkVisibility() ? [at] : []))`)
	assert.deepEqual(
		all.filter((one) => !reached.has(one)),
		[],
	)
	const unnamed = `[...${controls}].filter((one) => !(one.textContent.trim() || one.labels?.length || one.getAttribute('aria-label'))).length`
	assert.equal(await page.run(unnamed), 0)
}

test('it can be used by keyboard, in a narrow window, in light and dark (R659 to R663)', async () => {
	const { dna, told, page, visit } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Then run the checks.'))
	const controls = 'document.querySelectorAll("a, button, input, select, textarea")'
	await reachesAll(page, controls)
	await isAnn(page, told)
	dna.ask({ do: 'post', thread: told.thread, text: 'Does it wait?', by: told.bot, awaits: [told.ann] })
	await visit('/inbox')
	await page.until(has('Does it wait?'))
	await reachesAll(page, controls)
	// Each text against what is behind it.
	const contrast = `(() => {
    const read = (colour) => colour.match(/[\\d.]+/g).map(Number)
    const light = (colour) => read(colour).slice(0, 3).map((one) => one / 255).map((one) => (one <= 0.04045 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4)).reduce((sum, one, at) => sum + one * [0.2126, 0.7152, 0.0722][at], 0)
    const behind = (one) => { for (; one; one = one.parentElement) { const back = read(getComputedStyle(one).backgroundColor); if (back[3] !== 0) return getComputedStyle(one).backgroundColor } }
    return [...document.querySelectorAll('body *')].filter((one) => one.checkVisibility() && [...one.childNodes].some((node) => node.nodeType === 3 && node.data.trim())).flatMap((one) => {
      const [a, b] = [light(getComputedStyle(one).color), light(behind(one))]
      const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
      return ratio < 4.5 ? [one.textContent.slice(0, 30) + ' ' + ratio.toFixed(2)] : []
    })
  })()`
	await page.size(320, 700)
	for (const path of [`/thread/${told.thread}`, '/changes', '/threads', '/inbox', datum(told.eve)]) {
		await visit(path)
		await page.until(
			`!document.querySelector('main').innerText.includes('Loading') && document.querySelector('main h1')`,
		)
		await new Promise((soon) => setTimeout(soon, 150))
		assert.ok(await page.run('document.documentElement.scrollWidth <= innerWidth'), `${path} scrolls sideways`)
		for (const look of ['light', 'dark']) {
			await page.run(`document.documentElement.dataset.theme = '${look}'`)
			assert.deepEqual(await page.run(contrast), [], `${path} in ${look}`)
		}
	}
	assert.deepEqual(page.errors, [])
})

const card = (words) =>
	`[...document.querySelectorAll('#main li.card')].find((one) => one.innerText.includes(${JSON.stringify(words)}))`
const press = (page, words, button) =>
	page.run(
		`[...${card(words)}.querySelectorAll('button')].find((one) => one.textContent === ${JSON.stringify(button)}).click()`,
	)
const DEALT = 'Dealt with, no answer needed'
const isAnn = async (page, { ann }) => {
	await page.until('document.getElementById("known")')
	await page.run(`(() => { document.getElementById('known').value = ${JSON.stringify(ann)} })()`)
	await page.click('This is me')
}
const chat = { view: 'chat' }

test('the inbox shows what waits for a person first, and what they answer or deal with leaves it (R668 to R672, R676)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	const { ann, bot, thread } = told
	const post = (text, more) => dna.ask({ do: 'post', thread, text, by: bot, ...more }).message
	const first = post('May I delete the old build?', { awaits: [ann, bot] })
	const second = post('Which port?', { awaits: [ann] })
	post('Only the bot is asked', { awaits: [bot] })
	const none = dna.ask({
		do: 'capture',
		by: bot,
		datums: [
			{ key: 'it' },
			{ content: 'Said in no thread', connects: { subject: '#it', field: 'dna:text' } },
			{ connects: { subject: '#it', field: 'dna:awaits', value: ann } },
		],
	}).keys.it
	await page.until(has('Say who you are to see what waits for you'))
	assert.ok(!(await page.run(main)).includes('Nothing waits'))
	await isAnn(page, told)
	await page.until(has('Said in no thread'))
	const shown = await page.run(main)
	const at = ['May I delete', 'Which port?', 'Said in no thread', 'Not read yet'].map((one) => shown.indexOf(one))
	assert.deepEqual(
		at,
		at.toSorted((one, other) => one - other),
	)
	assert.ok(at[0] > 0 && !shown.includes('Only the bot is asked'))

	// What is typed stays while something new comes.
	await page.type(`[id="answer-${second}"]`, '5432')
	// The answer of somebody else leaves the message waiting for Ann.
	post('Try 80', { answers: second })
	post('And which host?', { awaits: [ann] })
	await page.until(has('And which host?'), 3000)
	assert.ok((await page.run(main)).includes('Which port?'))
	assert.equal(await page.run(`document.getElementById('answer-${second}').value`), '5432')
	await press(page, 'Which port?', 'Answer')
	await page.until(`!${has('Which port?')}`)
	const { sets } = dna.ask({
		do: 'members',
		set: thread,
		fields: ['dna:text'],
		part: { from: 'last', most: 1 },
		asked: chat,
	})
	const [message] = sets[0].members
	assert.deepEqual(
		[message.state[0].facts[0].content, message.recording.by, message.connects.answers],
		['5432', ann, [second]],
	)

	await press(page, 'May I delete', DEALT)
	await page.until(`!${has('May I delete')}`)
	const waits = dna.ask({
		do: 'connecting',
		connects: [
			{ role: 'subject', to: first },
			{ role: 'field', to: 'dna:awaits' },
		],
		without: [{ role: 'subject', connects: [{ role: 'field', to: 'dna:dealt_with' }] }],
		asked: chat,
	})
	assert.deepEqual(
		waits.answers[0].datums.flatMap((one) => one.connects.value),
		[bot],
		'it still waits for the bot',
	)

	const both = post('Tea or coffee?', { awaits: [ann, bot] })
	await page.until(has('Tea or coffee?'), 3000)
	await page.type(`[id="answer-${both}"]`, 'tea')
	await press(page, 'Tea or coffee?', 'Answer')
	await page.until(`!${has('Tea or coffee?')}`)
	const left = dna.ask({
		do: 'connecting',
		connects: [
			{ role: 'subject', to: both },
			{ role: 'field', to: 'dna:awaits' },
		],
		without: [{ role: 'answers', step: 'subject', author: 'value' }],
		asked: chat,
	})
	assert.deepEqual(
		left.answers[0].datums.flatMap((one) => one.connects.value),
		[bot],
		'it still waits for the bot (R671)',
	)

	await page.type(`[id="answer-${none}"]`, 'heard')
	await press(page, 'Said in no thread', 'Answer')
	await page.until(`!${has('Said in no thread')}`)
	const { answers } = dna.ask({ do: 'connecting', connects: [{ role: 'answers', to: none }], asked: chat })
	assert.equal(answers[0].datums.length, 1)
	assert.deepEqual(page.errors, [])
})

test('what a person does on a page is recorded in the view that it shows (R1257)', async () => {
	const { dna, told, page, visit } = await opened(
		() => '/inbox?view=chat',
		(own) => {
			const made = story(own)
			own.ask({ do: 'new-view', name: 'other', by: made.ann, include: [made.ann], view: 'chat' })
			own.ask({ do: 'change-view', view: 'chat', by: made.ann, include: ['other'] })
			return made
		},
	)
	const { ann, bot, thread } = told
	const post = (text, more) => dna.ask({ do: 'post', thread, text, by: bot, view: 'other', ...more }).message
	const first = post('Which port?', { awaits: [ann] })
	post('May I?', { awaits: [ann] })
	const { views } = dna.ask({ do: 'views' })
	const { id } = views.find((one) => one.name === 'chat')
	let { point } = dna.ask({ do: 'changes', after: 'now' })
	/** Where everything since the last look was recorded. */
	const since = () => {
		const told = dna.ask({ do: 'changes', after: point })
		point = told.point
		return told.changes.map((one) => one.recording.view)
	}
	await isAnn(page, told)
	await page.until(has('Which port?'))
	await page.type(`[id="answer-${first}"]`, '5432')
	await press(page, 'Which port?', 'Answer')
	await page.until(`!${has('Which port?')}`)
	assert.deepEqual(since(), [id], 'an answer')
	await press(page, 'May I?', DEALT)
	await page.until(`!${has('May I?')}`)
	assert.deepEqual(since(), [id], 'dealt_with')
	await page.click('Mark as read')
	await page.until(has('you have read everything here'))
	assert.deepEqual(since(), [id], 'read to here')
	await visit(`/thread/${thread}?view=chat`)
	await page.until('document.getElementById("say")')
	await page.type('#say', 'my words')
	await page.run('document.querySelector(".compose button.main").click()')
	await page.until(`${has('my words')} && document.getElementById('say').value === ''`)
	assert.deepEqual(since(), [id], 'a post')
	assert.deepEqual(page.errors, [])
})

test('a message that later waits for one more person still waits for the first (K36, R668, R669, R672)', async () => {
	const { dna, told, page, visit } = await opened(({ thread }) => `/thread/${thread}`)
	const { ann, bot, thread } = told
	const { message } = dna.ask({ do: 'post', thread, text: 'Shall we ship?', by: bot, awaits: [ann] })
	const awaits = (value) => ({ connects: { subject: message, field: 'dna:awaits', value } })
	const { ids } = dna.ask({ do: 'capture', by: bot, datums: [awaits(bot)] })
	await page.until(has('waits for ann, bot'))

	// The inbox of the one who was named first, and then of the other.
	await visit('/inbox')
	await isAnn(page, told)
	await page.until(`${has('What waits for ann')} && ${has('Shall we ship?')}`)
	await page.click('Change')
	await isAnn(page, { ann: bot })
	await page.until(`${has('What waits for bot')} && ${has('Shall we ship?')}`)

	// Moved from the bot to somebody else, it leaves the inbox of the bot, and stays in that of the first.
	const { cy } = dna.ask({
		do: 'capture',
		by: bot,
		datums: [{ key: 'cy' }, { content: 'cy', connects: { subject: '#cy', field: 'dna:name' } }],
	}).keys
	dna.ask({ do: 'edit', fact: ids[0], value: cy, meaning: 'happened', by: bot, view: 'chat' })
	await page.until(`!${has('Shall we ship?')}`)
	await visit(`/thread/${thread}`)
	await page.until(has('waits for ann, cy'))
	assert.deepEqual(page.errors, [])
})

test('a message in two threads is answered in the one that the person chooses (R671)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	const { ann, bot, thread } = told
	const other = dna.ask({
		do: 'capture',
		by: ann,
		datums: [{ key: 'it' }, { content: 'Side talk', connects: { subject: '#it', field: 'dna:name' } }],
	}).keys.it
	const { message } = dna.ask({ do: 'post', thread, text: 'Which one?', by: bot, awaits: [ann] })
	dna.ask({ do: 'capture', by: bot, datums: [{ content: 1, connects: { member: message, set: other } }] })
	await isAnn(page, told)
	await page.until(has('Answer in'))
	await page.run(`(() => { document.getElementById('where-${message}').value = ${JSON.stringify(other)} })()`)
	await page.type(`[id="answer-${message}"]`, 'this one')
	await press(page, 'Which one?', 'Answer')
	await page.until(`!${has('Which one?')}`)
	const { sets } = dna.ask({ do: 'members', set: other, fields: ['dna:text'], asked: chat })
	assert.equal(sets[0].members[1].state[0].facts[0].content, 'this one')
})

test('what is not read is counted and can be marked, and looking marks nothing (R670, R673, R674, R677)', async () => {
	const { dna, told, page, visit } = await opened(() => '/inbox')
	const { bot, thread } = told
	const last = () => dna.ask({ do: 'about' }).last.id
	const before = last()
	await isAnn(page, told)
	await page.until(has('1 not read'))
	await visit(`/thread/${thread}`)
	await page.until(has('Mark this thread as read'))
	await visit('/inbox')
	await page.until(has('1 not read'))
	assert.equal(last(), before, 'nothing was captured by looking')
	await press(page, 'Release plan', 'Mark as read')
	await page.until(has('Nothing waits for you, and you have read everything here.'))
	for (const text of ['new one', 'new two']) dna.ask({ do: 'post', thread, text, by: bot })
	await page.until(has('2 not read'), 3000)
	// The mark of the thread page moves the same place on.
	await visit(`/thread/${thread}`)
	await page.until(has('new two'))
	await page.click('Mark this thread as read')
	await page.until(has('Marked as read'))
	await visit('/inbox')
	await page.until(has('Nothing waits for you'))
	for (let at = 0; at < 12; at++) {
		const datums = Array.from({ length: 10 }, (_, one) => [
			{ key: `m${one}`, content: `${at} ${one}` },
			{ content: 100 + at * 10 + one, connects: { member: `#m${one}`, set: thread } },
		]).flat()
		dna.ask({ do: 'capture', by: bot, datums })
	}
	dna.ask({ do: 'post', thread, text: 'the last of many', by: bot })
	await page.until(has('100 or more not read'), 5000)
	// A mark goes as far as the page has shown, so the page is opened again to show the last post too.
	await visit(`/thread/${thread}`)
	await page.until(has('the last of many'))
	await visit('/inbox')
	await page.until(has('100 or more not read'))
	await press(page, 'Release plan', 'Mark as read')
	await page.until(has('Nothing waits for you'))
	assert.deepEqual(page.errors, [])
})

test('the inbox marks a removed person beside their message (R1172)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	const { ann, bot, thread } = told
	dna.ask({ do: 'post', thread, text: 'Which port?', by: bot, awaits: [ann] })
	dna.ask({ do: 'remove', datum: bot, by: ann, view: 'chat' })
	await isAnn(page, told)
	await page.until(has('Which port?'))
	const card = await page.run('document.querySelector("[data-key=waits] li").innerText')
	assert.ok(card.includes('(removed)'), card)
	assert.deepEqual(page.errors, [])
})

test('a person who is new, or whom the view does not count, has an inbox too (R675)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	await page.until('document.getElementById("other")')
	await page.type('#other', 'zoe')
	await page.click('This is me')
	await page.until(has('not read'))
	await press(page, 'Release plan', 'Mark as read')
	await page.until(has('Nothing waits for you'))
	const { answers } = dna.ask({
		do: 'connecting',
		connects: [{ role: 'field', to: 'dna:read_to' }],
		asked: { ...chat, only: 'every' },
	})
	const zoe = answers[0].datums[0].recording.by
	dna.ask({ do: 'post', thread: told.thread, text: 'Hello Zoe?', by: told.bot, awaits: [zoe] })
	await page.until(has('Hello Zoe?'), 3000)
	await page.type('textarea', 'hello')
	await press(page, 'Hello Zoe?', 'Answer')
	await page.until(`!${has('Hello Zoe?')}`)
	assert.ok(await page.run(has('1 not read')), 'an answer does not say that the thread was read')
})

test('who types a name that somebody has posts as that one, and a new name makes one person (R648, capture#R1403)', async () => {
	const { dna, told, page } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until('document.getElementById("other")')
	const { ann, thread } = told
	const said = () => {
		const { sets } = dna.ask({ do: 'members', set: thread, asked: { ...chat, only: 'every' } })
		return dna.ask({ do: 'get', ids: [sets[0].members.at(-1).id] }).datums[0].recording.by
	}
	const post = async (name, text) => {
		await page.type('#other', name)
		await page.click('This is me')
		await page.sees(`You are ${name}`)
		await page.type('#say', text)
		await page.click('Post')
		await page.until(has(text))
		await page.until('!document.querySelector("#say").value')
		await page.click('Change')
		await page.until('document.getElementById("other")')
		return said()
	}
	assert.equal(await post('ann', 'I am here already.'), ann)
	const zoe = await post('zoe', 'I am new.')
	assert.notEqual(zoe, ann)
	assert.equal(await post('zoe', 'I am new no longer.'), zoe)
})

/** How many people there are with a name that a new person got. */
const called = (dna, name) => dna.ask({ do: 'named', name, or_content: true, asked: { all: true } }).datums
const isTyped = async (page, name) => {
	await page.until('document.getElementById("other")')
	await page.type('#other', name)
	await page.click('This is me')
}

test('a thread is marked as read by the one who has the typed name, or by one new person (R648)', async () => {
	const { dna, told, page } = await opened(({ thread }) => `/thread/${thread}`)
	const marked = () => {
		const connects = [
			{ role: 'subject', to: told.thread },
			{ role: 'field', to: 'dna:read_to' },
		]
		const { answers } = dna.ask({ do: 'connecting', connects, asked: { ...chat, only: 'every' } })
		return answers[0].datums.map((one) => one.recording.by)
	}
	const mark = async (name) => {
		await isTyped(page, name)
		await page.sees(`You are ${name}`)
		await page.click('Mark this thread as read')
		await page.until(has('Marked as read. What comes'))
	}
	await mark('ann')
	assert.deepEqual(marked(), [told.ann])
	await page.click('Change')
	await mark('zoe')
	const [zoe, ...others] = called(dna, 'zoe')
	assert.deepEqual(others, [])
	assert.deepEqual(marked().sort(), [told.ann, zoe].sort())

	// Somebody else makes this person after the name was chosen here.
	await page.click('Change')
	await isTyped(page, 'kim')
	await page.sees('You are kim')
	const [kim] = dna.ask({ do: 'capture', by: told.bot, datums: [{ content: 'kim' }] }).ids
	await page.click('Mark this thread as read')
	await page.until(has('Marked as read. What comes'))
	assert.deepEqual(called(dna, 'kim'), [kim])
	assert.ok(marked().includes(kim))

	// With two of the name, and with a name that nobody can get, the person is told so at once.
	dna.ask({ do: 'capture', by: told.bot, datums: [{ content: 'kim' }] })
	await page.click('Change')
	await isTyped(page, 'kim')
	await page.until(has('stands for 2 datums'))
	await page.run('document.getElementById("other").value = ""')
	await isTyped(page, '#t')
	await page.until(has('begins with #'))
	assert.deepEqual(called(dna, '#t'), [])
})

test('a message in no thread is answered by the one who has the typed name (R648, R671)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	const asks = (text, whom) => {
		const datums = [
			{ key: 'it' },
			{ content: text, connects: { subject: '#it', field: 'dna:text' } },
			{ connects: { subject: '#it', field: 'dna:awaits', value: whom } },
		]
		return dna.ask({ do: 'capture', by: told.bot, datums }).keys.it
	}
	const answers = async (message, words) => {
		await page.until(has(words))
		await page.until(has('in no thread'))
		await page.type(`[id="answer-${message}"]`, 'yes')
		await press(page, words, 'Answer')
		await page.until(`!${has(words)}`)
		const connects = [{ role: 'answers', to: message }]
		const told = dna.ask({ do: 'connecting', connects, asked: { ...chat, only: 'every' } })
		return told.answers[0].datums.map((one) => one.recording.by)
	}
	const first = asks('Are you there?', told.ann)
	await isTyped(page, 'ann')
	assert.deepEqual(await answers(first, 'Are you there?'), [told.ann])
	assert.deepEqual(called(dna, 'ann'), [told.ann])

	// Nothing waits for somebody new until they did something, such as to mark a thread.
	await page.click('Change')
	await isTyped(page, 'zoe')
	await page.until(has('not read'))
	await press(page, 'Release plan', 'Mark as read')
	await page.until(has('Nothing waits for you'))
	const [zoe] = called(dna, 'zoe')
	const second = asks('And you?', zoe)
	assert.deepEqual(await answers(second, 'And you?'), [zoe])
	assert.deepEqual(called(dna, 'zoe'), [zoe])
})

test('a word of DNA is refused as the name of a person, before anything is kept (R648)', async () => {
	const { dna, told, page } = await opened(({ thread }) => `/thread/${thread}`)
	await page.until(has('Mark this thread as read'))
	const before = dna.ask({ do: 'about' }).last.id
	for (const word of ['dna:awaits', 'dna:read-to']) {
		await page.run('document.getElementById("other").value = ""')
		await page.type('#other', word)
		await page.click('This is me')
		await page.until(has(`${word.replace('-', '_')} is a word of DNA itself`))
		await page.click('Mark this thread as read')
		await page.until(has('Say who you are first'))
	}
	// A browser that was told so by an earlier version.
	const who = encodeURIComponent(JSON.stringify({ by: 'dna:awaits', name: 'dna:awaits' }))
	const store = told.thread.split('/')[0]
	await page.run(`(() => { document.cookie = 'dna-who-${store}=${who}; Path=/'; location.reload() })()`)
	await page.sees('You are dna:awaits')
	await page.click('Mark this thread as read')
	await page.until(has('Not kept. dna:awaits is a word of DNA itself'))
	assert.equal(dna.ask({ do: 'about' }).last.id, before, 'nothing was captured')
	await page.click('Change')
	await page.type('#other', 'mentioned')
	await page.click('This is me')
	await page.sees('You are mentioned')
})

test('in a thread one can answer what waits, and say who a message waits for (R668, R671, R673)', async () => {
	const { dna, told, page, visit } = await opened(({ thread }) => `/thread/${thread}`)
	const { ann, bot, thread } = told
	const { message } = dna.ask({ do: 'post', thread, text: 'Ready?', by: bot, awaits: [ann] })
	await page.until(has('waits for ann'))
	await page.click('Mark this thread as read')
	await page.until(has('Say who you are first'))
	await isAnn(page, told)
	await page.until(has('Answer this'))
	await page.click('Answer this')
	await page.until(has('This answers'))
	await page.type('#say', 'Ready. And you?')
	await page.run(`(() => { document.querySelector('details').open = true
		document.querySelector('.compose input[value="${bot}"]').click() })()`)
	await page.click('Post')
	await page.until(`${has('waits for bot')} && !${has('waits for ann')}`)
	const { answers } = dna.ask({ do: 'connecting', connects: [{ role: 'answers', to: message }], asked: chat })
	assert.equal(answers[0].datums[0].recording.by, ann)
	await visit(`/thread/${thread}?scopes=${encodeURIComponent(told.tale)}`)
	await page.until(has('a message can wait for nobody'))
	assert.ok(!(await page.run(main)).includes('Mark this thread'))
})

test('an answer that is lost keeps its text, and is not sent again (R678)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	const { message } = dna.ask({
		do: 'post',
		thread: told.thread,
		text: 'Still there?',
		by: told.bot,
		awaits: [told.ann],
	})
	await isAnn(page, told)
	await page.until(has('Still there?'))
	await page.type(`[id="answer-${message}"]`, 'yes')
	dna.stop()
	await page.until('!document.getElementById("connection").hidden', 10_000)
	await press(page, 'Still there?', 'Answer')
	await page.until(has('it is not known whether this was kept'))
	assert.equal(await page.run(`document.getElementById('answer-${message}').value`), 'yes')
	assert.equal(
		dna.ask({ do: 'connecting', connects: [{ role: 'answers', to: message }], asked: chat }).answers[0].datums.length,
		0,
	)
})

test('the inbox needs a view, and a timeline is no thread (R642, R679)', async () => {
	const { page } = await opened(
		() => '/inbox',
		({ ask }) => ask({ do: 'about' }),
	)
	await page.until(has('A view is needed'))
	assert.ok(!(await page.run(main)).includes('Nothing waits'))
	const { page: threads } = await opened(() => '/threads')
	await threads.until(has('Release plan'))
	assert.equal(await threads.run("document.querySelectorAll('#main li.card').length"), 1)
})

test('the inbox shows the first 50 of each part, and says that there are more (R669, R670)', async () => {
	const { dna, told, page } = await opened(() => '/inbox')
	const { ann, bot } = told
	const datums = Array.from({ length: 51 }, (_, at) => [
		{ key: `t${at}` },
		{ key: `m${at}` },
		{ content: `question ${at}.`, connects: { subject: `#m${at}`, field: 'dna:text' } },
		{ content: 1, connects: { member: `#m${at}`, set: `#t${at}` } },
		{ connects: { subject: `#m${at}`, field: 'dna:awaits', value: ann } },
	]).flat()
	dna.ask({ do: 'capture', by: bot, datums })
	await isAnn(page, told)
	await page.until(has('These are the first 50. More messages wait for you.'), 10_000)
	await page.until(has('Only the 50 threads that gained a message last are looked at.'))
	const shown = await page.run(main)
	assert.ok(shown.includes('question 0.') && shown.includes('question 49.') && !shown.includes('question 50.'))
	assert.equal(await page.run('document.querySelectorAll("#main li.card").length'), 100)
})

test('a thread says that messages are not in the view, also when it shows none (R1287)', async () => {
	const { dna, told, page, go } = await opened(({ thread }) => `/thread/${thread}`)
	const outside = 'has messages that are not in the view'
	await page.until(has('Then run the checks.'))
	assert.ok(!(await page.run(has(outside))))
	const { ann, thread } = told
	dna.ask({ do: 'new-view', name: 'other', by: ann, view: 'chat' })
	dna.ask({ do: 'post', thread, text: 'Said elsewhere', by: ann, view: 'other' })
	await page.until(has(outside))
	assert.ok(!(await page.run(has('Said elsewhere'))))
	await go(`/thread/${thread}?view=other`)
	await page.until(`${has('Said elsewhere')} && ${has(outside)}`)
	dna.ask({ do: 'new-view', name: 'empty', by: ann, view: 'chat' })
	await go(`/thread/${thread}?view=empty`)
	await page.until(`${has('This thread has no message on this page.')} && ${has(outside)}`)
	assert.deepEqual(page.errors, [])
})
