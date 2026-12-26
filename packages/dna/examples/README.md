# Examples

Three small applications that use DNA only as any other program can: through the TypeScript client. They need Node 22 or newer
and the `dna` program on the `PATH`. To use a build of this repository instead, run `cargo build` in `packages/dna`, and set
`DNA_PROGRAM` to the full path of `target/debug/dna`.

Run them from `packages/dna`. Each takes the place of its store as its first argument, so your own store stays as it is. A new place makes
a new store.

## A conversation that you can join

```sh
node examples/thread.mjs /tmp/thread.dna
```

A planner and a builder talk in one thread. The command prints how to open the thread in your browser. Post a message there with "This is a direction"
chosen, and the builder answers it. Press Ctrl+C to stop. The conversation is still there when you start it again, and the builder does nothing twice.

It shows threads, directions, replies, and following changes.

## A story with a time of its own

```sh
node examples/fiction.mjs /tmp/story.dna
```

It needs a new store each time, so name another place to run it again. It answers "who is Ann at chapter 10?", then the author corrects a fact, and it answers again. It also tells what the story said before the
correction, and shows that nothing in the story is taken for real.

It shows scopes, timelines, corrections, and asking as of an earlier moment.

## Issues from GitHub

```sh
node examples/github.mjs /tmp/issues.dna read cyberuni/dna
node examples/github.mjs /tmp/issues.dna show cyberuni/dna#10
node examples/github.mjs /tmp/issues.dna note cyberuni/dna#10 "Waits for the examples."
node examples/github.mjs /tmp/issues.dna stale
```

`read` copies the issues of a repository into DNA, with the [GitHub CLI](https://cli.github.com) that you are signed in with. It only reads. Run it
again later, and only what changed is captured. `note` keeps a note together with the facts it was derived from, and `stale` lists the notes whose facts
have changed since.

It shows aliases, sources, and `derived from`.
