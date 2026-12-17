# Datum Network Architecture

DNA is a way to remember anything about the world as a network of facts. It began as a tool
for writing fiction: each character, relationship, event and change was a datum, and a story
was built by connecting them. Its unit, the datum, has an identity, a series of values that
are never modified, a type, and relations. Events join datums in named roles, facts
accumulate in world time, and corrections happen in author time. DNA leaves materialization
to stores, so one network of datums can span GitHub, Asana, a manuscript and a local database
at the same time.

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
