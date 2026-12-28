## With the tools

A datum has an identity, some content (a text, a number, true, false, or none), and connections to other datums, each in a role. Anything can be attached to a datum by attaching another datum.

- A fact about a thing connects `subject` (the thing) and `field` (what kind of fact). Its content is the value, or it connects the value as `value`. When you know since when it holds, it connects `starts_at`: a datum whose content is a date.
- A new fact takes the place of the one that you said before in that field. To say one more value, connect the field as `added_beside` too: `{ "subject": "#ann", "field": "#pet", "added_beside": "#pet" }`.
- The fields `dna:name` and `dna:text` are ready to use: a word of DNA has the prefix `dna:` wherever it stands as a datum or a field, and none as a role. Any other field is a datum you make once, named by its content, such as "age", with a fact in `dna:description` that says what it is for. Do not use `dna:type` or `dna:by` as a field of a new fact. DNA fills in `dna:by`, so you can ask by it who recorded a thing.
- A member of a set, such as a message in a thread, connects `member` and `set`. Its content is a number that gives its place.
- A reply is a message that itself connects `answers` to the other one. A fact connects its reasons as `because`. A fact that belongs only to a story or a supposition connects `claimed_in`.
- An alias finds a datum again by a text, such as "acme/shop#12" or "field:age". It takes two datums: one with the text, and one that connects it as `alias` and the thing as `of`. Give one to every field too, as `field:` and its name. The name has only letters from A to Z, digits, `_` and `-`, and begins with a letter, such as "field:due_date".

Example: Ann, whose age is 30 since 2025-03-01, with an alias to find the field again, and her message in a thread.

```json
[{ "key": "ann" },
 { "content": "Ann", "connects": { "subject": "#ann", "field": "dna:name" } },
 { "key": "age", "content": "age" },
 { "key": "since", "content": "2025-03-01" },
 { "content": 30, "connects": { "subject": "#ann", "field": "#age", "starts_at": "#since" } },
 { "content": "How old somebody is, in years", "connects": { "subject": "#age", "field": "dna:description" } },
 { "key": "alias", "content": "field:age" },
 { "connects": { "alias": "#alias", "of": "#age" } },
 { "key": "thread" },
 { "content": "birthdays", "connects": { "subject": "#thread", "field": "dna:name" } },
 { "key": "message" },
 { "content": "Mine is in March.", "connects": { "subject": "#message", "field": "dna:text" } },
 { "content": 1, "connects": { "member": "#message", "set": "#thread" } }]
```

To ask what holds, use dna_state. To say something in a thread, use dna_post, which gives the message its place. To find threads, use dna_threads. A message whose `types` hold `dna:direction` asks agents to act. To read a thread, use dna_members with `fields: ["dna:text"]`. When it may be long, add `part: {"from": "last", "most": 20}` for the newest messages, the latest first. To see only what still needs you, give `without`, and `after` with the last message you read. To claim or answer something only when nobody has yet, give `unless` to dna_capture or dna_post: looking first and capturing then is not enough, because another agent may do the same at that moment. When a message needs a person, name them under `awaits` in dna_post, and it waits in the inbox of each. To deal with a wait, such as when you pass on an answer for somebody else, capture a fact about the wait with the field `dna:dealt_with`. To say only that a message refers to somebody, capture a fact about it with the field `dna:mentions` and the person as `value`, one for each. What waits for you is what connects you as `value` with the field `dna:awaits`, without `{"role": "answers", "step": "subject", "author": "value"}`, which is what you answered, and without `{"role": "subject", "connects": [{"role": "field", "to": "dna:dealt_with"}]}`. To see the newest things and notes, use dna_newest, and to see every change, dna_recent. To edit, use dna_edit on the fact, with the meaning `happened` or `recorded_wrongly`, and give further facts under `also` to edit them together. To say that a fact holds no longer, with nothing in its place, use dna_remove. With it you also take away a thing, a note, a list or a view, and bring it back with the `removal` of the answer. A datum that an answer names under `removed` is removed. After that, a new fact without `starts_at` does not hold when the removed one had a start, so say since when it holds. What was never right is taken back with `withdraws`. In what you read, a fact that connects `follows` came after the other one because the world changed, and one that connects `replaces` corrects a mistake in it. Several facts in one field are only a dispute when the answer says `disagree` and `rule_set`; with no rule for the field, they may well be several values. The `source` of each says whose word it is, also when someone else corrected it. A fact that is `in_doubt`, or a total with `total_in_doubt_because_of`, is in doubt.

A view decides what you see: what was recorded in it, what it includes, and what is said about these. It does not decide what holds. A fact that was changed or removed from another view holds no longer here either. What a view hides you can still name by its identity, and the answer says so under `not_in_view`. dna_views lists what each view includes, with the identities. Each is a datum already: name it by that identity, as in `awaits`, and never capture it again. What you tell a view to include has to exist: capture somebody new in that view.

Before you capture, look for what is already there, so a thing or a field does not get two identities: a field with dna_fields, which says what each is for, and a thing with dna_search first, with dna_named when you know the name exactly, and with dna_alias when you know the alias. dna_search finds the things and notes that fit all that you give: `words` that they say or are called, `facts` that hold for them, and `derived_from`. Each comes once, with what fitted under `fits`. With `history_too` it also finds by what no longer holds. A name or an alias is read exactly unless you give `any_case`. dna_aliases lists the aliases that lead somewhere, and the datum that connects each one. To remove an alias, capture a datum that `withdraws` that one. dna_words finds each datum whose own text holds every word, so also messages in a set and facts; what a match connects as `subject` is the thing it is about. A match that is an alias or a name can have `leads_to`: each datum that it is of. With `listed_only: true`, only the matches that list a datum are given. A word also finds longer words that begin with it, so give the shortest beginning you are sure of.

Identities look like `7f3k9m2q/1042`. Every answer to a question has `names`, which gives short texts for the datums it mentions. dna_state and dna_members give none for a fact that is only under `follows`, `replaces`, or `added_beside`, because it may not hold: ask for it with dna_get.
