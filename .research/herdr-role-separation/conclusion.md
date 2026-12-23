# How herdr separates its roles

## Last updated

December 2026

## Question

How does herdr divide work between what a person sees and what keeps running, above all in its second generation, and what does DNA's service learn from it?

## Verdict

Herdr 2 has three roles, not two. The **app** draws, the **core** (`hc`) decides and answers, and a small **holder** keeps what must not die. Because the holder is separate, the core can be replaced at any time, so `hc update` always restarts an older core. Herdr 1 has no such split: its server owns the terminals, so an update leaves it running.

There is no herdr 1.0. "Herdr 2" is the maintainer's name for the app and core. The TUI is "Herdr 1", with its own server, and the two share nothing.

DNA already has this shape. Its service is the core. The store file is its holder: what must survive is on disk. So DNA needs no third process, and can afford to restart its service.

## Reference material

| Role | Herdr 1 | Herdr 2 | DNA |
|---|---|---|---|
| What people see | TUI client | `herdr-app`, mobile, any client | Command line, `dna mcp`, dashboard, TypeScript client |
| What decides and answers | Server | `herdr-core` (`hc`) | Service (`dna serve`) |
| What must not be lost | The same server | Holder | The store file |
| On update | Server goes on, or an experimental handoff | Core restarts at once, holder goes on | Today: replaced at the next request of a newer `dna` |

| How Herdr 2 does it | For DNA |
|---|---|
| A protocol generation apart from the release, and an API that only grows, checked against the last released schema | Adopt (P7). Also test default behaviour: a schema check misses it |
| `hello` lists generation, version, methods and features. A client names the oldest core and the methods it needs | Adopt. It answers "is a restart needed" from facts, so no release has to be marked by hand |
| Three different messages: service too old, frontend too old, method missing | Adopt |
| `server start`, `stop`, `status`, `restart` | Adopt (P11) |
| Checks the new program runs before swapping it in. Refuses package-manager installs, and older versions without force | Adopt |
| Restarts an older core even when the program is already current | Adopt |
| Holder process, draining, handoff | Not needed |

## Confidence

High on the design, which was read in source at fixed commits and agrees with the maintainer's documents. Medium on how well it works in use. Nothing was run.

## Strongest support

- The holder's own code states its role and limits (E05, E06).
- The update command restarts the core in code, not only in documentation (E08).
- The app works with cores from 0.1.11 while the current one is 0.1.23, so the two really are released apart (E13).
- The maintainer's report on Herdr 1's handoff says the hard part was making it safe (E11).

## Strongest counterevidence

- Restarting is where Herdr 2 breaks: a core left stopped after an update (E17), and an unconfirmed report of 27 sessions lost (E18).
- Processes that should outlive the app did not, because of who started them (E15, E16).

## Not supported

- That the TUI will move onto the core, or be dropped. The maintainer says it is undecided.
- That Herdr 2 needs a person's approval to restart its core. It does not ask.

## Thin evidence

- Why the core was written anew. No first-party explanation was found.
- How often updates fail in practice.

## Recheck triggers

- Protocol generation 2, a stable release of herdr-core, or a decision on the TUI.
