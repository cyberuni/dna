// Tells what another setting changes in a thread (R627).

export const CHANGED = 'changed from the page before'
const NEW = 'new on this page'

const said = (message) => JSON.stringify([message.state[0]?.facts?.map((fact) => fact.id), message.waits ?? []])
const none = { members: [], more: false }

/**
 * The messages of one list that the other list does not have, though it reaches as far back. Both give the newest part
 * of a thread in its order, newest first. So a message before one that both have would be in the other too.
 */
function lacking(list, other) {
	const there = new Set(other.members.map(({ id }) => id))
	const missing = list.members.map((message, at) => ({ message, at })).filter(({ message }) => !there.has(message.id))
	if (!other.more) return missing.map(({ message }) => message)
	const shared = list.members.findLastIndex(({ id }) => there.has(id))
	if (shared >= 0) return missing.filter(({ at }) => at < shared).map(({ message }) => message)
	// With none in common the two are apart, and only the later one can have what the other lacks.
	const isLater = list.members[0]?.recording.at > (other.members[0]?.recording.at ?? '')
	return isLater ? missing.map(({ message }) => message) : []
}

/** Compares a thread with the page before, if there was one. */
export function comparer(before) {
	const marks = new Map()
	/** For each scope, the messages that were compared already. */
	const judged = new Map()
	let most = 0
	const compared = {
		isRenamed: false,
		gone: [],
		of: (scope, id) => marks.get(`${scope} ${id}`),
		/** Only when more of the thread is shown. What comes by itself later is no change of a setting. */
		compare(now) {
			if (!before || now.most === most) return
			if (!most) compared.isRenamed = before.name !== now.name
			most = now.most
			const old = new Map(before.sets.map((one) => [one.scope, one]))
			const missing = []
			for (const one of now.sets) {
				const was = old.get(one.scope) ?? none
				old.delete(one.scope)
				const earlier = new Map(was.members.map((message) => [message.id, message]))
				const isNew = new Set(lacking(one, was).map(({ id }) => id))
				const known = judged.get(one.scope)
				// After the first time, only what lies farther back than all that was compared.
				const from = known ? one.members.findLastIndex(({ id }) => known.has(id)) + 1 : 0
				for (const message of one.members.slice(from)) {
					const before = earlier.get(message.id)
					const mark = before ? said(before) !== said(message) && CHANGED : isNew.has(message.id) && NEW
					if (mark) marks.set(`${one.scope} ${message.id}`, mark)
				}
				judged.set(one.scope, new Set(one.members.map(({ id }) => id)))
				missing.push(...lacking(was, one))
			}
			for (const { members } of old.values()) missing.push(...members)
			compared.gone = missing.toReversed().map(({ id, recording }) => ({ id, at: recording.at }))
		},
	}
	return compared
}
