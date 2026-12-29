/**
 * Parts of pages that are on other pages now, or have another heading. An address with such a part still leads there. The browser alone knows the
 * part of an address, so a small script on the old page looks at it.
 */
import { defineRouteMiddleware } from '@astrojs/starlight/route-data'

/** For each page, each heading that went, with the address that it has now, as seen from the old page. */
export const moved: Record<string, Record<string, string>> = {
	'concepts/asking': { 'who-counts': '#what-is-seen' },
	'concepts/views': { 'another-view-for-the-same-people': '#include-and-take-out' },
	'using/command-line': {
		'say-who-speaks-and-who-counts': '#say-who-speaks-and-in-which-view',
		'choose-what-counts': '#choose-what-is-shown',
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
	'commands/others': { views: '../view/', 'what-changed': '../others/#what-was-done' },
}

/** Always the same. The addresses are in an attribute of its element, so no code is built from them. */
export const script = `{const moved=JSON.parse(document.currentScript.dataset.moved);const go=()=>{const to=new Map(moved).get(location.hash.slice(1));if(to)location.replace(to)};go();addEventListener('hashchange',go)}`

export const addresses = (page: string) => JSON.stringify(Object.entries(moved[page]))

/** Starlight runs this for each page. */
export const onRequest = defineRouteMiddleware(({ locals }) => {
	const { id, head } = locals.starlightRoute
	if (Object.hasOwn(moved, id)) head.unshift({ tag: 'script', attrs: { 'data-moved': addresses(id) }, content: script })
})
