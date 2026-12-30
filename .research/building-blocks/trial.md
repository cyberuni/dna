# How DNA answers the hundred questions

Run on 2026-12-29 with `trial.sh`, with DNA 0.1.0 as built from the branch of the new commands (`b480bbbf`). Ten small stores, one for each use, were filled in
the way that the help of DNA suggests: a thing for each person, order or scene, a field for what is said of it, a list for a group.

## How it was judged

- **One.** One command, and its rows are the answer.
- **By hand.** One or more commands, and then a person or a program does the rest: reads down a table, counts, compares two answers. **1** means one table, and **2** two commands or more.
- **Raw.** Only `dna request` gives it.
- **No.** Not without reading thing after thing, for as many steps as there are.

No field was recorded only to make a question easy. That is a judgement, and another person may record in another way. A group that is
recorded as a fact, such as `sings_in=@choir`, turns Q6, Q46 and Q58 into one command each. "Missing" names abilities, which
[the conclusion](conclusion.md#what-is-missing) explains.

| Way | Questions |
| --- | --- |
| One | 32 |
| By hand | 63, of which 36 from one table and 27 from two commands or more |
| Raw | 3 |
| No | 2 |

For Q19, Q29, Q52, Q73, Q91 and Q92 one raw request gives the answer too, with `without` in the request `members`.

| | Question | Way | Commands that were run | Missing | Remark |
| --- | --- | --- | --- | --- | --- |
| Q1 | Who has not answered the invitation yet? | One | `list show guests --without answer` |  |  |
| Q2 | How many people are coming, plus-ones counted? | By hand, 1 | `list show guests --field answer --field plus_ones` | add up, arithmetic |  |
| Q3 | How many of each meal do we order? | By hand, 1 | `list show guests --field meal` | add up |  |
| Q4 | Who said yes but did not choose a meal? | By hand, 1 | `datum search answer=yes`; `list show guests --without meal --field answer` | but not |  |
| Q5 | Who sits at table 4, and what does each of them eat? | By hand, 1 | `datum search table=4`; `list show guests --field table --field meal` | columns |  |
| Q6 | Who is on my mother's list and also on his mother's list? | By hand, 2 | `list show my-mothers-list`; `list show his-mothers-list` | on a list |  |
| Q7 | Who gave us a present and has not been thanked? | By hand, 1 | `list show guests --field present --without thanked` | but not |  |
| Q8 | Everyone from my family or from work, but not those who live abroad. | By hand, 1 | `list show guests --field from --field lives_in` | but not, either |  |
| Q9 | What have we spent so far, and what is left of the budget? | By hand, 1 | `list show spending --field cost` | add up, arithmetic |  |
| Q10 | Who changed their answer since we gave the caterer the number? | By hand, 1 | `log --since "$POINT"` | a stretch of time | Every change of the store since then, to be sifted. |
| Q11 | Which customers bought A and B but never C? | By hand, 1 | `list show orders --field customer --field product` | but not, over a link |  |
| Q12 | Which customers have not ordered for six months? | By hand, 2 | `list show orders --field customer --field date`; `list show customers` | but not, on a list, over a link, compare |  |
| Q13 | What is low in stock and not yet reordered? | By hand, 2 | `list show products --field stock --field reorder_at`; `datum search "reorders=@Tea"` | but not, over a link, compare |  |
| Q14 | What sold best last month? | By hand, 1 | `list show orders --field date --field product` | compare, add up |  |
| Q15 | What did this customer buy, newest first? | By hand, 1 | `datum search customer=@Kim`; `list show orders --field customer --field product` | columns | The search gives the orders, and not what is in them. |
| Q16 | Which products come from the supplier that is closing? | One | `datum search supplier=@Eastwind` |  |  |
| Q17 | Which orders are paid but not sent? | By hand, 1 | `list show orders --without sent --field paid` | but not |  |
| Q18 | What did this cost before we raised the price? | One | `fact show Tea price --history` |  |  |
| Q19 | Which products have never been sold? | By hand, 2 | `list show products`; `request: members without` | but not, on a list, over a link |  |
| Q20 | Who entered this price, and when? | One | `fact show Tea price` |  |  |
| Q21 | Which characters are in which scenes? | One | `list show scenes --field cast` |  |  |
| Q22 | Which scenes discuss the Sword of Sundering? | One | `datum search features=@Sword` |  |  |
| Q23 | Which characters come from the Gloomwood? | One | `datum search comes_from=@Gloomwood` |  |  |
| Q24 | Who is at the castle on the night of the fire? | One | `datum search is_at=@Castle --at 1402-05-03` |  | When the places were recorded with `--since`. |
| Q25 | What happens at the harbor, in order of time? | By hand, 1 | `datum search place=@Harbor`; `list show scenes --field place --field day` | compare |  |
| Q26 | How does her goal change from book to book? | One | `fact show Mara goal --history` |  |  |
| Q27 | In which scenes are Mara and Tobin together? | One | `datum search cast=@Mara cast=@Tobin` |  |  |
| Q28 | What does Mara believe that is not true? | By hand, 2 | `fact show Mara believes`; `datum search is_true=false` | over a link |  |
| Q29 | Which named characters appear in no scene? | By hand, 2 | `list show characters`; `request: members without` | but not, on a list, over a link |  |
| Q30 | What do I know about this character, all in one place? | One | `datum show Mara` |  |  |
| Q31 | Which open tasks has nobody touched for 30 days? | By hand, 2 | `list show tasks --without state=done`; `log --since 2026-11-29 --limit 3` | but not, a stretch of time | Not judged by its rows, since a new store was recorded today. |
| Q32 | Which tasks are blocked by a task that is not done? | By hand, 1 | `list show tasks --field state --field needs` | but not, over a link |  |
| Q33 | What is mine, and overdue or due today? | By hand, 1 | `datum search owner=@Ada`; `list show tasks --field owner --field due` | but not, compare |  |
| Q34 | What was assigned to Ana in the spring? | By hand, 1 | `datum search owner=@Ana --history` | a stretch of time |  |
| Q35 | Which tasks moved from one person to another? | By hand, 1 | `log --limit 6` | a stretch of time |  |
| Q36 | Which work tasks have no date? | One | `list show Work --without due` |  | The list also holds other lists, and these are shown too. |
| Q37 | Everything under Work, except routine and appointments. | By hand, 2 | `list show Work --depth 3`; `datum --view focus` | but not, on a list, either | A view with these lists, made for the question. The lists themselves are in the answer. |
| Q38 | Which tasks have no owner? | One | `list show tasks --without owner` |  |  |
| Q39 | Why did we decide this, and who decided? | One | `datum search sqlite`; `datum show "Use SQLite"` |  | By its name. By a word, a search comes first. |
| Q40 | What must be done first, before we can release, all the way down? | Raw | `datum show release`; `request: steps` | over a link, any number of steps |  |
| Q41 | When was the last dose, and how much? | By hand, 2 | `datum search given_to=@Lea medicine=@Ibuprofen --limit 1`; `datum show dose-3` | compare, columns |  |
| Q42 | Which vaccines are due, and for whom? | By hand, 1 | `list show vaccines --field vaccine --field for --field due` | but not, compare, columns |  |
| Q43 | How many times did she have a fever this winter? | By hand, 2 | `datum search who=@Lea symptom=fever`; `datum show ill-1` | compare, add up |  |
| Q44 | What did he take in the two days before the rash? | By hand, 1 | `list show doses --field given_to --field medicine --field taken` | compare, columns |  |
| Q45 | Who in the family is allergic to penicillin? | One | `datum search allergic_to=penicillin` |  |  |
| Q46 | Which of my medicines are also on the list of those to avoid with grapefruit? | By hand, 2 | `list show my-medicines`; `list show avoid-with-grapefruit` | on a list |  |
| Q47 | What did the doctor say about the knee, and which doctor? | By hand, 2 | `datum search knee`; `datum show visit-1` | columns |  |
| Q48 | What was the highest blood pressure this month? | By hand, 1 | `list show pressures --field pressure --field day` | compare, add up |  |
| Q49 | What was he taking in March, when the test was done? | One | `fact show Tom takes --at 2026-03-10` |  |  |
| Q50 | Do two doctors disagree about anything? | By hand, 1 | `datum show Tom` | disagreement | For one person at a time. |
| Q51 | Who did not hand in the essay? | One | `list show pupils --without handed_in=@Essay` |  |  |
| Q52 | What has Jonas missed? | By hand, 2 | `fact show Jonas handed_in`; `list show assignments`; `request: members without` | but not, on a list, over a link |  |
| Q53 | What is the average mark of each pupil? | By hand, 1 | `list show pupils --field mark` | add up |  |
| Q54 | Who handed in every assignment? | By hand, 2 | `list show pupils --field handed_in` | on a list, over a link |  |
| Q55 | Which parents have not signed the trip form? | One | `list show pupils --without trip_form` |  |  |
| Q56 | Who can share a car: which pupils live in the same street? | By hand, 1 | `list show pupils --field street` | add up |  |
| Q57 | Who is in the choir or the orchestra? | By hand, 2 | `list show choir`; `list show orchestra`; `datum --view music` | on a list, either |  |
| Q58 | Who is in the choir and the orchestra, so that the rehearsals clash? | By hand, 2 | `datum search choir orchestra`; `datum search dna:set=@choir` | on a list | A search in `dna:set` finds nothing, and does not say why. |
| Q59 | Which pupils improved since the first test? | By hand, 1 | `list show pupils --field first_test --field mark` | compare |  |
| Q60 | Which children are in just one of the two groups? | By hand, 2 | `request: members without` | but not, on a list, either | The request gives one of the two halves. |
| Q61 | What grew in this bed last year? | One | `fact show bed-1 grows --at 2025-07-01` |  |  |
| Q62 | Which beds had no tomatoes or potatoes for three years? | By hand, 2 | `datum search grows=@Tomato --history`; `datum search grows=@Potato --history`; `list show beds` | but not, on a list, either, a stretch of time |  |
| Q63 | How early must I start these seeds? | One | `fact show "Seed leek" weeks_before` |  |  |
| Q64 | Which seeds do I have that can be sown in March? | One | `datum search sow_in=March` |  |  |
| Q65 | Which seeds are too old to use? | By hand, 1 | `list show seeds --field best_before` | compare |  |
| Q66 | What did I harvest this year, by weight, for each crop? | By hand, 1 | `list show harvest --field crop --field kilos --field day` | compare, add up |  |
| Q67 | Which plants in the shade did well? | One | `datum search light=shade did=well` |  |  |
| Q68 | When did I last feed the roses? | One | `fact show Rose fed` |  |  |
| Q69 | What do I water today? | By hand, 1 | `list show plants --field water_every --field watered` | compare, arithmetic |  |
| Q70 | Which plants are safe for the dog? | One | `datum search safe_for_dogs=true` |  |  |
| Q71 | Which papers are in no collection? | Raw | `request: connecting without` | but not, on a list | It gives the fact that says "a paper", and not the paper. |
| Q72 | Which papers are not in this collection? | By hand, 2 | `datum search is_a=@Paper-kind`; `list show thesis` | but not, on a list |  |
| Q73 | Which notes does nothing link to? | By hand, 1 | `list show notes --field links_to`; `request: members without` | but not, on a list, over a link |  |
| Q74 | Which notes link here, but are not linked back? | By hand, 2 | `datum search links_to=@N1`; `fact show N1 links_to` | but not, over a link |  |
| Q75 | Which papers have no abstract? | One | `list show thesis --without abstract` |  |  |
| Q76 | What have I read about sleep and memory, both? | One | `datum search about=sleep about=memory` |  |  |
| Q77 | Which claims rest on just one source? | By hand, 1 | `list show claims --field rests_on` | add up |  |
| Q78 | Which sources disagree with this claim? | One | `datum search contradicts=@C1` |  |  |
| Q79 | If this paper is withdrawn, which of my conclusions fall? | One | `datum search --derived-from P3`; `datum search rests_on=@P3`; `request: steps` |  | When the conclusion was recorded with `--derived-from`. |
| Q80 | What did I think about this a year ago? | One | `fact show S1 dna:text --recorded-by <point>` |  |  |
| Q81 | Who paid last year but not this year? | By hand, 1 | `datum search paid=2025`; `list show members --without paid=2026 --field paid` | but not |  |
| Q82 | Who is on both lists, and who is only on the long one? | By hand, 2 | `list show long-list`; `list show short-list` | but not, on a list |  |
| Q83 | Whose membership ends in the next month? | By hand, 1 | `list show members --field until` | compare |  |
| Q84 | Who has been a member for more than ten years? | By hand, 1 | `list show members --field since` | compare |  |
| Q85 | Who may open the club house: the board, the trainers and the caretaker, but nobody who is suspended? | By hand, 2 | `list show board`; `list show trainers`; `list show suspended`; `datum --view keys` | but not, on a list, either | A view that excludes the list of the suspended still has Ivo, who is on it. |
| Q86 | Which members have no e-mail address? | One | `list show members --without email` |  |  |
| Q87 | Who was on the board in 2019? | One | `datum search office=chair --at 2019-06-01`; `list show board --at 2019-06-01` |  | With a fact for each office. A list has no "since" for its items, so `list show board --at` gave the board of today. |
| Q88 | Does anyone hold two offices? | By hand, 1 | `list show members --field office` | add up |  |
| Q89 | Who came to most of the meetings this year? | By hand, 2 | `list show members --field came_to`; `list show meetings` | add up, arithmetic |  |
| Q90 | Which rule of the club did we change, and what did it say before? | By hand, 2 | `fact show rule-1 dna:text --history`; `log --limit 3` | on a list, a stretch of time |  |
| Q91 | Who has no children? | By hand, 1 | `list show people --field parent`; `request: members without` | but not, on a list, over a link |  |
| Q92 | Who has no marriage recorded, in a family or not? | By hand, 2 | `field show spouse`; `request: members without` | but not, on a list, over a link |  |
| Q93 | Who in my tree is not a direct ancestor of mine? | No | `request: steps` | but not, on a list, over a link, either, any number of steps | The request `steps` follows a field both ways, so it gives cousins too. |
| Q94 | Whose birth or death is missing? | By hand, 2 | `list show people --without born`; `list show people --without died` | but not, on a list |  |
| Q95 | Which ancestors do these two people share? | No | `request: steps` | over a link, any number of steps | As Q93. |
| Q96 | Which popes had children? | By hand, 2 | `datum search office=pope`; `datum search parent=@Sam` | over a link |  |
| Q97 | Who was born in New York City? | One | `datum search born_in=@NYC` |  |  |
| Q98 | Who discovered the most asteroids? | By hand, 1 | `list show asteroids --field discovered_by` | add up |  |
| Q99 | Which employees earn more than their manager? | By hand, 1 | `list show people --field salary --field manager` | over a link, compare |  |
| Q100 | How is this person related to me? | Raw | `request: steps` | over a link, columns, any number of steps | It gives the way from one to the other, as identities. |
