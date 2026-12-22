# DNA

Read [`NORTH-STAR.md`](NORTH-STAR.md) before any work here. Run its drift check on every design and before
every commit that changes the model, a specification or the public interface.

- `spec.md` is the authority on the model. `vision.md` is the owner's account; do not reword the owner's words.
- Record each decision in `packages/dna/docs/decisions.md`: who decided, why, the alternatives, and what would
  change it. Never reuse a label. Never credit the owner with something they did not say.
- Behavior is specified with SDD v2 under `packages/dna/.agents/spec/`. No product code before its spec is ready.
- Folders are named for what DNA does, not for layers. The model depends on nothing outside itself. The database is
  an adapter behind a port.
- Prose is plain, with short sentences, no em dashes and one term per concept.
- `pnpm check` runs every check: format, lint, the Rust tests, the client, the examples, the dashboard in a browser, and the site.
- Site checks alone: `pnpm web test`, `pnpm web typecheck`, `pnpm web build`.
