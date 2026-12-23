/**
 * The use cases of cynapse, and what happened when each was tried on
 * DNA (`.research/cynapse-on-dna/goals.md`). UC1 to UC20 are the table in its own specification. The flows show how each runs on DNA. A step with `needs` cannot be done yet.
 */
import type { Sequence, Step } from './sequence'

export type Mark = 'works' | 'awkward' | 'missing'
export const MARKS: Record<Mark, string> = {
	works: 'works',
	awkward: 'works, but is awkward',
	missing: 'something is missing',
}

export interface UseCase {
	id: string
	title: string
	/** The goals it serves, such as `A1.1`. */
	goals: string[]
	goal: string
	trigger: string
	entry: string
	inputs: string
	success: string
	extensions: string[]
	/** What must hold, each with its label. */
	criteria: [string, string][]
	flow: Sequence
	mark: Mark
	finding: string
	/** What DNA has to gain. */
	gaps: string[]
}

const say = (from: string, to: string, text: string, needs?: string): Step => ({
	from,
	to,
	text,
	needs,
})
const reply = (from: string, to: string, text: string): Step => ({
	from,
	to,
	text,
	answer: true,
})

export const useCases: UseCase[] = [
	{
		id: 'UC1',
		title: 'Keep an address',
		goals: ['A1.1'],
		goal: 'Give each session an address that outlives it.',
		trigger: 'A runtime starts, renames, or ends a session.',
		entry: 'The library. The command line: `participant register`, `rename`, `retire`.',
		inputs: 'The key the runtime knows the session by, and a name to show.',
		success: 'The session has one address. Whoever knows the key or an earlier name still reaches it.',
		extensions: [
			'The key is registered already: the same address comes back.',
			'Several processes register one key at the same moment: they get one address.',
			'The session has ended: its address stays, marked as retired, with its messages.',
		],
		criteria: [
			['R1', 'Registering a key any number of times, also at once, gives one address.'],
			['R2', 'A renamed participant is still found by its earlier name.'],
		],
		flow: {
			title: 'A runtime registers a session, and later renames and retires it',
			lanes: ['Runtime', 'DNA', 'Another process'],
			steps: [
				say('Runtime', 'DNA', 'capture worker-1, unless this handle leads somewhere', 'G2'),
				say('Another process', 'DNA', 'the same, at the same moment', 'G2'),
				reply('DNA', 'Runtime', 'made: this is its address'),
				reply('DNA', 'Another process', 'there already: the same address'),
				say('Runtime', 'DNA', 'attach another handle: payments'),
				say('Runtime', 'DNA', 'attach a fact: status is retired'),
			],
		},
		mark: 'awkward',
		finding:
			'Registering, renaming and retiring work, and old names keep leading to the address. But 8 processes that registered one key at once made 8 addresses. cynapse avoids that today by computing the identity from the key. DNA draws identities, so it needs G2.',
		gaps: ['G2'],
	},
	{
		id: 'UC2',
		title: 'Report about a work item',
		goals: ['A1.2'],
		goal: 'Put a brief or a report where the work is discussed.',
		trigger: 'A session has something to say about an issue, a pull request or a task.',
		entry: 'The library. The command line: `entry append`.',
		inputs: 'The work item, the text, who says it, and the message it answers, if any.',
		success: 'The message is the last one in the channel of the work item, and stays as it was written.',
		extensions: [
			'The work item has no channel yet: it gets one.',
			'The answer to the sender is lost, and it sends again: the message is there once.',
		],
		criteria: [
			['R3', 'Messages posted at the same moment each get a place of their own, and every reader sees the same order.'],
			['R4', 'A message is never changed. An edit is recorded beside it.'],
		],
		flow: {
			title: 'A worker reports about issue 7',
			lanes: ['Worker', 'DNA', 'GitHub'],
			steps: [
				say('Worker', 'GitHub', 'reads issue 7, which stays there'),
				say('Worker', 'DNA', 'which datum has the handle github:acme/shop#7?'),
				reply('DNA', 'Worker', 'the thread'),
				say('Worker', 'DNA', 'post: "Card payments pass."'),
				say('DNA', 'DNA', 'gives it the next place, and the time'),
				reply('DNA', 'Worker', 'recorded, and safe on the disk'),
			],
		},
		mark: 'works',
		finding:
			'40 messages sent to one thread at the same moment got 40 places, in one order. Sending again after a lost answer gives two messages. cynapse prevents that today, by an identity that the writer gives. DNA needs G2 for it.',
		gaps: ['G2'],
	},
	{
		id: 'UC3',
		title: 'Send to a role by name',
		goals: ['A1.3'],
		goal: 'Reach whoever holds a role, without knowing which session that is.',
		trigger: 'A session needs the reviewer, not a particular process.',
		entry: 'The library. The command line: `entry send`.',
		inputs: 'The name, the text, and the sender.',
		success: 'The message is in the address channel of the one participant with that name.',
		extensions: [
			'Nobody has the name: refused, and nobody is made up.',
			'Several have the name: refused, with each of them to choose from.',
		],
		criteria: [['R5', 'A message is sent to exactly one participant, or to none and the sender is told why.']],
		flow: {
			title: 'The captain sends to the reviewer, whose name two participants have',
			lanes: ['Captain', 'cynapse', 'DNA', 'Reviewer'],
			steps: [
				say('Captain', 'cynapse', 'send to reviewer: "Please look at #9."'),
				say('cynapse', 'DNA', 'who has this handle?'),
				reply('DNA', 'cynapse', 'two of them'),
				reply('cynapse', 'Captain', 'refused: here are both'),
				say('Captain', 'cynapse', 'send to shop/reviewer'),
				say('cynapse', 'DNA', 'post in its address channel'),
				say('Reviewer', 'DNA', 'reads it later'),
			],
		},
		mark: 'works',
		finding:
			'An unknown name gives none, and a shared name gives all who have it. DNA never picks one by itself. Refusing is up to cynapse, as today.',
		gaps: [],
	},
	{
		id: 'UC4',
		title: 'Notice that something arrived',
		goals: ['A1.4'],
		goal: 'Know cheaply when it is worth looking.',
		trigger: 'A runtime decides whether to wake a session.',
		entry: 'The library. The command line: `changes --since`.',
		inputs: 'The point it has seen everything up to.',
		success: 'It learns that something was recorded after the point, and gets a new point.',
		extensions: [
			'Nothing was recorded: it can wait, without asking again and again.',
			'The runtime was away: it gets everything it missed, once and in order.',
		],
		criteria: [['R6', 'No change after the point is left out, and none is given twice.']],
		flow: {
			title: 'A runtime waits for a change, and rings a session',
			lanes: ['Runtime', 'DNA', 'Captain', 'Worker'],
			steps: [
				say('Runtime', 'DNA', 'changes after this point, and I can wait'),
				say('Captain', 'DNA', 'posts a message'),
				reply('DNA', 'Runtime', 'one change, and the next point'),
				say('Runtime', 'Runtime', 'is it for a session of mine?'),
				say('Runtime', 'Worker', 'wakes it: only a runtime does this'),
			],
		},
		mark: 'works',
		finding:
			'Waiting costs one open request. The change says what was recorded, where cynapse gives only a token. It ends at any change in the store, so the runtime still looks at who it is for.',
		gaps: [],
	},
	{
		id: 'UC5',
		title: 'Wait for a reply',
		goals: ['A1.5'],
		goal: 'Go on as soon as the answer is there.',
		trigger: 'A session asked something and cannot continue without the answer.',
		entry: 'The command line: `entry wait`.',
		inputs: 'The message that asked, and how long to wait.',
		success: 'The first reply by someone else is returned.',
		extensions: [
			'The time runs out: it says so, and the question stays open (UC14).',
			'The reply is in another channel: it is found too.',
			'The reply came before the waiting began: it is returned at once.',
		],
		criteria: [['R7', 'A reply is found whichever channel it is in, and whenever it came.']],
		flow: {
			title: 'A captain waits, and the reply comes in another thread',
			lanes: ['Captain', 'DNA', 'Reviewer'],
			steps: [
				say('Captain', 'DNA', 'post: "Shall we ship?"'),
				say('Captain', 'DNA', 'what answers this message?'),
				reply('DNA', 'Captain', 'nothing yet'),
				say('Captain', 'DNA', 'wait for the next change'),
				say('Reviewer', 'DNA', 'in the release thread: "Yes, ship", which answers it'),
				reply('DNA', 'Captain', 'a change'),
				say('Captain', 'DNA', 'what answers this message?'),
				reply('DNA', 'Captain', '"Yes, ship"'),
			],
		},
		mark: 'works',
		finding:
			'A reply is connected to its question, so it does not matter which thread it is in. cynapse waits in one thread only, and lists waiting across channels as missing.',
		gaps: [],
	},
	{
		id: 'UC6',
		title: 'Find the channel of a repository',
		goals: ['A1.6'],
		goal: 'Arrive at the same channel as everyone else who means the same repository.',
		trigger: 'A runtime starts in a repository.',
		entry: 'The library: `channelKey`. The command line: `channel resolve`.',
		inputs: 'The repository, by its identity at its host, or by its path.',
		success: 'It gets the one channel of that repository.',
		extensions: [
			'The repository was renamed: the old name still leads there.',
			'It has no host: it is registered under an address of its own.',
			'Nobody made the channel yet: see UC1.',
		],
		criteria: [['R8', 'Two runtimes that mean one repository get one channel.']],
		flow: {
			title: 'A repository is renamed, and both names lead to its channel',
			lanes: ['Runtime', 'DNA', 'Another runtime'],
			steps: [
				say('Runtime', 'DNA', 'which datum has the handle github:acme/shop?'),
				reply('DNA', 'Runtime', 'the channel'),
				say('Runtime', 'DNA', 'it is acme/store now: attach that handle too'),
				say('Another runtime', 'DNA', 'which datum has the handle github:acme/shop?'),
				reply('DNA', 'Another runtime', 'the same channel'),
			],
		},
		mark: 'works',
		finding:
			'A datum has as many handles as it needs, each with when it began to hold. Making the channel for the first time has the race of UC1.',
		gaps: ['G2'],
	},
	{
		id: 'UC7',
		title: 'Hold a claim',
		goals: ['A1.7'],
		goal: 'Be the only one to use a service, a path or a task for a while.',
		trigger: 'A session is about to change something that others could change too.',
		entry: 'None in cynapse today. Proposed: `claim`, `claim --release`.',
		inputs: 'What is claimed, by whom, and for how long.',
		success: 'One session holds it. The others are told who does, and until when.',
		extensions: [
			'Someone holds it: refused, with who and until when.',
			'The holder ends without letting go: the claim runs out at its time.',
			'The holder needs longer: it extends its own claim.',
		],
		criteria: [
			['R9', 'Of any number of sessions that claim one thing at once, exactly one holds it.'],
			['R10', 'A claim ends at its time, and nobody has to clean up.'],
		],
		flow: {
			title: 'Two workers claim the test database at the same moment',
			lanes: ['Worker 1', 'DNA', 'Worker 2'],
			steps: [
				{ heading: 'Both at the same moment' },
				say('Worker 1', 'DNA', 'I hold the test database until 14:10, unless someone does', 'G2'),
				say('Worker 2', 'DNA', 'I hold it until 14:12, unless someone does', 'G2'),
				reply('DNA', 'Worker 1', 'recorded: you hold it'),
				reply('DNA', 'Worker 2', 'refused: Worker 1, until 14:10'),
				{ heading: 'At 14:10, and Worker 1 is gone' },
				say('Worker 2', 'DNA', 'who holds the test database?'),
				reply('DNA', 'Worker 2', 'nobody'),
			],
		},
		mark: 'missing',
		finding:
			'8 sessions looked, found nothing, and claimed. All 8 believed they held it. The other half works: a fact with an end stops holding at that time, with nothing to clean up. A program that goes on after its claim ran out is not stopped by either.',
		gaps: ['G2'],
	},
	{
		id: 'UC8',
		title: 'Bring in older messages',
		goals: ['A1.8'],
		goal: 'Leave an older message store behind without losing what was said.',
		trigger: 'A runtime moves its traffic to cynapse.',
		entry: 'None in cynapse today. Proposed: `import`.',
		inputs: 'The old messages, with who said each and when.',
		success: 'Each is readable in its thread, in its old order, with the time it was first sent.',
		extensions: [
			'The import stops halfway and is started again: nothing is there twice.',
			'An author is not known here: it is registered first.',
		],
		criteria: [['R11', 'A reader can tell when a message was sent from when it was brought in.']],
		flow: {
			title: 'A runtime brings in a thread from its older store',
			lanes: ['Runtime', 'DNA', 'Reader'],
			steps: [
				say('Runtime', 'Runtime', 'reads the old mail'),
				say('Runtime', 'DNA', 'one large capture: messages, texts, and when each was sent'),
				say('DNA', 'DNA', 'sets when they were recorded: today'),
				say('Reader', 'DNA', 'the thread, with when each was sent'),
				reply('DNA', 'Reader', 'both times, for each message'),
			],
		},
		mark: 'awkward',
		finding:
			'DNA alone decides when something was recorded, so nobody can date an entry back. An old message therefore needs a second time attached, and each view has to know to show that one.',
		gaps: [],
	},
	{
		id: 'UC9',
		title: 'See what is waiting for me',
		goals: ['A2.1'],
		goal: 'Pick up the work where it was left.',
		trigger: 'An agent starts, or finishes something.',
		entry: 'The library. The command line: `unread`, `entry list --unread`.',
		inputs: 'Who is asking.',
		success: 'It gets each channel that has something new for it, with how much, and can read on from there.',
		extensions: [
			'It has read everything: it says so.',
			'Its own messages are not counted.',
			'Several sessions act for one role: one reading marks it read for all.',
		],
		criteria: [
			['R12', 'What a reader has not read is counted without sending it the messages.'],
			['R13', 'Reading for one participant changes nothing for another.'],
		],
		flow: {
			title: 'A worker starts, and asks what is new',
			lanes: ['Worker', 'DNA'],
			steps: [
				say('Worker', 'DNA', 'in each of my threads, how much comes after the place I read to?', 'G3'),
				reply('DNA', 'Worker', 'issue 7: 2. My address: 1'),
				say('Worker', 'DNA', 'the messages of issue 7 after that place', 'G3'),
				reply('DNA', 'Worker', '2 messages, with their texts'),
				say('Worker', 'DNA', 'attach a fact: I read issue 7 up to message 12'),
			],
		},
		mark: 'awkward',
		finding:
			'The right answer came, by reading 8 threads whole and counting here. That is 8 requests, and it grows with every message ever sent.',
		gaps: ['G3'],
	},
	{
		id: 'UC10',
		title: 'Mark a message dealt with',
		goals: ['A2.2'],
		goal: 'Empty an inbox without deleting anything.',
		trigger: 'The owner of an inbox has acted on a message.',
		entry: 'The command line: `tag <entry> cynapse.handled`.',
		inputs: 'The message, and the owner of the inbox.',
		success: 'The message leaves the list of what is left, and stays in the thread.',
		extensions: [
			'It was marked by mistake: the mark is withdrawn, and the message is back.',
			'Two sessions take the same message at once: one of them gets it.',
		],
		criteria: [['R14', 'The list of what is left never needs the messages that were dealt with.']],
		flow: {
			title: 'A worker takes a message from its inbox and marks it',
			lanes: ['Worker', 'DNA', 'Helper'],
			steps: [
				say('Worker', 'DNA', 'my inbox, without what is dealt with', 'G3'),
				reply('DNA', 'Worker', '3 messages'),
				say('Worker', 'DNA', 'attach: dealt with, unless it is already', 'G2'),
				say('Helper', 'DNA', 'the same, for the same message', 'G2'),
				reply('DNA', 'Helper', 'refused: Worker did'),
			],
		},
		mark: 'awkward',
		finding:
			'The mark is one small fact, with who set it and when. Finding what is left reads the whole inbox each time.',
		gaps: ['G2', 'G3'],
	},
	{
		id: 'UC11',
		title: 'Brief myself on a channel',
		goals: ['A2.3'],
		goal: 'Join work that is under way, without reading everything.',
		trigger: 'An agent is given a work item it has not seen.',
		entry: 'The command line: `channel show`.',
		inputs: 'The channel.',
		success: 'It learns the purpose, who takes part, what is open, what was decided, and the last messages.',
		extensions: ['The thread is long: only the newest messages come, and it can read back.'],
		criteria: [['R15', 'The briefing of a channel does not grow with the number of its messages.']],
		flow: {
			title: 'A reviewer is given issue 7',
			lanes: ['Reviewer', 'DNA'],
			steps: [
				say('Reviewer', 'DNA', 'the state of the thread: purpose, status, who holds what'),
				say('Reviewer', 'DNA', 'its last 20 messages, with their texts'),
				reply('DNA', 'Reviewer', 'both'),
				say('Reviewer', 'DNA', 'as of yesterday, what was its status?'),
				reply('DNA', 'Reviewer', 'blocked'),
			],
		},
		mark: 'works',
		finding:
			'Two requests, sent together. In a store of 10 million datums, 99 of 100 readings of the 100 newest messages with their texts take 8.5 ms or less. cynapse has no way to ask about yesterday.',
		gaps: [],
	},
	{
		id: 'UC12',
		title: 'Record a decision',
		goals: ['A2.4'],
		goal: 'Leave a decision that others can find and rely on.',
		trigger: 'An agent settles a question, or a gate passes or fails.',
		entry: 'The command line: `entry append --type sdd.decision`.',
		inputs: 'The decision, its type, who took it, and what led to it.',
		success: 'It is in the channel, is found by its type, and says why it was taken.',
		extensions: [
			'It is overturned later: the new decision replaces it, and the old one stays readable.',
			'What it rested on turns out wrong: it is shown as in doubt.',
		],
		criteria: [['R16', 'From a decision, a reader reaches what led to it and what replaced it.']],
		flow: {
			title: 'A captain records a decision, and it is found by its type',
			lanes: ['Captain', 'DNA', 'Reviewer'],
			steps: [
				say('Captain', 'DNA', 'post: "We charge at shipping", because of message 9'),
				say('Captain', 'DNA', 'attach its type: decision'),
				say('Reviewer', 'DNA', 'everything of the type decision'),
				reply('DNA', 'Reviewer', 'this one, by the captain'),
				say('Reviewer', 'DNA', 'why was it recorded?'),
				reply('DNA', 'Reviewer', 'message 9: "The bank holds money for 7 days."'),
			],
		},
		mark: 'works',
		finding:
			'Works, and the reason is part of the record. A post takes no type, so the type is a second capture. An agent that stops between the two leaves an untyped message. One capture can hold both, when it is written out in full.',
		gaps: [],
	},
	{
		id: 'UC13',
		title: 'Branch a discussion',
		goals: ['A2.5'],
		goal: 'Settle a side question without filling the main thread.',
		trigger: 'One message needs a discussion of its own, such as an arbitration.',
		entry: 'The command line: `channel create --anchor`.',
		inputs: 'The message it starts from, and who takes part.',
		success: 'A new channel starts at the message. Each leads to the other.',
		extensions: ['The side discussion ends: its result is posted in the main thread, and answers the message.'],
		criteria: [['R17', 'The side discussion is found from its message, and the message from the discussion.']],
		flow: {
			title: 'Two agents disagree, and settle it in a side thread',
			lanes: ['Captain', 'DNA', 'Worker', 'Reviewer'],
			steps: [
				say('Captain', 'DNA', 'new thread, derived from message 9'),
				say('Worker', 'DNA', '"Charge at the order."'),
				say('Reviewer', 'DNA', '"Charge at shipping."'),
				say('Captain', 'DNA', 'in the main thread: "At shipping", which answers message 9'),
				say('Captain', 'DNA', 'what is derived from message 9?'),
				reply('DNA', 'Captain', 'the side thread'),
			],
		},
		mark: 'works',
		finding:
			'A thread is a datum like any other, so it connects to a message as anything does. No rule of its own is needed.',
		gaps: [],
	},
	{
		id: 'UC14',
		title: 'Leave a question open',
		goals: ['A2.6'],
		goal: 'Ask, stop, and have someone else pick up the answer later.',
		trigger: 'An agent needs an answer that may take longer than it runs.',
		entry: 'The command line: `state set --kind cynapse.awaiting-reply`.',
		inputs: 'The question, who is to answer, and the choices, if any.',
		success: 'The question is on the list of the one who is to answer, until it is answered.',
		extensions: [
			'It is answered: it leaves the list, with nobody closing it.',
			'It is no longer needed: the asker withdraws it.',
			'The one who asked is gone: whoever works on next finds the question and its answer.',
		],
		criteria: [['R18', 'An answered question is on no list of open questions.']],
		flow: {
			title: 'A worker asks the council, and stops. Its successor finds the answer',
			lanes: ['Worker', 'DNA', 'Council', 'Next worker'],
			steps: [
				say('Worker', 'DNA', '"Refund in full, or in part?", and it awaits the council'),
				{ heading: 'The worker stops' },
				say('Council', 'DNA', 'what awaits me and has no answer?', 'G3'),
				reply('DNA', 'Council', 'one question'),
				say('Council', 'DNA', '"In full", which answers it'),
				say('Next worker', 'DNA', 'what answers the question?'),
				reply('DNA', 'Next worker', '"In full"'),
			],
		},
		mark: 'awkward',
		finding:
			'The question lasts, and an answer closes it without a second step. Which are still open takes one more request for each question ever asked.',
		gaps: ['G3'],
	},
	{
		id: 'UC15',
		title: 'Browse and clean up',
		goals: ['A3.1'],
		goal: 'See what the agents say to each other, and remove what should not be there.',
		trigger: 'The council looks in, or sees a password in a message.',
		entry: 'The app: `cynapse gui`. The command line: `channel delete`, `entry delete`.',
		inputs: 'What to read, or what to remove.',
		success: 'Threads read well. What was erased is gone from every file, and its place in the thread stays.',
		extensions: [
			'A message is only in the wrong thread: it is taken out, and nothing is erased.',
			'A copy of the store still holds the words: the copy is named.',
			'Someone else wrote it, and the instance does not let this person erase: refused.',
		],
		criteria: [
			['R19', 'When a message is said to be erased, its words are gone.'],
			['R20', 'The list of threads holds conversations, and nothing else.'],
		],
		flow: {
			title: 'The council erases a message that holds a password',
			lanes: ['Council', 'cynapse', 'DNA'],
			steps: [
				say('Council', 'cynapse', 'erase message 14'),
				say('cynapse', 'DNA', 'erase message 14, with its words', 'G1'),
				say('DNA', 'DNA', 'overwrites the words in its files, and records who asked'),
				reply('DNA', 'cynapse', 'gone. The copy of Monday still holds it'),
				reply('cynapse', 'Council', 'gone here. Erase it in the copy too'),
			],
		},
		mark: 'missing',
		finding:
			'The words of a message are a fact of their own. Erasing the message says "erased" and leaves the words readable, unless both are named. The list of threads also shows any other ordered set, such as the chapters of a book.',
		gaps: ['G1', 'G4'],
	},
	{
		id: 'UC16',
		title: 'Triage my inbox',
		goals: ['A3.2'],
		goal: 'Give the agents what they wait for, in a few minutes a day.',
		trigger: 'The council sits down, or a question arrives.',
		entry: 'The app. The command line: `unread`.',
		inputs: 'None.',
		success: 'What needs an answer comes first, and is answered in place. Then comes what is new.',
		extensions: ['An answer is a direction: agents are to act on it.', 'Nothing waits: it says so.'],
		criteria: [
			['R21', 'A question that awaits the council is shown before anything that is only unread.'],
			['R22', 'An answer given in the inbox is in the thread of the question.'],
		],
		flow: {
			title: 'The council answers a question from the inbox',
			lanes: ['Council', 'cynapse', 'DNA', 'Worker'],
			steps: [
				say('Council', 'cynapse', 'opens the inbox'),
				say('cynapse', 'DNA', 'what awaits the council, and what is new for it?', 'G3'),
				reply('DNA', 'cynapse', '2 questions, 5 new messages'),
				say('cynapse', 'Council', 'shows the questions first', 'G4'),
				say('Council', 'cynapse', '"In full", as a direction'),
				say('cynapse', 'DNA', 'post it in the thread, as the answer'),
				say('Worker', 'DNA', 'sees a direction, and acts'),
			],
		},
		mark: 'missing',
		finding:
			'DNA keeps everything the inbox needs. Its dashboard has no inbox, and the question behind it is the one of UC9 and UC14.',
		gaps: ['G3', 'G4'],
	},
	{
		id: 'UC17',
		title: 'Watch without disturbing',
		goals: ['A4.1'],
		goal: 'Follow what a participant does, and leave no trace in its inbox.',
		trigger: 'Someone wants to know how an agent is getting on.',
		entry: 'The library. The command line: `changes`, `entry list --author`.',
		inputs: 'Who to watch.',
		success: 'The observer sees each thing the participant records. What the participant has read does not change.',
		extensions: ['The observer looks back: it asks as of an earlier moment.'],
		criteria: [['R23', 'Reading records nothing.']],
		flow: {
			title: 'An observer follows a worker',
			lanes: ['Observer', 'DNA', 'Worker'],
			steps: [
				say('Observer', 'DNA', 'follow every change from here'),
				say('Worker', 'DNA', 'posts, claims, decides'),
				reply('DNA', 'Observer', 'each change, once and in order'),
				say('Observer', 'Observer', 'keeps those by the worker'),
				say('Worker', 'DNA', 'what have I read?'),
				reply('DNA', 'Worker', 'the same as without the observer'),
			],
		},
		mark: 'works',
		finding: 'Reading never writes in DNA. What a participant has read is a fact that it captures itself.',
		gaps: [],
	},
	{
		id: 'UC18',
		title: 'Bring your own types',
		goals: ['A5.1'],
		goal: 'Say what your entries mean, without asking cynapse.',
		trigger: 'A tool such as cyber-truss starts to use cynapse.',
		entry: 'A type with a prefix, such as `truss.arbitration`.',
		inputs: 'The name of the type, and what an entry of that type holds.',
		success: 'The tool finds its entries by type, and other tools can show them without knowing them.',
		extensions: [
			'Two tools use one name: they can still be told apart.',
			'An entry does not hold what its type asks for: not checked by cynapse either.',
		],
		criteria: [['R24', 'A tool adds a type without a change to cynapse or to DNA.']],
		flow: {
			title: 'cyber-truss adds a type, and an app that does not know it shows it',
			lanes: ['cyber-truss', 'DNA', 'App'],
			steps: [
				say('cyber-truss', 'DNA', 'a datum with the handle truss.arbitration'),
				say('cyber-truss', 'DNA', 'this thread is typed as that datum'),
				say('App', 'DNA', 'the thread, with its types'),
				reply('DNA', 'App', 'typed: truss.arbitration'),
				say('App', 'DNA', 'what is known about this type?'),
				reply('DNA', 'App', 'its name, and who made it'),
			],
		},
		mark: 'works',
		finding:
			'A type is a datum, so it can be described, renamed and connected like anything else. Two types with one name stay two. Making a type once has the race of UC1.',
		gaps: ['G2'],
	},
	{
		id: 'UC19',
		title: 'Write a decision back, once',
		goals: ['A5.2'],
		goal: 'Let people who only read GitHub see what was decided.',
		trigger: 'A decision about an issue is final.',
		entry: 'The tool calls GitHub itself. Then it records that, as `cynapse.published`. Not built in cynapse.',
		inputs: 'The decision, and the issue.',
		success: 'The issue has one comment with the result. The decision says where it was written.',
		extensions: [
			'Several processes see the decision at once: one of them writes.',
			'The one that writes stops halfway: its claim runs out, and another looks at GitHub before it writes.',
			'GitHub refuses: nothing is recorded as written.',
		],
		criteria: [
			[
				'R25',
				'Any number of processes that see one decision leave one comment, unless one stops between writing and recording.',
			],
			['R26', 'cynapse and DNA hold no key to GitHub for this.'],
		],
		flow: {
			title: 'Two processes see a decision, and one writes it to GitHub',
			lanes: ['Process 1', 'DNA', 'Process 2', 'GitHub'],
			steps: [
				say('Process 1', 'DNA', 'I write this back, unless someone does', 'G2'),
				say('Process 2', 'DNA', 'I write this back, unless someone does', 'G2'),
				reply('DNA', 'Process 2', 'refused: Process 1 does'),
				say('Process 1', 'GitHub', 'a comment on issue 7, with its own access'),
				reply('GitHub', 'Process 1', 'the address of the comment'),
				say('Process 1', 'DNA', 'attach: written there'),
			],
		},
		mark: 'missing',
		finding:
			'8 processes looked, found nothing written, and would have left 8 comments. With G2, a claim comes first, as in UC7. No store can make GitHub and itself change in one step, so the check after a crash stays.',
		gaps: ['G2'],
	},
	{
		id: 'UC20',
		title: 'Keep the store healthy',
		goals: ['A6.1'],
		goal: 'Never lose what was said, and know early when something is wrong.',
		trigger: 'A day has passed, or a disk makes noises.',
		entry: 'None in cynapse today. DNA has `dna copy`. Proposed: `cynapse check`, `cynapse copy`.',
		inputs: 'Where the copy goes.',
		success:
			'There is a copy that can be opened as it is, made while the agents went on working. A damaged store is noticed.',
		extensions: [
			'The disk of the copy is full or gone: nothing half made stays behind.',
			'The store is damaged: it says so, and which copy is the newest.',
		],
		criteria: [
			['R27', 'A copy holds everything recorded up to one moment.'],
			['R28', 'A person can ask whether the store is whole, and gets yes or no.'],
		],
		flow: {
			title: 'A daily copy and check, while agents work',
			lanes: ['Maintainer', 'DNA', 'Agents'],
			steps: [
				say('Agents', 'DNA', 'go on posting'),
				say('Maintainer', 'DNA', 'copy the store to the backup disk'),
				reply('DNA', 'Maintainer', 'done: everything up to this point'),
				say('Maintainer', 'DNA', 'is the store whole?', 'G5'),
				reply('DNA', 'Maintainer', 'yes'),
			],
		},
		mark: 'awkward',
		finding:
			'A store of 10 million datums is copied in 1 to 2 seconds, while others go on. cynapse has no backup. Neither can check a store when asked.',
		gaps: ['G5'],
	},
	{
		id: 'UC21',
		title: 'Start a conversation',
		goals: ['A3.3'],
		goal: 'Reach an agent, or a group, without being asked something first.',
		trigger: 'A person has a question, an idea or a direction.',
		entry: 'The command line: `entry send`, `channel create`. The app cannot do it today.',
		inputs: 'Who to reach or what it is about, and the first message.',
		success: 'The message is in a channel, and whoever it is for gets it as they would from an agent.',
		extensions: [
			'It is about something that has a channel: the message goes there, and no second channel is made.',
			'No session runs for the agent: the message waits, and the runtime decides whether to start one.',
		],
		criteria: [['R29', 'A person can do in the app whatever an agent can do in a channel.']],
		flow: {
			title: 'The council writes to a worker about refunds',
			lanes: ['Council', 'cynapse', 'DNA', 'Runtime'],
			steps: [
				say('Runtime', 'DNA', 'tell me of the next change'),
				say('Council', 'cynapse', 'to worker-1: "Can you look at refunds?"'),
				say('cynapse', 'DNA', 'a new channel, and its first message'),
				reply('DNA', 'Runtime', 'a change, for worker-1'),
				say('Runtime', 'Runtime', 'wakes worker-1'),
			],
		},
		mark: 'works',
		finding:
			'A person and an agent are both datums, and post in the same way. A waiting runtime heard of the message without asking again.',
		gaps: [],
	},
	{
		id: 'UC22',
		title: 'Join and leave a channel',
		goals: ['A7.1'],
		goal: 'Have the right participants in a conversation, and no others.',
		trigger: 'Someone is needed, or is done.',
		entry: 'The library can add a member. Proposed: `member add`, `member remove`.',
		inputs: 'The channel, the participant, and who asks.',
		success: 'Who joins can read what came before. Who leaves gets nothing new, and what they said stays.',
		extensions: [
			'Someone leaves with a question open: the question stays, and says that nobody holds it.',
			'They come back: they read on from where they were.',
		],
		criteria: [['R30', 'It can be asked who was in a channel when something was said.']],
		flow: {
			title: 'The reviewer joins, and later leaves',
			lanes: ['Captain', 'DNA', 'Reviewer'],
			steps: [
				say('Captain', 'DNA', 'attach: the reviewer takes part'),
				say('Reviewer', 'DNA', 'reads what came before, and writes'),
				say('Reviewer', 'DNA', 'withdraw: I take part'),
				say('Captain', 'DNA', 'who takes part? And when #9 was written?'),
				reply('DNA', 'Captain', 'now: not the reviewer. Then: the reviewer too'),
			],
		},
		mark: 'works',
		finding:
			'Taking part is a fact that can be withdrawn, so both answers come from the same place: who is in now, and who was.',
		gaps: [],
	},
	{
		id: 'UC23',
		title: 'Be told',
		goals: ['A3.4'],
		goal: 'Not have to look, to know that someone waits.',
		trigger: 'A question or a problem is for a person who is not looking.',
		entry: 'None in cynapse today. Proposed: `notify`, a program that runs beside the app.',
		inputs: 'What is worth a notice, and where to send it.',
		success: 'The person gets one notice, with the question in it, where they are.',
		extensions: [
			'Ten things happen at once: one notice for all.',
			'It was answered in the meantime: no notice.',
			'It is night: the notice waits, unless it is marked as urgent.',
		],
		criteria: [['R31', 'A question gives at most one notice, and an answered one gives none.']],
		flow: {
			title: 'A worker asks while the council is away',
			lanes: ['Worker', 'DNA', 'Notifier', 'Council'],
			steps: [
				say('Notifier', 'DNA', 'tell me of the next change'),
				say('Worker', 'DNA', '"Refund in full, or in part?"'),
				reply('DNA', 'Notifier', 'a change'),
				say('Notifier', 'DNA', 'what awaits the council?', 'G3'),
				say('Notifier', 'Council', 'one notice, on the phone or the desktop'),
			],
		},
		mark: 'awkward',
		finding:
			'DNA tells a program of each change, so a notifier can be built on it. It was not built or tried. Finding out whether a change is a question for this person takes a reading for each one.',
		gaps: ['G3'],
	},
	{
		id: 'UC24',
		title: 'Know that it was read',
		goals: ['A7.2'],
		goal: 'Know whether to wait, to ask again, or to ask someone else.',
		trigger: 'Someone sent a message that matters.',
		entry: 'cynapse keeps how far each reader has read. The app shows it for each member of a channel.',
		inputs: 'The message.',
		success: 'The sender sees who has read it, and who has not.',
		extensions: [
			'It was read and not acted on: that is a different mark (UC10).',
			'An observer reads it: that is not shown (UC17).',
		],
		criteria: [['R32', 'Read, dealt with and answered are three things, and are shown as three.']],
		flow: {
			title: 'The captain checks whether a direction arrived',
			lanes: ['Captain', 'DNA', 'Worker'],
			steps: [
				say('Captain', 'DNA', 'post: "Stop the release."'),
				say('Worker', 'DNA', 'reads it, and attaches: I read up to here'),
				say('Captain', 'DNA', 'who has read up to this message?'),
				reply('DNA', 'Captain', 'worker-1 has. worker-2 has not'),
			],
		},
		mark: 'works',
		finding:
			'What someone has read is a fact, and others can ask for it. It says that a message was fetched, not that it was understood.',
		gaps: [],
	},
	{
		id: 'UC25',
		title: 'Reach another machine',
		goals: ['A7.3'],
		goal: 'Talk to agents and people who work somewhere else.',
		trigger: 'Work is spread over a laptop, a server and a second person.',
		entry: 'None. cynapse names it as not built.',
		inputs: 'Which channels are shared, and with whom.',
		success:
			'Everyone in a shared channel sees the same messages in the same order. Other channels stay where they are.',
		extensions: [
			'A machine is offline: it reads what it has, and its messages join later.',
			'Someone loses access: they get nothing new.',
			'A message is erased: it goes on every machine, or the machine that still has it is named.',
		],
		criteria: [
			['R33', 'Two machines that have the same messages show them in the same order.'],
			['R34', 'Who sends from another machine is proven, not claimed.'],
		],
		flow: {
			title: 'A worker on a laptop and a reviewer on a server share a channel',
			lanes: ['Worker', 'DNA', 'DNA elsewhere', 'Reviewer'],
			steps: [
				say('Worker', 'DNA', '"Please look at #9."'),
				say('DNA', 'DNA elsewhere', 'the new datums of this channel', 'G6'),
				say('Reviewer', 'DNA elsewhere', 'reads, and answers'),
				say('DNA elsewhere', 'DNA', 'the answer', 'G6'),
				reply('DNA', 'Worker', '"Looks right."'),
			],
		},
		mark: 'missing',
		finding:
			'A store belongs to one machine. Two things help: identities never clash between stores, and a datum never changes, so there is little to disagree about. Order, access, proof of who sent it, and erasing everywhere all have to be designed.',
		gaps: ['G6'],
	},
]

export function useCase(id: string): UseCase {
	const found = useCases.find((one) => one.id === id)
	if (!found) throw new Error(`no use case ${id}`)
	return found
}
