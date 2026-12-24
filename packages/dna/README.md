# dna

DNA as one program: a store for datums, and every way into it. What DNA is, on one page: [the North Star](../../NORTH-STAR.md).

## Install

On Linux, or on macOS 15 or later:

```sh
curl -fsSL https://cyberuni.github.io/dna/install.sh | sh
dna --help
```

`dna update` gets the newest version. To build it yourself, with [Rust](https://rust-lang.org/tools/install/) and a C compiler, run `cargo install --path packages/dna` in the root of
the repository.

[Get started](../../apps/web/src/content/docs/start.mdx) walks through a first store.

## What is here

| Folder | What it is |
| --- | --- |
| `src/` | The program, in Rust. Each folder is something that DNA does. [The design](docs/design.md) says how they fit |
| `client/` | The client for TypeScript and JavaScript, which starts the program by itself |
| [`examples/`](examples/) | Three small applications built on the client |
| [`docs/`](docs/) | The design, the plan, and [every decision](docs/decisions.md) with its reason |
| [`.agents/spec/`](.agents/spec/) | What the program must do |
| `tests/`, `benches/` | The tests, and what measures speed |

## Work on it

`cargo test` runs the tests of the program, and `pnpm test` here adds the client, the
examples and the dashboard. In the root of the repository, `pnpm check` is the quick look at format, lint and types, and `pnpm verify` runs
everything.
