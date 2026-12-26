# The DNA portal (draft)

A website in which a person manages everything in their DNA store. It will replace the dashboard of `dna open`.
This is a draft to click through. It works on made-up data in the browser's memory and talks to no DNA.
Reloading starts again. The design and its open questions are in
[issue 107](https://github.com/cyberuni/dna/issues/107).

The specification of the first portal is in `.agents/spec`. It is small on purpose. What is left for later is listed
there under Later.

## Start it

From the root of the repository, after `pnpm install`:

```sh
pnpm portal start
```

It opens in the browser. Add `?empty` to the address to see a store with nothing in it.

One list, Seed catalogue, has 100,000 items.

Restoring, and erasing a whole thing, ask for a code from the terminal. The draft has no terminal, so the dialog shows a sample.

## Other commands

| Command | What it does |
| --- | --- |
| `pnpm portal test` | The flows, in a DOM |
| `pnpm portal test:watch` | The same, again on each change |
| `pnpm portal coverage` | The tests, with what they reach |
| `pnpm portal storybook` | Each page and part on its own, at http://localhost:6006 |
| `pnpm portal build-storybook` | Storybook as files |
| `pnpm portal typecheck` | The types |
| `pnpm portal build` | The files that DNA's service would serve, in `dist` |

## Where things are

`src/dna` is the only way the portal gets and changes data. It has one function for each command of DNA, such as
`datumShow` and `factChange`. Today it holds sample data. Later each function asks DNA through the TypeScript
client, and nothing outside that folder changes. A test keeps it so.

The other folders are named for what a person does there: `search`, `datum`, `lists`, `views`, `log`, `store`.

## Requests and commands

Each request that the portal makes of DNA stands for one command. `src/dna` names its functions after them.

| Request | Command | Function |
| --- | --- | --- |
| The newest, and a search | `datum`, `datum search` | `datum`, `datumSearch` |
| Show, add, remove and erase a thing | `datum show`, `add`, `remove`, `erase` | `datumShow`, `datumAdd`, `datumRemove`, `datumErase` |
| Add, change, correct and remove a fact | `fact add`, `change`, `correct`, `remove` | `factAdd`, `factChange`, `factCorrect`, `factRemove` |
| The lists, and one list | `list`, `list add`, `remove`, `show`, `change`, `move` | `list`, `listAdd`, `listRemove`, `listShow`, `listChange`, `listMove` |
| The views | `view list`, `add`, `change`, `remove` | `viewList`, `viewAdd`, `viewChange`, `viewRemove` |
| The log | `log` | `log` |
| The first person | `init` | `init` |
| The store | `store show`, `check`, `backup`, `restore` | `storeShow`, `storeCheck`, `storeBackup`, `storeRestore` |

## Packages, and why

The portal itself has two, so that the files stay small.

| Package | Why |
| --- | --- |
| `react`, `react-dom` | Settled for the portal |

The rest only build and test it, and none of them ends up in the built files.

| Package | Why |
| --- | --- |
| `vite`, `@vitejs/plugin-react` | Settled. Builds and serves the portal |
| `typescript`, `@types/react`, `@types/react-dom` | Types |
| `vitest`, `@vitest/coverage-v8` | Runs the tests, and says what they reach |
| `jsdom` | A browser's page for the tests |
| `@testing-library/react`, `/dom`, `/user-event`, `/jest-dom` | Uses the portal in a test as a person does, by names and keys |
| `storybook`, `@storybook/react-vite` | Shows each page and part on its own. Telemetry is off |
| `@storybook/addon-a11y` | Checks each story for trouble with access |
