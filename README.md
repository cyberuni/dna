<img src="apps/web/public/favicon.svg" alt="" width="96" height="96">

# Datum Network Architecture

What DNA is, on one page: [the North Star](NORTH-STAR.md).

**DNA is a database with one building block, the datum. A person is a datum, an event is a datum, and so is the
connection between them. You can say more about any of them, at any time, by connecting a new datum to it.**

A datum is a piece of information, such as a single fact or a whole chapter. It can hold a value, point to other
datums, and say how it relates to each. It never changes, so you can still ask what was true before.

DNA began as a tool for writing fiction, where each character, relationship and event was a datum, and a story was
built by connecting them. DNA is designed to span GitHub, Asana, a manuscript and DNA's own store at the same time. Today it holds DNA's own
store, and an example reads issues from GitHub.

## Use it

[`packages/dna`](packages/dna/) is DNA as one program, `dna`, built in Rust: a command line, a local service, an endpoint for
agents over MCP, a GUI, and a client for TypeScript. Install it on Linux, or on macOS 15 or later:

```sh
curl -fsSL https://cyberuni.github.io/dna/install.sh | sh
```

[Get started](apps/web/src/content/docs/start.mdx) walks through a first store, and the [examples](packages/dna/examples/) show agents talking, a story, and work on GitHub. The pages link to each other as
on [the site](https://cyberuni.github.io/dna/), so read them there.

## What is here

- [`spec.md`](spec.md): the specification (draft), with its principles
- [`vision.md`](vision.md): the owner's account of what DNA is for, and the analysis behind
  the specification
- [`apps/web/`](apps/web/): the documentation site, which explains the specification with
  figures and a slide deck. Read it at <https://cyberuni.github.io/dna/>, or run it with `pnpm install` and `pnpm web dev`.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): how to build, test and change DNA
- [`.research/`](.research/): research behind the specification
- [`archive/`](archive/): the 2014 design notes and Meteor implementation

## Implementations

- [`packages/dna`](packages/dna/): the store and every way into it.
- [cynapse](https://github.com/spikyuni/cynapse): a communication network for agents and people. It works on a store of its own, and moving it
  to DNA is planned.

## History

DNA began as a way to hold the material of fiction while writing it. In 2014 it became
design notes and a Meteor package, after an earlier project, AgileControl2008. The tag
[`2014`](https://github.com/cyberuni/dna/tree/2014) preserves that state. The specification
was rewritten in 2026, first from what cynapse learned while implementing it, then from the
owner's original vision.

## License

[MIT](LICENSE)
