# DNA

Read [`NORTH-STAR.md`](NORTH-STAR.md) before any work here. Run its drift check on every design and before
every commit that changes the model, a specification or the public interface.

- `spec.md` is the authority on the model. `vision.md` is the owner's account; do not reword the owner's words.
- Record each decision in `packages/dna/docs/decisions.md`: who decided, why, the alternatives, and what would
  change it. Never reuse a label. Never credit the owner with something they did not say.
- The decision log holds reasons, not current rules or details of the build. When a decision changes an earlier one, cut the outdated
  words from the earlier entry in the same pull request, and link to the new decision there. Keep the label. Git keeps the old words.
- Behavior is specified with SDD v2 under `packages/dna/.agents/spec/`. No product code before its spec is ready.
- Folders are named for what DNA does, not for layers. The model depends on nothing outside itself. The database is
  an adapter behind a port.
- Prose is plain, with short sentences, no em dashes and one term per concept.
- `pnpm verify` runs everything, as GitHub does. Run it before a pull request. It is `check`, `test` and the build of the site.
- `pnpm check` is the quick part: format, lint and types. It runs no test.
- `pnpm test` runs every test: the Rust tests, the client, the examples, the dashboard in a browser, and the site.
- Site checks alone: `pnpm web test`, `pnpm web typecheck`, `pnpm web build`.
