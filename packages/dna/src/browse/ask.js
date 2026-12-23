// Asks DNA, and knows whether it still answers.

const connection = document.getElementById('connection')

export class Refused extends Error {
	constructor({ cause, message }) {
		super(message)
		this.cause = cause
	}
}

/** The request may or may not have been done. */
export class Lost extends Error {}

/** What to tell a person whose words or mark may not have been kept. `where` says where to look for it. */
export function unkept(error, where) {
	if (error instanceof Refused) return `Not kept. ${error.message}.`
	if (error instanceof Lost)
		return `DNA did not answer, so it is not known whether this was kept. Look at ${where} before you do it again.`
	console.error(error)
	return `Something failed on this page. Look at ${where} before you do it again.`
}

function connected(is) {
	if (connection.hidden === is) return
	connection.textContent = is
		? ''
		: 'Not connected to DNA. What is shown may be out of date. To open the dashboard here again, run: dna open "' +
			location.href +
			'"'
	connection.hidden = is
}

export async function ask(request, wait = 0) {
	let answer
	let told
	try {
		answer = await fetch(`/do?wait=${wait}`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(request),
			// Something that never answers is as good as gone.
			signal: ['post', 'capture', 'edit'].includes(request.do) ? undefined : AbortSignal.timeout(wait + 8000),
		})
		told = await answer.json()
	} catch {
		connected(false)
		throw new Lost('DNA did not answer')
	}
	// Another service may have got the port, or this one is stopping.
	if (answer.status === 401 || answer.status === 503) {
		connected(false)
		throw answer.status === 503 ? new Refused(told) : new Lost('DNA no longer knows this page')
	}
	connected(true)
	if (!answer.ok) throw new Refused(told)
	return told
}
