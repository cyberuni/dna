# Work on DNA

You need [Rust](https://rust-lang.org/tools/install/), a C compiler, Node and [pnpm](https://pnpm.io/installation). Run these in the root of the
repository:

| Command | What it does |
| --- | --- |
| `pnpm install` | Gets what the client, the dashboard's tests and the site need |
| `pnpm build` | Builds everything: `dna` in `packages/dna/target/release`, and the site in `apps/web/dist` |
| `cargo install --path packages/dna` | Builds `dna` from your copy, and puts it in `~/.cargo/bin` |
| `pnpm check` | The quick look: format, lint and types |
| `pnpm test` | Every test |
| `pnpm verify` | Everything, as GitHub runs it. Run it before a pull request |

[`NORTH-STAR.md`](NORTH-STAR.md) says what DNA is and is not. [`AGENTS.md`](AGENTS.md) has the rules for changes, for people and agents alike.
