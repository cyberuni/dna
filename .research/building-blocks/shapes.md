# Five shapes for the same ten questions

Each question is from [questions.md](questions.md). "Run" is said where it was run.

- **(a)** Commands named `union`, `intersection` and `difference`, which take two lists. None exists.
- **(b)** More conditions in `dna datum search`, all in one flat row: `--on`, `--not-on`, `--without`, comparisons, and several values with a comma. None exists. Comparisons are decided (D242).
- **(c)** A small language, in which each part is a set and can stand inside another. Not in DNA. **All ten were run** with [prototype.py](prototype.py).
- **(d)** A question that is kept under a name. It adds no power of its own: it names what (a), (b) or (c) can say.
- **(e)** Pipes: DNA gives identities, and the shell combines them with `comm`. It works today for a person who knows `jq`. **Run** for "both", "either" and "one but not the other", in [compose.sh](compose.sh) C6.

| | Question | (a) | (b) | (c), as it was run | (e) |
| --- | --- | --- | --- | --- | --- |
| Q3 | How many of each meal? | No | No | `answer=yes \| count by meal` | Yes, with `jq` or `sort \| uniq -c` |
| Q4 | Said yes, and chose no meal? | No, a search is no list | `answer=yes --without meal` | `answer=yes but not has meal` | Yes |
| Q6 | On both mothers' lists? | `intersection hers his` | `--on hers --on his` | `on hers and on his` | Yes |
| Q8 | From family or work, but not abroad? | No | `from=family,work --without lives_in=Lima,Oslo` | `(from=family or from=work) but not (lives_in=Lima or lives_in=Oslo)` | Yes, four commands |
| Q11 | Bought A and B, but never C? | No | No, what was bought is on the orders | `(customer of product=@A and customer of product=@B) but not customer of product=@C` | A loop over the orders |
| Q32 | Blocked by a task that is not done? | No | No | `state=open and needs=(not state=done)` | A loop over the tasks |
| Q33 | Mine, and due by today? | No | `owner=@Ada due=..today --without state=done` | `owner=@Ada and due<=today and not state=done` | Only with `jq` on the dates |
| Q60 | In just one of two groups? | Three commands, with two lists made only for it | Two commands, and put together by hand | `(on choir or on orchestra) but not (on choir and on orchestra)` | Yes |
| Q85 | Board or trainers, but nobody suspended? | Two commands, with one list made only for it | `--on board,trainers --not-on suspended` | `(on board or on trainers) but not on suspended` | Yes |
| Q95 | Which ancestors do two people share? | No | No | `parent+ of @Xia and parent+ of @Wes` | No |
| | **One command or one question** | **1 of 10** | **5 of 10** | **10 of 10** | |

For all 68 questions that DNA does not answer in one command:

- (b), with columns beside what was found, opens 25. This was worked out from the needs of each question.
- (c) with the same comparisons and columns opens 43, because a part can stand in another, and because it goes over a link. With counting, any number of steps
  and a stretch of time it opens 63. 65 were run, and 62 of them give the whole answer. Three want a small sum besides.

## For whom

| | A person who types | An agent | A program |
| --- | --- | --- | --- |
| (a) | Easy to guess. Each step but the last needs a name or a list | Several calls, and litter in the store | The same |
| (b) | Best for the short ones. No quotes, no order | Good, and easy to describe as a tool | Good |
| (c) | Reads like a sentence. Has to be in quotes, and a mistake needs a good message | Best. One call, and the same words in the terminal and over MCP | A tree in JSON, with no text to put together |
| (d) | Best for the second time. One name | The same | The same |
| (e) | For people who live in a shell | Not over MCP | Has better ways already |

(e) also has three faults that one cannot see. A search gives 1,000 things at most, also with `--limit all`, and there is no way to go on (run, C17), so a difference that is
worked out outside is wrong without a word when the shell throws the note away. The two commands look at two moments. And DNA does not know what was asked, so it can neither explain nor keep it.
