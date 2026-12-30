# Everyday questions and building blocks (December 2026)

## Question

1. Which everyday questions can DNA not answer, when the questions come from outside of DNA?
2. What are the right building blocks for asking, combining and naming, so that people can build what nobody planned?

## Why

An earlier study, on set theory (branch `research/set-theory`), found no use for commands for union, intersection or difference. The owner, on 2026-12-29:

> I'm not too sure about that. That could be a context biased because we think within the box.

> When we provide the right building blocks, the system can be used in many other ways as the user needed. That's essentially how math and programming works, right? We just define the language and syntax and let people do things.

## Method

1. One hundred questions were written and committed before DNA was read: [questions.md](questions.md).
2. Each was tried on small stores: [trial.sh](trial.sh), and how it was judged: [trial.md](trial.md).
3. What the answer of one command can be used for in the next: [compose.sh](compose.sh).
4. A small language for questions was built as a trial, outside of DNA, and run on the same stores: [prototype.py](prototype.py) with
   [questions-in-blocks.txt](questions-in-blocks.txt).
5. Five shapes were compared on ten questions: [shapes.md](shapes.md).
6. Other systems were read for what makes blocks enough: [evidence.md](evidence.md).

## Scope

In: asking, combining what was found, and giving it a name. Out: recording, the choice of a language for functions
([dna#187](https://github.com/cyberuni/dna/issues/187), [dna#189](https://github.com/cyberuni/dna/issues/189)), speed.
