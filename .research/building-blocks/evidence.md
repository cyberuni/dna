# Evidence

"Read" means that the page was opened for this study. "Search result" means that only a summary of it was seen. "Run" means run with DNA 0.1.0 of `b480bbbf`.

## What was run on DNA: can an answer be used again?

[compose.sh](compose.sh) has each case.

| Case | What was tried | What came of it |
| --- | --- | --- |
| C1 | A list as a condition of a search: `job=baker dna:set=@hers` | "0 things or notes fit". Nothing says that a search cannot ask this. A person reads it as "none" |
| C2 | Make a view that includes the list, and search in the view | Works. It is an intersection |
| C3 | Show one list in a view that includes the other | Works, and is an intersection of two lists. The answer adds that the list has items outside |
| C4 | A view that includes both lists | Works, and is a union. The two lists themselves are in the answer too |
| C5 | A view that includes both lists and excludes one | No difference: who is on both stays. That is meant (D173) |
| C6 | `--format json`, `jq` and `comm` | "Both", "either" and "one but not the other" work |
| C7, C8 | Put what a search found on a list | Works, by identity. The list does not follow when a new baker comes |
| C9 | Identities on standard input | No command takes them |
| C10 | A request inside a request | Refused: "expected a string" |
| C11 | `members` with `without` a membership in another list | Works, and is a difference. Only as a raw request |
| C12 | `or`, `not`, comparisons in a search | `or` and `not` do not exist. Comparisons are refused with "a later DNA will have" |
| C13 | How many | No option. `--limit 1` gives `found_count` |
| C14 | Up the field `parent` only, over any number of steps | Not possible. `steps` goes both ways, so it gives a brother too |
| C15 | A view as a list | Can be an item. `list show` of a view is refused |
| C16 | A request kept as a text in a fact, and run through the shell | Works, with the identity of each field put in by hand |
| C17 | 1,200 things that fit | 1,000 come back with `--limit all`, with a note |

So DNA has a union and an intersection, hidden in views, and a difference, hidden in a request. Each has another form and takes another kind of input.
And to get the first two, one has to record a new view, with a name, only to ask.

## E1. Closed: each result can be the input of the next

- C. J. Date, [SQL and Relational Theory, chapter 6](https://www.oreilly.com/library/view/sql-and-relational/9781449319724/ch06s02.html) (search result): each operation takes relations and gives a relation, and that is why one can stand in another, as in arithmetic.
- [jq manual](https://jqlang.org/manual/) (read): "every filter has an input and an output", and `|` feeds one into the next.
- [McIlroy's memo of 1964](https://www.nokia.com/bell-labs/about/dennis-m-ritchie/mdmpipe.html) (search result): programs to be coupled like garden hose.
- [Milewski on category theory](https://bartoszmilewski.com/2014/11/04/category-the-essence-of-composition/) (read): "the essence of a category is composition". Its two laws are that grouping does not matter, and that there is a step that does nothing. And a good part shows little outside for what it holds inside: "Their surface area has to increase slower than their volume."

## E2. Complete: a small set from which the rest can be built

- [Codd's theorem](https://en.wikipedia.org/wiki/Codd%27s_theorem) (search result): choosing rows, choosing columns, product, union and difference say all that first-order logic can say about tables. What can say as much is called relationally complete. Counting, sums and "any number of steps" are **not** in it.
- [Relational algebra](https://en.wikipedia.org/wiki/Relational_algebra) (read): intersection is defined by union and difference, so it is a convenience.
- [SQLite's recursive queries](https://www.sqlite.org/lang_with.html) (read): any number of steps, with `UNION` to end in a circle. The recursive part may hold no count, and stand once only. DNA stands on SQLite, so this rule is also a limit for it.
- Date and Darwen on [Tutorial D](https://www.dcs.warwick.ac.uk/%7ehugh/TTM/APPXA.pdf) (search result): a small core below, and more words above it that are short for combinations. "Not meant to be minimal in any sense."

## E3. Too few blocks

- [GitHub's search of issues](https://blog.github.com/developer-skills/application-development/github-issues-search-now-supports-nested-queries-and-boolean-operators-heres-how-we-rebuilt-it/) (read) was a flat row of conditions that all had to fit. People asked "repeatedly, for nearly a decade" for either-or. In 2021 a comma for labels was added, which was not enough. In 2025 the parser was rebuilt to give a tree. Nesting stops at five levels, which interviews showed to be enough.
- [Entra ID](https://learn.microsoft.com/en-us/entra/identity/users/groups-dynamic-rule-member-of) (read): a group by rule could use other groups, but `memberOf` "couldn't be combined with other rules or operators", and such a group could not define another. This preview ended in November 2026 and was replaced.
- [Zotero](https://forums.zotero.org/discussion/78233/bug-with-chaining-saved-searches) (read): a search is "all of" or "any of". For "(A or B) and (C or D)" one saves searches and uses them in others, and three in a chain gave an error. So names stood in for brackets.
- [Notion](https://developers.notion.com/reference/post-database-query-filter) (read): filters nest two levels deep.
- [Jira](https://community.atlassian.com/forums/Jira-questions/How-to-write-JQL-that-checks-if-a-linked-issue-e-g-quot-blocks/qaq-p/3248166) (search result): cannot ask for issues blocked by one that is not done, which is Q32. People buy an add-on for it, whose functions [do not nest either](https://community.atlassian.com/forums/Jira-questions/Does-ScriptRunner-Enhanced-Search-support-nested-issueFunctions/qaq-p/1289264).

## E4. Too many, or parts that do not fit

- ["Against SQL"](https://www.scattered-thoughts.net/writing/against-sql) (read in a [copy](https://blogs.mccue.dev/blogs/scattered-thoughts.net/against-sql.html)): SQL has many words, but a part cannot always stand for another of the same kind, and naming a part is hard. So people repeat themselves, over hundreds of lines.
- [Google's pipe syntax for SQL](https://research.google/pubs/sql-has-problems-we-can-fix-them-pipe-syntax-in-sql/) (search result): SQL has a "rigid and arbitrary" order of clauses. It is mended with steps that follow each other.
- [Excel's LAMBDA](https://www.microsoft.com/en-us/research/blog/lambda-the-ultimatae-excel-worksheet-function/) (read): for decades one could not name a formula and use it with other values. With the name came all of programming, also what never ends.
- [CEL](https://github.com/google/cel-spec) (read) went the other way on purpose: "evaluates in linear time, is mutation free, and not Turing-complete".

## E5. Names

- [A view in PostgreSQL](https://www.postgresql.org/docs/current/sql-createview.html) (read): "the query is run every time the view is referenced". It can stand wherever a table can.
- [A materialized view](https://www.postgresql.org/docs/current/rules-materializedviews.html) (read): keeps the result. "Often much faster", and "not always current". It keeps the question as well, to be able to refresh.
- [Rules in Datomic](https://docs.datomic.com/query/query-data-reference.html) (read): named parts of a question, "reusable, and also composable". The [same question works on any point in time](https://docs.datomic.com/reference/filters.html), because the time is chosen beside the question (read).
- [TiddlyWiki](https://tiddlywiki.com/static/Shortcut%2520Filter%2520Run%2520Prefix.html) (read) is near to DNA: everything is a tiddler. Its filters give titles, and runs of a filter are added, removed or fed on by a sign before each. A filter [can use another](https://tiddlywiki.com/static/subfilter%2520Operator.html). The signs `+ - ~ = =>` show what to avoid: they are short, and nobody can guess them.
- Guy Steele, [Growing a Language](https://www.cs.virginia.edu/~evans/cs655/readings/steele.pdf) (search result): start small, and let the words that people make look like those that were there.

## E6. Names that go in a circle

- [Soufflé](https://souffle-lang.github.io/rules) (read), on "A is what is not in B, and B is what is not in A": "Such circular definitions are forbidden." The rule is called stratification: put the names on floors, and "not" may only look at a lower floor.
- [Lecture on Datalog](https://pages.cs.wisc.edu/~paris/lecture-notes/lecture10.pdf) (search result): the other way is a third answer, "unknown".
- [Excel](https://support.microsoft.com/en-us/excel/remove-or-allow-a-circular-reference-in-excel) (search result) warns, and names the cells.
- D173 tried views that take out "whatever is in that one": 904 of 4,096 small worlds had no answer.

## The sources of the questions

Seven of the pages behind [questions.md](questions.md) were opened: those of weddingwire, todoist (the inspiration page), the Obsidian thread on novels, ineswrites, the techcommunity thread on two lists,
the Gramps thread on marriage, and the examples of Wikidata. The other links rest on the summary of a search. Q24, Q25 and Q22 are close to the words of the thread. Others are the form of a tool's feature, turned into a question.

## Not found

- How often people ask questions that need either-or or not, in numbers. The hundred questions are one person's sample.
- A source that says how many people use brackets in a search. GitHub's interviews are the nearest.
