#!/bin/bash
# Tries the one hundred questions of questions.md on ten small stores.
# Usage: trial.sh <the dna program> <an empty folder>
# Each question prints its number and its command, and then what DNA answered. Nothing here says how it is judged: see trial.md.
set -u
DNA=$1; DIR=$2
export DNA_FORMAT=toon DNA_BY=Ada DNA_VIEW=general
q() { echo; echo "### $1"; shift; echo "\$ dna ${*@Q}"; "$DNA" "$@" 2>&1 | sed '/^help\[/,$d' | cut -c1-240; }
d() { "$DNA" "$@" >"$DIR/last" 2>&1 || { echo "SETUP FAILED: dna ${*@Q}"; cat "$DIR/last"; }; }
store() { export DNA_STORE="$DIR/$1.dna"; echo; echo "=================== $1"; "$DNA" init --by Ada >/dev/null; }
id() { "$DNA" --format json datum show "$1" | grep -o '"datum": *"[^"]*"' | head -1 | cut -d'"' -f4; }
field() { "$DNA" --format json field show "$1" | grep -o '"id": *"[^"]*"' | head -1 | cut -d'"' -f4; }
put() { l=$1; shift; d list add "$l"; for i in "$@"; do d list change "$l" --add "$i"; done; }

store wedding
for g in "Ann answer=yes meal=fish plus_ones=1 table=4 from=family lives_in=Rome present=vase thanked=true" "Ben answer=yes table=4 from=work lives_in=Oslo present=lamp" \
  "Cleo from=friends lives_in=Rome" "Dov answer=no from=family lives_in=Lima" "Eve answer=yes meal=beef plus_ones=0 table=2 from=work lives_in=Rome present=book"; do d datum add $g; done
put guests Ann Ben Cleo Dov Eve; put my-mothers-list Ann Cleo Dov; put his-mothers-list Ann Cleo Eve
d datum add Hall cost=2000; d datum add Flowers cost=300; put spending Hall Flowers; d datum add Wedding budget=3000
POINT=$("$DNA" log --format json --limit 1 | grep -o '"point": *"[^"]*"' | head -1 | cut -d'"' -f4)
d fact change Eve answer=no
q Q1 list show guests --without answer
q Q2 list show guests --field answer --field plus_ones
q Q3 list show guests --field meal
q Q4 datum search answer=yes
q Q4 list show guests --without meal --field answer
q Q5 datum search table=4
q Q5 list show guests --field table --field meal
q Q6 list show my-mothers-list; q Q6 list show his-mothers-list
q Q7 list show guests --field present --without thanked
q Q8 list show guests --field from --field lives_in
q Q9 list show spending --field cost
q Q10 log --since "$POINT"

store shop
d datum add Northwind; d datum add Eastwind
d datum add Tea stock=2 reorder_at=5 price=4 supplier=@Northwind; d datum add Cups stock=40 reorder_at=10 price=9 supplier=@Eastwind
d datum add Pots stock=1 reorder_at=3 price=30 supplier=@Eastwind; d datum add Spoons stock=9 reorder_at=2 price=2 supplier=@Eastwind
d datum add reorder-1 reorders=@Tea; d datum add Kim; d datum add Lou; d datum add Mia
d datum add order-1 customer=@Kim product=@Tea product=@Cups date=2026-03-02 paid=true sent=true
d datum add order-2 customer=@Lou product=@Tea product=@Cups product=@Pots date=2026-11-20 paid=true
d datum add order-3 customer=@Kim product=@Tea date=2026-11-25
put products Tea Cups Pots Spoons; put customers Kim Lou Mia; put orders order-1 order-2 order-3
d fact change Tea price=5
q Q11 list show orders --field customer --field product
q Q12 list show orders --field customer --field date; q Q12 list show customers
q Q13 list show products --field stock --field reorder_at; q Q13 datum search "reorders=@Tea"
q Q14 list show orders --field date --field product
q Q15 datum search customer=@Kim; q Q15 list show orders --field customer --field product
q Q16 datum search supplier=@Eastwind
q Q17 list show orders --without sent --field paid
q Q18 fact show Tea price --history
q Q19 list show products
PRODUCT=$(id Tea); FIELD=$(field product)
q Q19 request "{\"do\":\"members\",\"set\":\"$(id products)\",\"without\":[{\"role\":\"value\",\"connects\":[{\"role\":\"field\",\"to\":\"$FIELD\"}]}],\"asked\":{\"view\":\"general\"}}"
q Q20 fact show Tea price

store novel
d datum add Castle; d datum add Harbor; d datum add Sword; d datum add Gloomwood
d datum add Mara comes_from=@Gloomwood; d datum add Tobin; d datum add Orla comes_from=@Gloomwood
d fact add Mara goal="find her brother" --since 1402-01-01; d fact change Mara goal="burn the castle" --since 1403-01-01
d fact add Mara is_at=@Harbor --since 1402-01-01; d fact change Mara is_at=@Castle --since 1402-05-01; d fact add Tobin is_at=@Castle --since 1402-04-01
d datum add claim-1 dna:text="Her brother is alive" is_true=false; d datum add claim-2 dna:text="The king is ill" is_true=true
d fact add Mara believes=@claim-1 believes=@claim-2
d datum add scene-1 cast=@Mara place=@Harbor day=1402-02-01; d datum add scene-2 cast=@Mara cast=@Tobin place=@Castle day=1402-05-03 features=@Sword
d datum add scene-3 cast=@Tobin place=@Harbor day=1401-12-01
put scenes scene-1 scene-2 scene-3; put characters Mara Tobin Orla
q Q21 list show scenes --field cast
q Q22 datum search features=@Sword
q Q23 datum search comes_from=@Gloomwood
q Q24 datum search is_at=@Castle --at 1402-05-03
q Q25 datum search place=@Harbor; q Q25 list show scenes --field place --field day
q Q26 fact show Mara goal --history
q Q27 datum search cast=@Mara cast=@Tobin
q Q28 fact show Mara believes; q Q28 datum search is_true=false
q Q29 list show characters
FIELD=$(field cast)
q Q29 request "{\"do\":\"members\",\"set\":\"$(id characters)\",\"without\":[{\"role\":\"value\",\"connects\":[{\"role\":\"field\",\"to\":\"$FIELD\"}]}],\"asked\":{\"view\":\"general\"}}"
q Q30 datum show Mara

store team
d datum add Ana; d datum add Bo
d datum add design state=done owner=@Ana due=2026-04-01; d datum add build state=open owner=@Ana due=2026-12-29 needs=@design; d datum add test state=open needs=@build
d datum add release state=open owner=@Ada due=2026-12-01 needs=@test; d datum add mail state=open owner=@Ada
d datum add standup state=open owner=@Ada due=2026-12-29; d datum add dentist owner=@Ada
put tasks design build test release mail standup dentist; put Work; put Routine standup; put Appointments dentist; put Projects release build
for l in Routine Appointments Projects mail; do d list change Work --add $l; done
d fact add mail owner=@Bo --since 2026-01-01; d fact change design owner=@Bo --since 2026-06-01
d datum add "Use SQLite" why="One file, nothing to run" decided_by=@Ana
q Q31 list show tasks --without state=done; q Q31 log --since 2026-11-29 --limit 3
q Q32 list show tasks --field state --field needs
q Q33 datum search owner=@Ada; q Q33 list show tasks --field owner --field due
q Q34 datum search owner=@Ana --history
q Q35 log --limit 6
q Q36 list show Work --without due
q Q37 list show Work --depth 3
d view add focus --include Work --include Projects; d view change focus --exclude Routine --exclude Appointments
q Q37 datum --view focus
q Q38 list show tasks --without owner
q Q39 datum search sqlite; q Q39 datum show "Use SQLite"
FIELD=$(field needs)
q Q40 datum show release
q Q40 request "{\"do\":\"steps\",\"from\":\"$(id release)\",\"ways\":[{\"field\":\"$FIELD\"}],\"steps\":9,\"asked\":{\"view\":\"general\"}}"

store health
d datum add Lea; d datum add Tom allergic_to=penicillin; d datum add Ibuprofen; d datum add Statin; d datum add Zinc
d datum add dose-1 medicine=@Ibuprofen given_to=@Lea amount=5ml taken=2026-12-01T08:00; d datum add dose-2 medicine=@Zinc given_to=@Tom amount=1 taken=2026-12-01T09:00
d datum add dose-3 medicine=@Ibuprofen given_to=@Lea amount=7ml taken=2026-12-02T08:00
put doses dose-1 dose-2 dose-3; put my-medicines Statin Zinc; put avoid-with-grapefruit Statin Ibuprofen
d datum add jab-1 vaccine=tetanus for=@Tom due=2026-12-20; d datum add jab-2 vaccine=measles for=@Lea due=2030-01-01; put vaccines jab-1 jab-2
d datum add ill-1 who=@Lea symptom=fever day=2026-01-10; d datum add ill-2 who=@Lea symptom=fever day=2026-07-10; d datum add ill-3 who=@Tom symptom=rash day=2026-12-02
d datum add visit-1 doctor=Khan dna:text="Rest the knee for two weeks"
d datum add bp-1 pressure=130 day=2026-12-03; d datum add bp-2 pressure=145 day=2026-12-09; put pressures bp-1 bp-2
d fact add Tom takes=@Statin --since 2026-01-01; d fact change Tom takes=@Zinc --since 2026-06-01
d datum add Khan; d datum add Ortiz; d fact add Tom diagnosis=gout --by Khan; d fact add Tom diagnosis=sprain --by Ortiz
q Q41 datum search given_to=@Lea medicine=@Ibuprofen --limit 1; q Q41 datum show dose-3
q Q42 list show vaccines --field vaccine --field for --field due
q Q43 datum search who=@Lea symptom=fever; q Q43 datum show ill-1
q Q44 list show doses --field given_to --field medicine --field taken
q Q45 datum search allergic_to=penicillin
q Q46 list show my-medicines; q Q46 list show avoid-with-grapefruit
q Q47 datum search knee; q Q47 datum show visit-1
q Q48 list show pressures --field pressure --field day
q Q49 fact show Tom takes --at 2026-03-10
q Q50 datum show Tom

store school
d datum add Essay; d datum add Map; d datum add Poem; put assignments Essay Map Poem
d datum add Jonas handed_in=@Map street="Elm Road" first_test=5 mark=6 trip_form=signed; d datum add Pia handed_in=@Essay handed_in=@Map handed_in=@Poem street="Elm Road" first_test=8 mark=7
d datum add Rui handed_in=@Essay street="Oak Road" first_test=6 mark=6 trip_form=signed; put pupils Jonas Pia Rui; put choir Jonas Pia; put orchestra Pia Rui
d fact add Jonas mark=8; d fact add Pia mark=9
q Q51 list show pupils --without handed_in=@Essay
q Q52 fact show Jonas handed_in; q Q52 list show assignments
FIELD=$(field handed_in)
q Q52 request "{\"do\":\"members\",\"set\":\"$(id assignments)\",\"without\":[{\"role\":\"value\",\"connects\":[{\"role\":\"field\",\"to\":\"$FIELD\"},{\"role\":\"subject\",\"to\":\"$(id Jonas)\"}]}],\"asked\":{\"view\":\"general\"}}"
q Q53 list show pupils --field mark
q Q54 list show pupils --field handed_in
q Q55 list show pupils --without trip_form
q Q56 list show pupils --field street
q Q57 list show choir; q Q57 list show orchestra
d view add music --include choir --include orchestra
q Q57 datum --view music
q Q58 datum search choir orchestra; q Q58 datum search dna:set=@choir
q Q59 list show pupils --field first_test --field mark
q Q60 request "{\"do\":\"members\",\"set\":\"$(id choir)\",\"without\":[{\"role\":\"member\",\"connects\":[{\"role\":\"set\",\"to\":\"$(id orchestra)\"}]}],\"asked\":{\"view\":\"general\"}}"

store garden
d datum add Tomato; d datum add Potato; d datum add Bean
d datum add bed-1; d datum add bed-2; d datum add bed-3
d fact add bed-1 grows=@Tomato --since 2025-05-01; d fact change bed-1 grows=@Bean --since 2026-05-01; d fact add bed-2 grows=@Bean --since 2022-05-01; d fact add bed-3 grows=@Potato --since 2026-04-01
put beds bed-1 bed-2 bed-3
d datum add "Seed leek" sow_in=March best_before=2027 weeks_before=10; d datum add "Seed kale" sow_in=April sow_in=March best_before=2024 weeks_before=6; put seeds "Seed leek" "Seed kale"
d datum add h-1 crop=@Bean kilos=2 day=2026-07-01; d datum add h-2 crop=@Bean kilos=3 day=2026-07-09; d datum add h-3 crop=@Potato kilos=9 day=2026-09-01; put harvest h-1 h-2 h-3
d datum add Fern light=shade did=well safe_for_dogs=true; d datum add Rose light=sun did=well fed=2026-05-01 water_every=3 watered=2026-12-26; d datum add Yew light=shade did=badly safe_for_dogs=false water_every=9 watered=2026-12-27
put plants Fern Rose Yew; d fact change Rose fed=2026-08-01
q Q61 fact show bed-1 grows --at 2025-07-01
q Q62 datum search grows=@Tomato --history; q Q62 datum search grows=@Potato --history; q Q62 list show beds
q Q63 fact show "Seed leek" weeks_before
q Q64 datum search sow_in=March
q Q65 list show seeds --field best_before
q Q66 list show harvest --field crop --field kilos --field day
q Q67 datum search light=shade did=well
q Q68 fact show Rose fed
q Q69 list show plants --field water_every --field watered
q Q70 datum search safe_for_dogs=true

store research
d datum add Paper-kind; d datum add P1 is_a=@Paper-kind about=sleep about=memory abstract="Sleep helps"; d datum add P2 is_a=@Paper-kind about=sleep; d datum add P3 is_a=@Paper-kind about=memory abstract="Rats"
put reading P1; put thesis P1 P2
d datum add N1; d datum add N2 links_to=@N1; d datum add N3 links_to=@N1 links_to=@N2; d fact add N1 links_to=@N2; put notes N1 N2 N3
d datum add C1 rests_on=@P1 rests_on=@P2; d datum add C2 rests_on=@P3; d datum add C3 rests_on=@C2; put claims C1 C2 C3; d fact add P3 contradicts=@C1
d datum add S1 dna:text="Naps are good" --derived-from P3; d datum add S2 dna:text="So nap at noon" --derived-from S1
OLD=$("$DNA" log --format json --limit 1 | grep -o '"point": *"[^"]*"' | head -1 | cut -d'"' -f4)
d fact change S1 dna:text="Naps are bad"
FIELD=$(field is_a)
q Q71 request "{\"do\":\"connecting\",\"connects\":[{\"role\":\"field\",\"to\":\"$FIELD\"},{\"role\":\"value\",\"to\":\"$(id Paper-kind)\"}],\"without\":[{\"role\":\"member\",\"step\":\"subject\"}],\"asked\":{\"view\":\"general\"}}"
q Q72 datum search is_a=@Paper-kind; q Q72 list show thesis
FIELD=$(field links_to)
q Q73 list show notes --field links_to
q Q73 request "{\"do\":\"members\",\"set\":\"$(id notes)\",\"without\":[{\"role\":\"value\",\"connects\":[{\"role\":\"field\",\"to\":\"$FIELD\"}]}],\"asked\":{\"view\":\"general\"}}"
q Q74 datum search links_to=@N1; q Q74 fact show N1 links_to
q Q75 list show thesis --without abstract
q Q76 datum search about=sleep about=memory
q Q77 list show claims --field rests_on
q Q78 datum search contradicts=@C1
q Q79 datum search --derived-from P3; q Q79 datum search rests_on=@P3
FIELD=$(field rests_on)
q Q79 request "{\"do\":\"steps\",\"from\":\"$(id P3)\",\"ways\":[{\"field\":\"$FIELD\"}],\"steps\":9,\"asked\":{\"view\":\"general\"}}"
q Q80 fact show S1 dna:text --recorded-by "$OLD"

store club
for m in "Gil paid=2025 paid=2026 email=g@x until=2027-01-10 since=2010 came_to=@M1 came_to=@M2" "Hana paid=2025 until=2027-06-01 since=2022 came_to=@M1" "Ivo email=i@x until=2027-01-20 since=2015" "Jun paid=2026 email=j@x until=2028-01-01 since=2024 came_to=@M1 came_to=@M2 came_to=@M3"; do
  [ -f "$DIR/m" ] || { d datum add M1; d datum add M2; d datum add M3; touch "$DIR/m"; }; d datum add $m; done
put meetings M1 M2 M3; put members Gil Hana Ivo Jun; put long-list Gil Hana Ivo Jun; put short-list Hana Jun; put board Gil Hana; put trainers Hana Ivo; put suspended Ivo
d fact add Gil office=chair --since 2018-01-01; d fact change Gil office=treasurer --since 2024-01-01; d fact add Hana office=chair --since 2024-01-01; d fact add Hana office=secretary --since 2024-01-01
d datum add rule-1 dna:text="Dogs may enter"; d datum add rule-2 dna:text="Close at ten"; put rules rule-1 rule-2; d fact change rule-1 dna:text="No dogs"
q Q81 datum search paid=2025; q Q81 list show members --without paid=2026 --field paid
q Q82 list show long-list; q Q82 list show short-list
q Q83 list show members --field until
q Q84 list show members --field since
q Q85 list show board; q Q85 list show trainers; q Q85 list show suspended
d view add keys --include board --include trainers; d view change keys --include suspended; d view change keys --exclude suspended
q Q85 datum --view keys
q Q86 list show members --without email
q Q87 datum search office=chair --at 2019-06-01; q Q87 list show board --at 2019-06-01
q Q88 list show members --field office
q Q89 list show members --field came_to; q Q89 list show meetings
q Q90 fact show rule-1 dna:text --history; q Q90 log --limit 3

store tree
d datum add Rosa born=1900 died=1980; d datum add Sam born=1902 parent=@Rosa; d datum add Uma born=1930 parent=@Sam died=1999; d datum add Vic born=1931 parent=@Sam; d datum add Wes parent=@Uma; d datum add Xia born=1955 parent=@Vic
d datum add NYC; d fact add Sam born_in=@NYC; d fact add Sam office=pope; d datum add wed-1 spouse=@Uma spouse=@Vic
put people Rosa Sam Uma Vic Wes Xia
d datum add a-1 discovered_by=@Uma; d datum add a-2 discovered_by=@Uma; d datum add a-3 discovered_by=@Vic; put asteroids a-1 a-2 a-3
d fact add Uma salary=50; d fact add Vic salary=60 manager=@Uma; d fact add Xia salary=40 manager=@Vic
PARENT=$(field parent); SPOUSE=$(field spouse)
q Q91 list show people --field parent
q Q91 request "{\"do\":\"members\",\"set\":\"$(id people)\",\"without\":[{\"role\":\"value\",\"connects\":[{\"role\":\"field\",\"to\":\"$PARENT\"}]}],\"asked\":{\"view\":\"general\"}}"
q Q92 field show spouse
q Q92 request "{\"do\":\"members\",\"set\":\"$(id people)\",\"without\":[{\"role\":\"value\",\"connects\":[{\"role\":\"field\",\"to\":\"$SPOUSE\"}]}],\"asked\":{\"view\":\"general\"}}"
q Q93 request "{\"do\":\"steps\",\"from\":\"$(id Wes)\",\"ways\":[{\"field\":\"$PARENT\"}],\"steps\":9,\"asked\":{\"view\":\"general\"}}"
q Q94 list show people --without born; q Q94 list show people --without died
q Q95 request "{\"do\":\"steps\",\"from\":\"$(id Xia)\",\"ways\":[{\"field\":\"$PARENT\"}],\"steps\":9,\"asked\":{\"view\":\"general\"}}"
q Q96 datum search office=pope; q Q96 datum search parent=@Sam
q Q97 datum search born_in=@NYC
q Q98 list show asteroids --field discovered_by
q Q99 list show people --field salary --field manager
q Q100 request "{\"do\":\"steps\",\"from\":\"$(id Wes)\",\"ways\":[{\"field\":\"$PARENT\"}],\"steps\":9,\"asked\":{\"view\":\"general\"}}"

for s in wedding shop novel team health school garden research club tree; do DNA_STORE="$DIR/$s.dna" "$DNA" service stop >/dev/null 2>&1; done
