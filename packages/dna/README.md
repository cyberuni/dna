# @cyberuni/dna

The TypeScript client of [DNA](https://github.com/cyberuni/dna#readme), a local database with one
building block, the datum. A person is a datum, an event is a datum, and so is the connection between them.

## Install

The client talks to the `dna` program on the same machine, which npm does not install. Get it on Linux, or on macOS 15 or later:

```sh
curl -fsSL https://cyberuni.github.io/dna/install.sh | sh
```

The client is not published yet, so install it from a copy of [the repository](https://github.com/cyberuni/dna):

```sh
npm install /path/to/dna/packages/dna
```

Once npm has it, `npm install @cyberuni/dna` will do.

It needs Node 22 or newer, and installs no other package. DNA starts by itself when your application first asks.

## Use

```ts
import { dna } from '@cyberuni/dna'

const { ask } = dna()

const { by } = await ask({ do: 'new-view', name: 'notebook', by: 'Ada', include: ['Ada'] })
const { keys } = await ask({
	do: 'capture',
	by,
	view: 'notebook',
	datums: [{ key: 'mara' }, { content: 'Mara', connects: { subject: '#mara', field: 'dna:name' } }],
})
const { state } = await ask({ do: 'state', thing: keys.mara, asked: { view: 'notebook' } })
console.log(state[0]?.facts?.[0]?.content) // Mara
```

`new-view` is asked once for a store. `dna()` uses your own store. Name another with `dna({ store: '/path/to/a.dna' })`,
and a program that is not on the `PATH` with `dna({ program })` or the environment variable `DNA_PROGRAM`.

Follow what changes:

```ts
import { dna } from '@cyberuni/dna'

const { follow } = dna()

for await (const change of follow({ after: 'beginning' })) {
	console.log(change.kind, change.kind === 'captured' ? change.datums.length : '')
}
```

Each change comes once and in order, also when DNA is restarted meanwhile. Without `after`, you get what happens from now.

A refusal is thrown as a `DnaError`, with a `cause` to act on and a `message` that says what to do:

```ts
import { DnaError, dna } from '@cyberuni/dna'

try {
	await dna({ program: 'no-such-dna' }).ask({ do: 'about' })
} catch (error) {
	if (!(error instanceof DnaError)) throw error
	console.log(error.cause) // no-dna
}
```

The [guide for programs](https://cyberuni.github.io/dna/using/programs/) says more.

## The program

This folder also holds the source of the `dna` program, in Rust. See [the design](https://github.com/cyberuni/dna/blob/main/packages/dna/docs/design.md),
[every decision](https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md) and the
[examples](https://github.com/cyberuni/dna/tree/main/packages/dna/examples). To build it or change it, see
[CONTRIBUTING.md](https://github.com/cyberuni/dna/blob/main/CONTRIBUTING.md).
