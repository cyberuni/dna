import { getCollection } from 'astro:content'
import type { APIRoute } from 'astro'
import manifest from '../../../../packages/dna/Cargo.toml?raw'
import { llmsText, versionIn } from '../lib/llms.ts'
import { isNext, releasedAddress } from '../lib/next.ts'
import { readingOrder } from '../lib/reading-order.ts'

export const GET: APIRoute = async ({ site }) => {
	const pages = await getCollection('docs')
	const about = new Map(pages.map(({ id, data }) => [`/${id}/`, data.description ?? '']))
	const home = new URL(`${import.meta.env.BASE_URL.replace(/\/$/, '')}/`, site).href
	const released = isNext(import.meta.env.BASE_URL) ? releasedAddress : undefined
	return new Response(llmsText(readingOrder, { home, version: versionIn(manifest), released, about }))
}
