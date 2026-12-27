/**
 * Parts of the page `using/command-line` that are on other pages now. An address with such a part still leads there. The
 * browser alone knows the part of an address, so a small script on that page looks at it.
 */
import { defineRouteMiddleware } from '@astrojs/starlight/route-data'

const from = 'using/command-line'

/** Each heading that went, with the page that has it now, as seen from the old one. The heading kept its words. */
export const moved: Record<string, string> = {
	search: '../../commands/datum/',
	'remove-and-bring-back': '../../commands/datum/',
	'erase-for-good': '../../commands/datum/',
	'ask-somebody': '../../commands/others/',
	'requests-as-json': '../../commands/others/',
	'capture-something-only-if-it-is-not-there-yet': '../../commands/others/',
	'the-service': '../../commands/others/',
	'check-a-store': '../../commands/others/',
	'update-dna': '../../commands/others/',
}

export const script = `{const go=()=>{const part=location.hash.slice(1);const page=new Map(${JSON.stringify(Object.entries(moved))}).get(part);if(page)location.replace(page+'#'+part)};go();addEventListener('hashchange',go)}`

/** Starlight runs this for each page. */
export const onRequest = defineRouteMiddleware(({ locals }) => {
	const { id, head } = locals.starlightRoute
	if (id === from) head.unshift({ tag: 'script', attrs: {}, content: script })
})
