/**
 * Parts of pages that are on other pages now. An address with such a part still leads there. The browser alone knows the
 * part of an address, so a small script on the old page looks at it.
 */
import { defineRouteMiddleware } from '@astrojs/starlight/route-data'

/** For each page, each heading that went, with the address that it has now, as seen from the old page. */
export const moved: Record<string, Record<string, string>> = {
	'using/command-line': {
		search: '../../commands/datum/#search',
		'remove-and-bring-back': '../../commands/datum/#remove-and-bring-back',
		'erase-for-good': '../../commands/datum/#erase-for-good',
		'ask-somebody': '../../commands/others/#ask-somebody',
		'requests-as-json': '../../commands/others/#requests-as-json',
		'capture-something-only-if-it-is-not-there-yet':
			'../../commands/others/#capture-something-only-if-it-is-not-there-yet',
		'the-service': '../../commands/others/#the-service',
		'check-a-store': '../../commands/others/#check-a-store',
		'update-dna': '../../commands/others/#update-dna',
	},
	'commands/others': { views: '../view/' },
}

export const script = (page: string) =>
	`{const go=()=>{const to=new Map(${JSON.stringify(Object.entries(moved[page]))}).get(location.hash.slice(1));if(to)location.replace(to)};go();addEventListener('hashchange',go)}`

/** Starlight runs this for each page. */
export const onRequest = defineRouteMiddleware(({ locals }) => {
	const { id, head } = locals.starlightRoute
	if (Object.hasOwn(moved, id)) head.unshift({ tag: 'script', attrs: {}, content: script(id) })
})
