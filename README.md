# Datum Network Architecture

What DNA is, on one page: [the North Star](NORTH-STAR.md).

DNA is a way to remember anything about the world as a network. It began as a tool for writing
fiction, where each character, relationship and event was a datum, and a story was built by connecting
them. Everything in DNA is a datum, and anything can be attached to a datum by attaching another datum.
A datum never changes. What it means now, or meant at an earlier point, is a question asked of the
network, which can span GitHub, Asana, a manuscript and DNA's own store at the same time.

- [`spec.md`](spec.md): the specification (draft), with its principles
- [`vision.md`](vision.md): the owner's account of what DNA is for, and the analysis behind
  the specification
- [`apps/web/`](apps/web/): the documentation site, which explains the specification with
  figures and a slide deck. Run it with `pnpm install` and `pnpm web dev`.
- [`.research/`](.research/): research behind the specification
- [`archive/`](archive/): the 2014 design notes and Meteor implementation

## Implementations

- [cynapse](https://github.com/cyberuni/cynapse): communication between agents, an
  application on DNA.

## History

DNA began as a way to hold the material of fiction while writing it. In 2014 it became
design notes and a Meteor package, after an earlier project, AgileControl2008. The tag
[`2014`](https://github.com/cyberuni/dna/tree/2014) preserves that state. The specification
was rewritten in 2026, first from what cynapse learned while implementing it, then from the
owner's original vision.
