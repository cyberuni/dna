/**
 * The site has two addresses (D161). `/dna/` shows the released version. `/dna/next/` shows `main`, and there every page says so.
 */
import { defineRouteMiddleware } from '@astrojs/starlight/route-data'

export const released = '/dna/'

/** For plain text. The shared workflow would move an address with `https://` to /dna/next/, and text has no `data-main-site`. */
export const releasedAddress = `cyberuni.github.io${released}`

/** Whether the site is built for `/dna/next/`. A preview has a base of its own, and is neither. */
export const isNext = (base: string) => base.replace(/\/$/, '') === `${released}next`

/** Those of the names at the top of the built site that have the address `/dna/next`. A page there would be lost under the other site. */
export const namedNext = (names: string[]) => names.filter((name) => /^next(\.|$)/.test(name))

// `data-main-site` tells the shared workflow that this link leaves /dna/next/ on purpose. It moves every other link there.
export const notice = `These pages describe the next version of DNA. For the version that you can install, read <a data-main-site href="${released}">the released site</a>.`

/** Starlight runs this for each page. `astro.config.mjs` names it only for `/dna/next/`. */
export const onRequest = defineRouteMiddleware(({ locals }) => {
	const { data } = locals.starlightRoute.entry
	data.banner = { content: data.banner ? `${notice}<br>${data.banner.content}` : notice }
})
