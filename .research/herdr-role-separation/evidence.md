# Evidence

## E01

- claim_id: E01
- claim: No herdr 1.0 exists. The newest TUI release is 0.9.5 (2026-10-14).
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr releases
- source.url: https://github.com/herdrdev/herdr/releases
- source.type: release list
- notes: Checked 2026-12-23.

## E02

- claim_id: E02
- claim: The maintainer calls the desktop app "The Herdr 2 desktop app" and the TUI repository "Herdr 1". They share no agents, on purpose. Whether the TUI moves onto the core is open.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr-app AGENTS.md; herdr-core AGENTS.md; herdr-app#63
- source.url: https://github.com/herdrdev/herdr-app/blob/3178841720b12451d9a09e21ec2a09a6b5279776/AGENTS.md
- source.type: maintainer
- notes: Reply on https://github.com/herdrdev/herdr-app/issues/63

## E03

- claim_id: E03
- claim: The app is "a native GPUI client of herdr-core". It draws the window, and spaces, tabs and mods belong to it. It carries no core of its own, and installs or finds one.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr-app AGENTS.md, core_bin.rs
- source.url: https://github.com/herdrdev/herdr-app/blob/3178841720b12451d9a09e21ec2a09a6b5279776/src/core_bin.rs
- source.type: code
- notes: None.

## E04

- claim_id: E04
- claim: "Core is a runtime, not a multiplexer." What only makes sense with a layout does not belong in it. It "draws nothing".
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr-core AGENTS.md
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/AGENTS.md
- source.type: maintainer
- notes: The core does store the app's layout as an opaque document (doc.get, doc.set).

## E05

- claim_id: E05
- claim: The holder "owns every PTY, is every program's parent, always reads output", with "no parsing, no policy". It keeps about 1 MB of output for each terminal and restarts a crashed core.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: holder.rs
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/crates/herdr-core/src/holder.rs
- source.type: code
- notes: None.

## E06

- claim_id: E06
- claim: A core of another build starts a new holder for new terminals. The old holder drains: it takes nothing new and exits after its last terminal.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: holder_proto.rs, runtime/holders.rs
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/crates/herdr-core/src/holder_proto.rs
- source.type: code
- notes: Separate wire version from the public API.

## E07

- claim_id: E07
- claim: Every client uses one API: JSON-RPC over a socket. `hc connect` carries it over standard input and output, so a remote core is `ssh box hc connect`. The app connects through it too.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: schema/README.md; app hc.rs
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/schema/README.md
- source.type: spec, code
- notes: Mobile uses it over SSH: https://herdr.dev/mobile

## E08

- claim_id: E08
- claim: `hc update` checks the new program, swaps it in, and calls server.restart when a core runs. If the program is already current but an older core still runs, it restarts that core. It never starts a core just to look.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: cli/update.rs
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/crates/herdr-core/src/cli/update.rs
- source.type: code
- notes: Refuses an older version without --force, and refuses installs owned by a package manager.

## E09

- claim_id: E09
- claim: The core has start, stop, status and restart commands. Stop ends the programs; restart keeps them.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: docs/commands.md, runtime.rs
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/docs/commands.md
- source.type: docs, code
- notes: None.

## E10

- claim_id: E10
- claim: Herdr 1 leaves a compatible server running on update. New server features stay unavailable until a restart. Stopping it ends the terminals.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: install docs
- source.url: https://herdr.dev/docs/install/#update
- source.type: docs
- notes: `herdr status` shows restart_needed.

## E11

- claim_id: E11
- claim: Herdr 1 can move live terminals to a new server by passing file descriptors. It is still experimental. "Sending FDs was easier than making the transaction safe."
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr blog 2026-05-27
- source.url: https://herdr.dev/blog/live-updates-without-killing-your-terminal-processes/
- source.type: builder write-up
- notes: Strong: what was tried and why it was hard.

## E12

- claim_id: E12
- claim: The core's API "only grows". A test compares it with the last released schema and fails on a break. A real break needs a new protocol generation. It is generation 1, and marked preview.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: schema/README.md
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/schema/README.md
- source.type: maintainer
- notes: None.

## E13

- claim_id: E13
- claim: The core's hello lists its generation, version, methods and features. The app needs generation 1, at least core 0.1.11, and nine named methods. The current core is 0.1.23.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: app hc.rs, distribution/core-version
- source.url: https://github.com/herdrdev/herdr-app/blob/3178841720b12451d9a09e21ec2a09a6b5279776/src/hc.rs
- source.type: code
- notes: Tells apart: core too old, core newer than the app, method missing.

## E14

- claim_id: E14
- claim: Optional features are agreed on by name in hello and again in the reply, so an older side falls back.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: schema/README.md
- source.url: https://github.com/herdrdev/herdr-core/blob/b7a5ad18f4c96ed49d1242d7aa43dc07abfde70e/schema/README.md
- source.type: spec
- notes: automatic_input, size_control.

## E15

- claim_id: E15
- claim: Quitting the macOS app ended the core and holder, because the core was started as its child. Fixed by running it apart. A path through SSH still has it.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr-app#219, herdr-core#687
- source.url: https://github.com/herdrdev/herdr-app/issues/219
- source.type: issue with reproduction
- notes: #687 is open.

## E16

- claim_id: E16
- claim: Restarting the holder's systemd unit ended every program in it.
- date: 2026-12-23
- status: supported
- confidence: medium
- source.label: herdr-core#411
- source.url: https://github.com/herdrdev/herdr-core/issues/411
- source.type: issue with journal
- notes: Open. One reporter.

## E17

- claim_id: E17
- claim: A remote Windows update replaced the program and left the core stopped.
- date: 2026-12-23
- status: supported
- confidence: medium
- source.label: herdr-core#222
- source.url: https://github.com/herdrdev/herdr-core/issues/222
- source.type: issue with cause
- notes: Open. One reporter.

## E18

- claim_id: E18
- claim: An app update is reported to have ended 27 live agent sessions.
- date: 2026-12-23
- status: reported, not confirmed
- confidence: low
- source.label: herdr-app#1958
- source.url: https://github.com/herdrdev/herdr-app/issues/1958
- source.type: issue
- notes: Open. No reply found, cause not confirmed.

## E19

- claim_id: E19
- claim: A default changed between 0.1.12 and 0.1.13 while the schema check passed, because the schema only gained a field.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: herdr-core#33
- source.url: https://github.com/herdrdev/herdr-core/issues/33
- source.type: issue with versions
- notes: Open.

## E20

- claim_id: E20
- claim: DNA's service holds no live programs. Confirmed captures are on disk. Replacing it ends waits early and a copy in progress.
- date: 2026-12-23
- status: supported
- confidence: high
- source.label: DNA reach#R506
- source.url: https://github.com/cyberuni/dna/blob/main/packages/dna/.agents/spec/store/reach/README.md
- source.type: specification
- notes: The spec's tests passed on 2026-12-23.
