# dna

DNA as one program: a store for datums, and every way into it. What DNA is, on one page: [the North Star](../../NORTH-STAR.md).

## Install

On Linux, or on macOS 15 or later:

```sh
curl -fsSL https://cyberuni.github.io/dna/install.sh | sh
dna --help
```

`dna update` gets the newest version.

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

To build it or change it, see [CONTRIBUTING.md](../../CONTRIBUTING.md).
