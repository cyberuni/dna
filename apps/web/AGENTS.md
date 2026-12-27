# AGENTS.md

Guidance for the documentation site.

## What this is

`@cyberuni/web` is the Astro and Starlight site that explains DNA. `.github/workflows/deploy-docs.yml`
publishes it (D100), to two addresses (D161):

| Address | Shows | Published from |
| --- | --- | --- |
| <https://cyberuni.github.io/dna/> | the released version | the branch `released-site`, or `main` until release 0.2.0 |
| <https://cyberuni.github.io/dna/next/> | the next version, with a banner that says so | `main` |

`src/lib/next.ts` makes the banner, so no page mentions it. The build fails for a page named `next`. How a release starts the branch
`released-site`, and how a text on it is mended, is in [`design.md`](../../packages/dna/docs/design.md).

`base` is `/dna`, so the dev server also serves pages under that prefix
(`http://localhost:4321/dna/`), not at the root.

## Commands

Run these from the repository root.

```sh
pnpm web dev        # run the site locally
pnpm web build      # production build; also validates every internal link
pnpm web typecheck  # astro check
pnpm web test       # vitest over src/**/*.test.ts
```

## Where each fact lives

`spec.md` at the repository root is the authority on DNA. The site explains it and links to it. Do not
restate a rule here in a way that could drift from the specification: change `spec.md` first, then the
page.

Research findings live in `.research/`. A page may summarise a conclusion and must link to it.

## Playbooks

A playbook in `src/content/docs/playbooks/` shows how to do one thing that people need, from an empty start to a result they can use.
Begin with the need. Run every command on a new store first, and show only answers that it gave. Say what DNA cannot do yet.

## The pages on the commands

`using/command-line` says what all commands share, and each group gets a page of its own in `src/content/docs/commands/`. Until then it is on
`commands/others`. Never write a table of options by hand. A page holds it between two comments, such as `{/* options of dna fact add */}` and
`{/* end of options */}`. `pnpm --filter @cyberuni/dna options` fills them from the help of the program, and a test of the program
(`packages/dna/src/cli/options.rs`) fails when they are out of date. For a new page, add its group to `GROUPS` there.

When a heading of `using/command-line` moves to another page, name it in `src/lib/moved.ts`, so that links to it go on working.

## The reading order

`src/lib/reading-order.ts` lists every page. The sidebar and `llms.txt`, the index for agents, are made from it, and a test fails for a
page that it does not name. In `llms.txt` each page is described by its own `description`.

## Links

Astro does not add `base` to links written in Markdown. Write every internal link with the base
included, such as `/dna/concepts/datum/`. The build fails on a broken internal link or anchor.

## Figures

Every figure is drawn from data, by one of these components.

| Component | Draws |
| --- | --- |
| `DatumGraph.astro` | A graph of datums and relations, as static SVG |
| `RootedTree.astro` | The tree a reader gets by starting from one datum of a graph |
| `DatumCard.astro` | The parts of one datum |
| `Deck.astro`, `Slide.astro` | A slide deck inside a page |
| `SequenceDiagram.astro` | Who sends what to whom, from top to bottom |
| `Terminal.astro` | A terminal screen, from text |
| `AppWindow.astro` | A screen of a proposed app |
| `LineChart.astro`, `RangeChart.astro`, `BarChart.astro` | Measurements, with their numbers as a table |

The graphs are defined once in `src/lib/examples.ts` and imported by each page that shows them. To add
a figure, add a graph there, add it to the `graphs` record, and run the tests.
`src/lib/examples.test.ts` checks every graph for nodes, labels and regions that overlap or leave the
canvas, so coordinates can be placed by hand.

Logic lives in `src/lib/<name>.ts` as a pure module with its own tests. A `.astro` component only
renders. A page that embeds a component must be `.mdx`.

The measurements are in `src/lib/performance.ts`, each with how it was made. Never draw a number that was not measured.

## The cynapse pages

`src/lib/cynapse.ts` holds the 25 use cases, `src/lib/cynapse-terminals.ts` the terminal screens, and `CynapseScreen.astro` the app
screens. Every screen says "Proposed". A test compares the marks with `.research/cynapse-on-dna/goals.md`, so change both when the trial is
run again.

## Pictures of the dashboard

`pnpm web pictures` takes them, in light and dark, from a store it makes up. Run it again when the dashboard changes, after
`cargo build` in `packages/dna`. Never take a picture of a real store.

## The icon

`public/favicon.svg` is the one drawing. `packages/dna/src/browse/icon.svg` is the same file, for the dashboard, and a test
compares them. `public/apple-touch-icon.png` and `public/social.png` are pictures of it: make them again when it changes.

## Starlight styles reach into components

Starlight gives every element that follows a sibling inside page content a top margin. Put the class
`not-content` on a component's root element to opt its children out, then set the spacing in the
component's own styles.
