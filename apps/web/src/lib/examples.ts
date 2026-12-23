/**
 * The graphs the pages draw. Each one is defined here once and imported wherever it is
 * shown, so a page and the slide deck cannot disagree about an example.
 *
 * Coordinates are hand-placed. `examples.test.ts` checks every graph for nodes, labels
 * and regions that overlap or leave the canvas, so move things freely and run the tests.
 */
import type { Graph } from './graph'

/** One network of datums in four stores. The running example of the site. */
export const acrossStores: Graph = {
	title: 'One network of datums across four stores',
	width: 720,
	height: 404,
	regions: [
		{ label: 'GitHub', store: 'github', x: 250, y: 14, w: 220, h: 256 },
		{ label: 'Asana', store: 'asana', x: 14, y: 150, w: 180, h: 104 },
		{ label: 'Local database', store: 'database', x: 14, y: 296, w: 180, h: 94, labelAt: 'bottom' },
		{ label: 'Linear', store: 'linear', x: 526, y: 282, w: 180, h: 108, labelAt: 'bottom' },
	],
	nodes: [
		{ id: 'issue', type: 'gh.issue', label: 'Add CSV export', store: 'github', x: 360, y: 78 },
		{ id: 'pr', type: 'gh.pull_request', label: 'CSV encoder', store: 'github', x: 360, y: 222 },
		{ id: 'task', type: 'asana.task', label: 'Export format', store: 'asana', x: 104, y: 214 },
		{ id: 'account', type: 'db.customer', label: 'Acme Corp', store: 'database', x: 104, y: 335 },
		{ id: 'button', type: 'linear.issue', label: 'Export button', store: 'linear', x: 616, y: 336 },
	],
	edges: [
		{ from: 'issue', to: 'pr', fromLabel: 'closed by', toLabel: 'closes' },
		{ from: 'issue', to: 'task', fromLabel: 'split into', toLabel: 'split from' },
		{ from: 'pr', to: 'button', fromLabel: 'blocks', toLabel: 'blocked by' },
		{ from: 'task', to: 'account', fromLabel: 'requested by', toLabel: 'requested' },
	],
}

/** A copy of a datum kept in a second store. What DNA is designed to avoid. */
export const driftingCopy: Graph = {
	title: 'A copy of an issue kept in a second store goes out of date',
	width: 720,
	height: 170,
	regions: [
		{ label: 'GitHub', store: 'github', x: 14, y: 14, w: 250, h: 142 },
		{ label: 'Asana', store: 'asana', x: 456, y: 14, w: 250, h: 142 },
	],
	nodes: [
		{
			id: 'issue',
			type: 'gh.issue',
			label: 'Add CSV export',
			store: 'github',
			x: 139,
			y: 84,
			note: 'state: closed',
		},
		{
			id: 'copy',
			type: 'asana.task',
			label: 'Add CSV export',
			store: 'asana',
			x: 581,
			y: 84,
			faded: true,
			note: 'state: open',
		},
	],
	edges: [{ from: 'issue', to: 'copy', flow: 'copied once', dashed: true }],
}

/** A thing is nearly empty. What is known of it is attached, and a correction replaces a fact. */
export const factsAboutMara: Graph = {
	title: 'Mara is a datum. Her name and her job are facts attached to her, and one fact replaces another',
	width: 760,
	height: 300,
	nodes: [
		{ id: 'mara', type: 'a thing', label: 'Mara', x: 100, y: 150 },
		{ id: 'name', type: 'fact, name', label: '“Mara”', shape: 'pill', x: 380, y: 50, w: 150 },
		{ id: 'doctor', type: 'fact, job', label: '“doctor”', shape: 'pill', x: 380, y: 150, w: 150 },
		{ id: 'nurse', type: 'fact, job', label: '“nurse”', shape: 'pill', faded: true, x: 660, y: 250, w: 150 },
	],
	edges: [
		{ from: 'name', to: 'mara', fromLabel: 'subject', labelAt: [0.5, 0.5] },
		{ from: 'doctor', to: 'mara', fromLabel: 'subject', labelAt: [0.5, 0.5] },
		{ from: 'nurse', to: 'mara', fromLabel: 'subject', labelAt: [0.5, 0.5] },
		{ from: 'doctor', to: 'nurse', fromLabel: 'replaces', labelAt: [0.5, 0.5] },
	],
}

/** A relation that carries information, so it is a datum of its own. */
export const relationDatum: Graph = {
	title: 'A changeset is a relation that is itself a datum',
	width: 760,
	height: 124,
	nodes: [
		{ id: 'user', type: 'gh.user', label: 'Mina', store: 'github', x: 90, y: 62 },
		{
			id: 'changeset',
			type: 'changeset',
			label: 'Round totals',
			store: 'github',
			shape: 'pill',
			x: 380,
			y: 62,
			note: 'carries the reason for the change',
		},
		{ id: 'files', type: 'group', label: '3 source files', store: 'github', x: 670, y: 62 },
	],
	edges: [
		{ from: 'user', to: 'changeset', fromLabel: 'made', toLabel: 'made by' },
		{ from: 'changeset', to: 'files', fromLabel: 'changes', toLabel: 'changed by' },
	],
}

/** A small network with no stores, used to derive tree views from different roots. */
export const library: Graph = {
	title: 'Two libraries, two books and one author',
	width: 760,
	height: 300,
	nodes: [
		{ id: 'harbor', type: 'library', label: 'Harbor Library', x: 90, y: 70 },
		{ id: 'city', type: 'library', label: 'City Library', x: 90, y: 230 },
		{ id: 'tide', type: 'book', label: 'Tide Tables', x: 370, y: 70 },
		{ id: 'salt', type: 'book', label: 'Salt Roads', x: 370, y: 230 },
		{ id: 'ada', type: 'person', label: 'Ada Reyes', x: 670, y: 150 },
	],
	edges: [
		{ from: 'harbor', to: 'tide', fromLabel: 'has', toLabel: 'a book of' },
		{ from: 'harbor', to: 'salt', fromLabel: 'has', toLabel: 'a book of' },
		{ from: 'city', to: 'salt', fromLabel: 'has', toLabel: 'a book of' },
		{ from: 'tide', to: 'ada', fromLabel: 'written by', toLabel: 'author of' },
		{ from: 'salt', to: 'ada', fromLabel: 'written by', toLabel: 'author of' },
	],
}

/** A group is a datum related to its members. */
export const group: Graph = {
	title: 'A group is a datum related to each of its members',
	width: 720,
	height: 220,
	nodes: [
		{ id: 'list', type: 'group', label: 'Reading list', shape: 'pill', x: 360, y: 50 },
		{ id: 'tide', type: 'book', label: 'Tide Tables', x: 120, y: 180 },
		{ id: 'salt', type: 'book', label: 'Salt Roads', x: 360, y: 180 },
		{ id: 'field', type: 'book', label: 'Field Notes', x: 600, y: 180 },
	],
	edges: [
		{ from: 'list', to: 'tide', fromLabel: 'includes', toLabel: 'member of' },
		{ from: 'list', to: 'salt', fromLabel: 'includes', toLabel: 'member of' },
		{ from: 'list', to: 'field', fromLabel: 'includes', toLabel: 'member of' },
	],
}

/** One type from the owning store, and a perceived type from each consumer. */
export const perceivedTypes: Graph = {
	title: 'One type from the owning store and a perceived type from each consumer',
	width: 720,
	height: 250,
	regions: [
		{ label: 'GitHub', store: 'github', x: 14, y: 60, w: 300, h: 130 },
		{ label: 'Agent workflow (consumer)', store: 'consumer', x: 470, y: 14, w: 236, h: 100 },
		{ label: 'Release notes tool (consumer)', store: 'consumer', x: 470, y: 136, w: 236, h: 100 },
	],
	nodes: [
		{ id: 'issue', type: 'gh.issue', label: 'Add CSV export', store: 'github', x: 164, y: 135 },
		{ id: 'mission', type: 'perceived type', label: 'mission', store: 'consumer', x: 588, y: 72 },
		{ id: 'entry', type: 'perceived type', label: 'changelog entry', store: 'consumer', x: 588, y: 194 },
	],
	edges: [
		{ from: 'mission', to: 'issue', fromLabel: 'perceived type of', labelAt: [0.5, 0.5] },
		{ from: 'entry', to: 'issue', fromLabel: 'perceived type of', labelAt: [0.5, 0.5] },
	],
}

/** Types are datums too, so one type can be related to another. */
export const typeDatums: Graph = {
	title: 'A type is a datum and can be related to another type',
	width: 760,
	height: 100,
	nodes: [
		{ id: 'issue', type: 'gh.issue', label: 'Add CSV export', store: 'github', x: 90, y: 50 },
		{ id: 'type', type: 'type', label: 'gh.issue', store: 'github', x: 380, y: 50 },
		{ id: 'work', type: 'type', label: 'work item', x: 670, y: 50 },
	],
	edges: [
		{ from: 'issue', to: 'type', fromLabel: 'is a', labelAt: [0.5, 0.5] },
		{ from: 'type', to: 'work', fromLabel: 'is a', labelAt: [0.5, 0.5] },
	],
}

/** The same files hold a different role along each relation they take part in. */
export const rolesPerRelation: Graph = {
	title: 'The same files specify along one relation and implement along another',
	width: 760,
	height: 210,
	nodes: [
		{ id: 'tests', type: 'files', label: 'API tests', x: 380, y: 50 },
		{ id: 'code', type: 'files', label: 'Handler code', x: 150, y: 170 },
		{ id: 'design', type: 'document', label: 'API design', x: 610, y: 170 },
	],
	edges: [
		{ from: 'tests', to: 'code', fromLabel: 'specifies', toLabel: 'specified by' },
		{ from: 'tests', to: 'design', fromLabel: 'implements', toLabel: 'implemented by' },
	],
}

/** Each datum lives in a context. A view can show datums from several. */
export const contexts: Graph = {
	title: 'Three contexts, and one view that shows a datum from each',
	width: 720,
	height: 290,
	regions: [
		{ label: 'Repository: dna', kind: 'context', store: 'github', x: 14, y: 14, w: 220, h: 138 },
		{ label: 'Repository: cynapse', kind: 'context', store: 'github', x: 250, y: 14, w: 220, h: 138 },
		{ label: 'Asana project: Roadmap', kind: 'context', store: 'asana', x: 486, y: 14, w: 220, h: 138 },
	],
	nodes: [
		{ id: 'alias', type: 'gh.issue', label: 'Fix alias lookup', store: 'github', x: 124, y: 86 },
		{ id: 'channel', type: 'gh.issue', label: 'Channel by datum', store: 'github', x: 360, y: 86 },
		{ id: 'plan', type: 'asana.task', label: 'Plan Q1 release', store: 'asana', x: 596, y: 86 },
		{ id: 'board', type: 'view', label: 'Release board', shape: 'pill', x: 360, y: 246, w: 160 },
	],
	edges: [
		{ from: 'board', to: 'alias', fromLabel: 'shows', labelAt: [0.3, 0.3], dashed: true },
		{ from: 'board', to: 'channel', fromLabel: 'shows', labelAt: [0.3, 0.3], dashed: true },
		{ from: 'board', to: 'plan', fromLabel: 'shows', labelAt: [0.3, 0.3], dashed: true },
	],
}

/** A coarse note, before it is split. */
export const beforeSplit: Graph = {
	title: 'One coarse note, with one relation to a budget',
	width: 720,
	height: 300,
	nodes: [
		{ id: 'travel', type: 'note', label: 'Travel', x: 250, y: 75 },
		{ id: 'budget', type: 'sheet', label: 'Trip budget', x: 560, y: 75 },
	],
	edges: [{ from: 'travel', to: 'budget', fromLabel: 'has budget', toLabel: 'budget of' }],
}

/** The same note after the split. It keeps its identity, and so does the relation to it. */
export const afterSplit: Graph = {
	title: 'The note after it is split into three datums',
	width: 720,
	height: 300,
	nodes: [
		...beforeSplit.nodes,
		{ id: 'itinerary', type: 'note', label: 'Itinerary', x: 90, y: 250 },
		{ id: 'bookings', type: 'note', label: 'Bookings', x: 250, y: 250 },
		{ id: 'research', type: 'note', label: 'Research', x: 410, y: 250 },
	],
	edges: [
		...beforeSplit.edges,
		{ from: 'travel', to: 'itinerary', fromLabel: 'split into', toLabel: 'split from' },
		{ from: 'travel', to: 'bookings', fromLabel: 'split into', toLabel: 'split from', labelAt: [0.45, 0.8] },
		{ from: 'travel', to: 'research', fromLabel: 'split into', toLabel: 'split from' },
	],
}

/** A duplicate is kept and connected to the datum that stands for both. */
export const merged: Graph = {
	title: 'A duplicate issue connected to the issue that stands for both',
	width: 720,
	height: 124,
	nodes: [
		{
			id: 'duplicate',
			type: 'gh.issue',
			label: 'CSV download',
			store: 'github',
			x: 150,
			y: 62,
			faded: true,
			note: 'state: closed as duplicate',
		},
		{ id: 'kept', type: 'gh.issue', label: 'Add CSV export', store: 'github', x: 570, y: 62 },
	],
	edges: [{ from: 'duplicate', to: 'kept', fromLabel: 'duplicate of', labelAt: [0.5, 0.5] }],
}

/** Where a store lacks a capability, another store holds that fact for it. */
export const capabilityGap: Graph = {
	title: 'A conversation about a GitHub issue lives in a store that guarantees order',
	width: 720,
	height: 170,
	regions: [
		{ label: 'GitHub', store: 'github', x: 14, y: 14, w: 250, h: 142 },
		{ label: 'DNA', store: 'cynapse', x: 456, y: 14, w: 250, h: 142 },
	],
	nodes: [
		{ id: 'issue', type: 'gh.issue', label: 'Add CSV export', store: 'github', x: 139, y: 84 },
		{
			id: 'talk',
			type: 'thread',
			label: 'Conversation',
			store: 'cynapse',
			x: 581,
			y: 84,
			note: 'in order',
		},
	],
	edges: [{ from: 'issue', to: 'talk', fromLabel: 'discussed in', toLabel: 'about', labelAt: [0.33, 0.67] }],
}

/** The fiction origin: characters, a relationship and events, all datums. */
export const storyMemory: Graph = {
	title: 'A story as a network of datums: characters, a relationship and events',
	width: 760,
	height: 300,
	nodes: [
		{ id: 'mara', type: 'character', label: 'Mara', x: 100, y: 60 },
		{ id: 'jon', type: 'character', label: 'Jon', x: 100, y: 240 },
		{ id: 'bond', type: 'relationship', label: 'Mara and Jon', shape: 'pill', x: 380, y: 150, w: 160 },
		{ id: 'fallout', type: 'event', label: 'They fall out', shape: 'pill', x: 660, y: 60, w: 150 },
		{ id: 'arm', type: 'event', label: 'Jon loses an arm', shape: 'pill', x: 660, y: 240, w: 150 },
	],
	edges: [
		{ from: 'bond', to: 'mara', fromLabel: 'between', labelAt: [0.5, 0.5] },
		{ from: 'bond', to: 'jon', fromLabel: 'between', labelAt: [0.5, 0.5] },
		{ from: 'fallout', to: 'bond', fromLabel: 'changes', toLabel: 'changed by' },
		{ from: 'arm', to: 'jon', fromLabel: 'changes', labelAt: [0.5, 0.5] },
	],
}

/** A birth is one event. Each datum that takes part does so in a named role. */
export const birthEvent: Graph = {
	title: 'A birth is one event: four datums take part in it, each in a role, and it has a place in world time',
	width: 760,
	height: 330,
	nodes: [
		{ id: 'birth', type: 'event', label: 'Birth, year 12', shape: 'pill', x: 380, y: 165, w: 180 },
		{ id: 'ana', type: 'character', label: 'Ana', x: 100, y: 45 },
		{ id: 'rue', type: 'character', label: 'Rue', x: 100, y: 165 },
		{ id: 'tom', type: 'character', label: 'Tom', x: 100, y: 285 },
		{ id: 'place', type: 'place', label: 'Harbor town', x: 660, y: 165 },
	],
	edges: [
		{ from: 'birth', to: 'ana', fromLabel: 'has child', labelAt: [0.5, 0.5] },
		{ from: 'birth', to: 'rue', fromLabel: 'has mother', labelAt: [0.5, 0.5] },
		{ from: 'birth', to: 'tom', fromLabel: 'has father', labelAt: [0.5, 0.5] },
		{ from: 'birth', to: 'place', fromLabel: 'has place', labelAt: [0.5, 0.5] },
	],
}

/** Events are placed in world time. A correction is placed in author time. */
export const twoClocks: Graph = {
	title: 'Four events in world time, and in author time a fact that replaces another',
	width: 760,
	height: 340,
	regions: [
		{ label: 'World time: what happened', kind: 'view', x: 14, y: 14, w: 732, h: 140 },
		{ label: 'Author time: what was written', kind: 'view', x: 14, y: 176, w: 732, h: 150 },
	],
	nodes: [
		{ id: 'born', type: 'event', label: 'Mara is born', shape: 'pill', x: 100, y: 95, w: 150 },
		{ id: 'meets', type: 'event', label: 'Mara meets Jon', shape: 'pill', x: 290, y: 95, w: 150 },
		{ id: 'arm', type: 'event', label: 'Jon loses an arm', shape: 'pill', x: 480, y: 95, w: 150 },
		{ id: 'fallout', type: 'event', label: 'They fall out', shape: 'pill', x: 670, y: 95, w: 150 },
		{ id: 'old', type: 'fact, replaced', label: 'Mara, age 30', faded: true, x: 220, y: 270 },
		{ id: 'fixed', type: 'fact', label: 'Mara, age 32', x: 540, y: 270 },
	],
	edges: [
		{ from: 'born', to: 'meets', flow: '' },
		{ from: 'meets', to: 'arm', flow: '' },
		{ from: 'arm', to: 'fallout', flow: '' },
		{ from: 'old', to: 'fixed', flow: 'author corrects the age' },
	],
}

/** State is a question. Each answer is read from what holds at its point. */
export const characterView: Graph = {
	title: 'Two answers about one character, each read from the events up to a point',
	width: 760,
	height: 300,
	nodes: [
		{ id: 'born', type: 'event', label: 'Mara is born', shape: 'pill', x: 100, y: 50, w: 150 },
		{ id: 'meets', type: 'event', label: 'Mara meets Jon', shape: 'pill', x: 100, y: 150, w: 150 },
		{ id: 'fallout', type: 'event', label: 'They fall out', shape: 'pill', x: 100, y: 250, w: 150 },
		{ id: 'ch10', type: 'answer, at chapter 10', label: 'Mara at chapter 10', shape: 'pill', x: 560, y: 70, w: 200 },
		{
			id: 'now',
			type: 'answer',
			label: 'Mara now',
			shape: 'pill',
			x: 560,
			y: 220,
			w: 200,
		},
	],
	edges: [
		{ from: 'born', to: 'ch10', flow: '' },
		{ from: 'meets', to: 'ch10', flow: '' },
		{ from: 'born', to: 'now', flow: '' },
		{ from: 'meets', to: 'now', flow: '' },
		{ from: 'fallout', to: 'now', flow: '' },
	],
}

/** Each story is a set. The real world holds the stories as members, not their facts. */
export const storySets: Graph = {
	title: 'Two stories inside the real world, sharing the sun, each with its own date for the implosion',
	width: 760,
	height: 290,
	regions: [
		{ label: 'Real world (a set)', kind: 'set', x: 8, y: 8, w: 744, h: 274 },
		{ label: 'Story A (a set)', kind: 'set', x: 30, y: 50, w: 240, h: 210 },
		{ label: 'Story B (a set)', kind: 'set', x: 490, y: 50, w: 240, h: 210 },
	],
	nodes: [
		{ id: 'a', type: 'event', label: 'Sun implodes, 3000', shape: 'pill', x: 150, y: 160, w: 190 },
		{ id: 'b', type: 'event', label: 'Sun implodes, 5000', shape: 'pill', x: 610, y: 160, w: 190 },
		{ id: 'sun', type: 'datum, shared', label: 'The sun', x: 380, y: 160 },
	],
	edges: [
		{ from: 'a', to: 'sun', fromLabel: 'about', labelAt: [0.5, 0.5] },
		{ from: 'b', to: 'sun', fromLabel: 'about', labelAt: [0.5, 0.5] },
	],
}

/** Two sources that disagree about one real event are two scopes. */
export const sourceSets: Graph = {
	title: 'Two sources that disagree about one bridge, each its own scope',
	width: 760,
	height: 260,
	regions: [
		{ label: 'Real world (a set)', kind: 'set', x: 8, y: 8, w: 744, h: 244 },
		{ label: 'Source: newspaper', kind: 'set', x: 30, y: 50, w: 240, h: 186 },
		{ label: 'Source: registry', kind: 'set', x: 490, y: 50, w: 240, h: 186 },
	],
	nodes: [
		{ id: 'a', type: 'claim', label: 'Opened in 1998', shape: 'pill', x: 150, y: 150, w: 170 },
		{ id: 'b', type: 'claim', label: 'Opened in 1999', shape: 'pill', x: 610, y: 150, w: 170 },
		{ id: 'bridge', type: 'datum, shared', label: 'Harbor bridge', x: 380, y: 150 },
	],
	edges: [
		{ from: 'a', to: 'bridge', fromLabel: 'about', labelAt: [0.5, 0.5] },
		{ from: 'b', to: 'bridge', fromLabel: 'about', labelAt: [0.5, 0.5] },
	],
}

/** One message of cynapse on DNA, and everything that is attached to it. */
export const messageParts: Graph = {
	title: 'A message in a thread of cynapse, with its place, its words, its answer and who it waits for, each a datum',
	width: 760,
	height: 340,
	nodes: [
		{ id: 'issue', type: 'gh.issue', label: 'Issue 7', store: 'github', x: 90, y: 50 },
		{ id: 'thread', type: 'thread', label: 'Card payments', store: 'cynapse', x: 90, y: 180 },
		{ id: 'place', type: 'membership', label: 'place 12', store: 'cynapse', shape: 'pill', x: 300, y: 180, w: 120 },
		{ id: 'message', type: 'message', label: 'Message 12', store: 'cynapse', x: 510, y: 180 },
		{ id: 'text', type: 'fact', label: '"Shall we ship?"', store: 'cynapse', shape: 'pill', x: 420, y: 50, w: 160 },
		{ id: 'waits', type: 'fact', label: 'awaits: council', store: 'cynapse', shape: 'pill', x: 640, y: 50, w: 160 },
		{ id: 'answer', type: 'message', label: 'Message 13', store: 'cynapse', x: 420, y: 300 },
		{ id: 'handled', type: 'fact', label: 'dealt with', store: 'cynapse', shape: 'pill', x: 640, y: 300, w: 140 },
	],
	edges: [
		{ from: 'thread', to: 'issue', fromLabel: 'about', labelAt: [0.5, 0.5] },
		{ from: 'place', to: 'thread', fromLabel: 'set', labelAt: [0.5, 0.5] },
		{ from: 'place', to: 'message', fromLabel: 'member', labelAt: [0.5, 0.5] },
		{ from: 'text', to: 'message', fromLabel: 'text of', labelAt: [0.5, 0.5] },
		{ from: 'waits', to: 'message', fromLabel: 'subject', labelAt: [0.5, 0.5] },
		{ from: 'answer', to: 'message', fromLabel: 'answers', labelAt: [0.5, 0.5] },
		{ from: 'handled', to: 'message', fromLabel: 'subject', labelAt: [0.5, 0.5] },
	],
}

/** What stands on what: tools, cynapse, DNA, and the stores that keep their own work. */
export const cynapseOnDna: Graph = {
	title: 'Agents, tools and people use cynapse, cynapse keeps everything in DNA, and work items stay in their stores',
	width: 760,
	height: 345,
	nodes: [
		{ id: 'agents', label: 'Agents', x: 120, y: 40 },
		{ id: 'council', label: 'The council', x: 300, y: 40 },
		{ id: 'runtime', type: 'cyberlegion', label: 'Runtime', x: 480, y: 40 },
		{ id: 'tools', type: 'cyber-truss, SDD', label: 'Tools', x: 660, y: 40 },
		{ id: 'cynapse', label: 'cynapse', store: 'consumer', x: 300, y: 165, w: 200, note: 'channels, claims, inbox' },
		{ id: 'dna', label: 'DNA', store: 'cynapse', x: 300, y: 285, w: 200, note: 'one store on this machine' },
		{
			id: 'github',
			label: 'GitHub, Asana, Linear',
			store: 'github',
			x: 640,
			y: 225,
			w: 180,
			note: 'work items stay here',
		},
	],
	edges: [
		{ from: 'agents', to: 'cynapse', flow: '' },
		{ from: 'council', to: 'cynapse', flow: '' },
		{ from: 'runtime', to: 'cynapse', flow: '' },
		{ from: 'cynapse', to: 'dna', flow: '' },
		{ from: 'tools', to: 'cynapse', flow: '' },
		{ from: 'tools', to: 'github', flow: 'own access' },
	],
}

/** Where a message goes in cynapse. */
export const whereItGoes: Graph = {
	title: 'How cynapse decides which channel a message goes to',
	width: 760,
	height: 300,
	nodes: [
		{ id: 'start', label: 'A message', shape: 'pill', x: 90, y: 60 },
		{ id: 'about', label: 'About a work item?', x: 330, y: 60, w: 170 },
		{ id: 'work', type: 'work channel', label: 'Channel of the item', store: 'cynapse', x: 640, y: 60, w: 180 },
		{ id: 'who', label: 'Who has the name?', x: 330, y: 180, w: 170 },
		{ id: 'address', type: 'address channel', label: 'Their channel', store: 'cynapse', x: 640, y: 180, w: 180 },
		{ id: 'refused', label: 'Refused, and told why', store: 'database', x: 330, y: 270, w: 190 },
	],
	edges: [
		{ from: 'start', to: 'about', flow: '' },
		{ from: 'about', to: 'work', flow: 'yes' },
		{ from: 'about', to: 'who', flow: 'no' },
		{ from: 'who', to: 'address', flow: 'one' },
		{ from: 'who', to: 'refused', flow: 'none or several' },
	],
}

/** Every graph, by name, for the layout tests. */
export const graphs: Record<string, Graph> = {
	acrossStores,
	driftingCopy,
	factsAboutMara,
	relationDatum,
	library,
	group,
	perceivedTypes,
	typeDatums,
	rolesPerRelation,
	contexts,
	beforeSplit,
	afterSplit,
	merged,
	capabilityGap,
	storyMemory,
	birthEvent,
	twoClocks,
	characterView,
	storySets,
	sourceSets,
	messageParts,
	cynapseOnDna,
	whereItGoes,
}
