#!/usr/bin/env bash
# The cases of this study, on a store of its own. Usage: trial.sh <dna program> <empty folder>
# It stops the service at the end, and leaves the folder to whoever made it.
set -u
dna=$1
export DNA_STORE=$2/trial.dna DNA_BY=Ada DNA_VIEW=general DNA_FORMAT=toon
trap '"$dna" service stop >/dev/null 2>&1' EXIT

# Shows a command and its answer, without the times and the next steps.
q() {
	echo "\$ dna $*"
	timeout 60 "$dna" "$@" 2>&1 | grep -v '^help\|^  dna \|^  export \|^recorded_at\|^point\|^linked_by\|^$'
}
id() { timeout 60 "$dna" --format json datum show "$1" | sed -n 's/^  "datum": "\(.*\)",$/\1/p'; }
# Captures datums that no command makes, and prints the identity of the first.
capture() {
	timeout 60 "$dna" --format json request \
		"{\"do\":\"capture\",\"by\":\"$ada\",\"view\":\"general\",\"datums\":[$1]}" | grep -m1 -o '[a-z0-9]*/[0-9]*' || echo refused
}
merge() { capture "{\"connects\":{\"duplicate\":\"$1\",\"of\":\"$2\"${3:-}}}"; }
new() { for one in "$@"; do timeout 60 "$dna" datum add $one >/dev/null; done; }

env -u DNA_VIEW "$dna" init --by Ada >/dev/null
ada=$(id Ada)

echo "== T1 one thing merged into two makes one thing of all three"
new Ann "Beth job=pilot" "Cleo job=cook"
ann=$(id Ann) beth=$(id Beth) cleo=$(id Cleo)
first=$(merge "$ann" "$beth"); merge "$ann" "$cleo" >/dev/null
q fact show "$beth" job
q fact show "$cleo" job
q datum search job=pilot job=cook

echo "== T2 no command takes a merge back, and a withdrawal does"
q datum remove "$first"
capture "{\"connects\":{\"withdraws\":\"$first\"}}" >/dev/null
q fact show "$beth" job
q fact show "$cleo" job

echo "== T3 to remove one of them removes all"
merge "$ann" "$beth" >/dev/null
q datum remove "$cleo"

echo "== T4 which one stands for all, when one is merged into two"
new one two three
one=$(id one) two=$(id two) three=$(id three)
echo "one=$one two=$two three=$three"
merge "$three" "$two" >/dev/null; merge "$three" "$one" >/dev/null
q datum --limit 1
q datum show three

echo "== T5 what holds is no union: a name goes, and a total grows"
new "Tom cost=5" "Tommy cost=5"
tom=$(id Tom) tommy=$(id Tommy)
view=$(timeout 60 "$dna" --format json view show general | grep -m1 -o '[a-z0-9]*/[0-9]*')
cost=$(timeout 60 "$dna" --format json datum show "$tom" | sed -n 's/^      "field": "\([a-z0-9]*\/[0-9]*\)",$/\1/p' | head -1)
capture "{\"connects\":{\"view\":\"$view\",\"reads\":\"$cost\",\"by_rule\":\"dna:sum\"}}" >/dev/null
q fact show Tom cost
merge "$tommy" "$tom" >/dev/null
q fact show "$tom" cost
q datum show Tom

echo "== T6 lists: two lists that are one, and two items that are one"
q list add groceries >/dev/null; q list change groceries --add Milk --add Bread >/dev/null
q list add shopping >/dev/null; q list change shopping --add Eggs --add Milk >/dev/null
groceries=$(id groceries)
merge "$(id shopping)" "$groceries" >/dev/null
q list show "$groceries"
q list change "$groceries" --remove Eggs
new Oatmilk
oat=$(id Oatmilk)
q list change "$groceries" --add Oatmilk >/dev/null
merge "$oat" "$(id Milk)" >/dev/null
q list show "$groceries"

echo "== T7 one value said twice, and one item put on twice"
q datum add tomato color=red >/dev/null
q fact add tomato color=red
q list change "$groceries" --add Bread

echo "== T8 views: each takes out for itself, and the last word counts"
q view add b >/dev/null; q view add c >/dev/null; q view add a >/dev/null
q datum add Zed --view b >/dev/null
q view change c --include Zed >/dev/null
q view change a --include b --include c >/dev/null
q view change b --exclude Zed >/dev/null
q datum search Zed --view a
q view change c --exclude Zed >/dev/null
q datum search Zed --view a
q view change c --include Zed >/dev/null
q datum search Zed --view a

echo "== T9 a list in a list: one level, unless more is asked for"
q list add food >/dev/null; q list add fruit >/dev/null
q list change food --add fruit >/dev/null; q list change fruit --add Apple >/dev/null
q list show food
q list show food --depth 2
q view add pantry >/dev/null; q view change pantry --include food >/dev/null
q datum search Apple --view pantry

echo "== T10 'is a' is recorded, and not followed: how many datums have the type workitem"
new mission7 issue workitem
capture "{\"connects\":{\"typed\":\"$(id mission7)\",\"type\":\"$(id issue)\"}},{\"connects\":{\"typed\":\"$(id issue)\",\"type\":\"$(id workitem)\"}}" >/dev/null
timeout 60 "$dna" --format json request "{\"do\":\"connecting\",\"connects\":[{\"to\":\"$(id workitem)\",\"role\":\"type\"}],\"asked\":{\"view\":\"general\"}}" | grep -c '"typed"'

echo "== T11 no or, and no not, in a search"
new "Kim job=baker" "Lee job=smith"
q datum search job=baker OR job=smith
q datum search job=baker job=smith

echo "== T12 a merge that starts later, and one in a story"
new Mask "Eve job=spy" tale Nun "Una job=nun"
mask=$(id Mask) nun=$(id Nun)
date=$(capture '{"content":"2030-01-01"}')
merge "$mask" "$(id Eve)" ",\"starts_at\":\"$date\"" >/dev/null
q fact show "$mask" job
merge "$nun" "$(id Una)" ",\"claimed_in\":\"$(id tale)\"" >/dev/null
q fact show "$nun" job
