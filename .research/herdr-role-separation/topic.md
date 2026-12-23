# How herdr separates its roles (December 2026)

## Question

How does herdr divide work between what a person sees and what keeps running, above all in its second generation, and what does DNA's service learn from it?

## Scope

In: process roles, who owns what, protocol compatibility, updates, starting and stopping, reported failures. Out: agent status detection, mods, pricing. Nothing was run: Herdr 2 is not installed here, and its services would have been added to this machine's systemd.

## Source angles

- Source code at fixed commits: herdr `fc0f99a5`, herdr-core `b7a5ad18`, herdr-app `31788417`
- The maintainer's words: contributor files, schema policy, replies on issues, blog
- Failures reported on the issue trackers
- Third-party write-ups (used to find the parts, not to support a verdict)

## Findings

### Two generations

Herdr 1 (TUI, 0.9.5) and Herdr 2 (herdr-app 0.1.21 on herdr-core 0.1.23) are separate stacks (E01, E02). No 1.0 was released.

### Roles in Herdr 2

App, core, holder (E03 to E06). `hc` is the command line of the core, and `hc connect` is the way in for every client (E07).

### Updates

`hc update` replaces the program and restarts the core at once; holders keep the terminals (E08, E09). Herdr 1 leaves the server running, or hands terminals over (E10, E11).

### Compatibility

A generation number, an API that only grows, and lists of methods and features (E12 to E14).

### Failures

They gather where a process is started, owned or replaced (E15 to E18). Behaviour can change while the schema check passes (E19).

## Contradictions

- `hc update` promises that terminals keep running. herdr-app#1958 reports 27 sessions ended by an update. No maintainer reply was found, and the cause is not confirmed.
- The Herdr 1 blog calls leaving an old server running a poor answer to version skew. Herdr 1's later default does leave it running, behind a stable contract.

## Open questions

- Will the TUI move onto herdr-core? The maintainer says it is not decided.
- Why was the core written anew? No first-party explanation was found.

## Sources consulted

See evidence.md.
