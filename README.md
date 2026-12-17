# Datum Network Architecture

DNA is an architecture for information that is highly connected. Its unit, the datum, is a
concept: an identity, a type, and relations. DNA defines how datums are identified,
related, typed and viewed, and leaves their materialization to stores, so one network of
datums can span GitHub, Asana, Linear and a local database at the same time.

- [`spec.md`](spec.md): the specification (draft)
- [`apps/web/`](apps/web/): the documentation site, which explains the specification with figures and a slide deck. Run it with `pnpm install` and `pnpm web dev`.
- [`archive/`](archive/): the 2014 design notes and Meteor implementation

## Principles

1. A datum holds information about itself, and nothing more.
2. Relations are first-class.
3. Hierarchy is a viewpoint, not identity.
4. A datum's type comes from its owner, and consumers add their own.
5. Each fact has one home.

## Implementations

- [cynapse](https://github.com/cyberuni/cynapse): communication between agents.

## History

DNA began in 2014 as design notes and a Meteor package, after an earlier project,
AgileControl2008. The tag [`2014`](https://github.com/cyberuni/dna/tree/2014) preserves
that state. The specification was rewritten in 2026 from what cynapse learned while
implementing it.
