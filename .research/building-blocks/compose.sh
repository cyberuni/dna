#!/bin/bash
# What can the answer of one command be used for in the next? Usage: compose.sh <the dna program> <an empty folder>
set -u
DNA=$1; DIR=$2
export DNA_FORMAT=toon DNA_BY=Ada DNA_VIEW=general DNA_STORE="$DIR/compose.dna"
dna() { "$DNA" "$@"; }
say() { echo; echo "### $*"; }
t() { echo "\$ dna ${*@Q}"; "$DNA" "$@" 2>&1 | sed '/^help\[/,$d' | cut -c1-200; }
ids() { "$DNA" --format json "$@" --limit all | jq -r '(.sets[]?.members[]?, .answers[]?.datums[]?).id' | sort; }
name() { while read -r i; do "$DNA" --format json datum show "$i" | jq -r .name; done; }
{ dna init --by Ada
for n in Ann Ben Cleo Dov Eve; do dna datum add $n; done
dna fact add Ann job=baker city=Rome; dna fact add Ben job=baker city=Oslo; dna fact add Cleo job=pilot city=Rome; dna fact add Eve parent=@Dov; dna fact add Dov parent=@Cleo; dna fact add Ben parent=@Cleo; dna fact add Dov friend=@Ann
dna list add hers; dna list change hers --add Ann --add Cleo --add Dov
dna list add his; dna list change his --add Ann --add Cleo --add Eve; } >"$DIR/setup" 2>&1

say C1 "search: is a list a condition?"; t datum search job=baker dna:set=@hers
say C2 "search within a view that includes the list: yes, by a new view"
dna view add v-hers --include hers >/dev/null 2>&1; t datum search job=baker --view v-hers
say C3 "both lists, by showing one list in the view of the other"; t list show his --view v-hers
HIS=$(dna --format json datum show his | jq -r .datum); t list show "$HIS" --view v-hers
say C4 "either list, by a view with both"; dna view add v-both --include hers --include his >/dev/null 2>&1; t datum --view v-both
say C5 "hers but not his, by a view that excludes the list"; dna view add v-not --include hers --include his >/dev/null 2>&1; t view change v-not --exclude his; t datum --view v-not
say C6 "two commands joined by a pipe and comm"
echo "both:   $(comm -12 <(ids list show hers) <(ids list show his) | name | xargs)"
echo "either: $(sort -u <(ids list show hers) <(ids list show his) | name | xargs)"
echo "hers only: $(comm -23 <(ids list show hers) <(ids list show his) | name | xargs)"
echo "bakers on hers: $(comm -12 <(ids list show hers) <(ids datum search job=baker) | name | xargs)"
say C7 "an answer can be put on a list, by its identities"
dna list add bakers >/dev/null; t list change bakers $(ids datum search job=baker | sed 's/^/--add /'); t list show bakers
say C8 "that list does not follow"; dna fact add Dov job=baker >/dev/null; t list show bakers
say C9 "a command takes no identities on standard input"; ids datum search job=baker | "$DNA" fact show - 2>&1 | head -3
say C10 "a request inside a request"
S=$(dna --format json datum show hers | jq -r .datum); t request "{\"do\":\"members\",\"set\":{\"do\":\"search\",\"words\":\"hers\"},\"asked\":{\"view\":\"general\"}}"
say C11 "raw: hers but not his"; t request "{\"do\":\"members\",\"set\":\"$S\",\"without\":[{\"role\":\"member\",\"connects\":[{\"role\":\"set\",\"to\":\"$HIS\"}]}],\"asked\":{\"view\":\"general\"}}"
say C12 "or, not and ranges in a search"; t datum search job=baker job=pilot; t datum search '!job=baker'; t datum search 'age>3'; t datum search 'due=2026..2027'; t datum search job=
say C13 "how many"; t datum search job=baker --count; t datum search job=baker --limit 1
say C14 "ancestors of Eve only, up the field parent"; E=$(dna --format json datum show Eve | jq -r .datum); F=$(dna --format json field show parent | jq -r .field.id)
steps() { "$DNA" --format json request "$1" | jq -r '.answers[0].reached[].datum' | name | xargs; }
echo "way field: $(steps "{\"do\":\"steps\",\"from\":\"$E\",\"ways\":[{\"field\":\"$F\"}],\"steps\":9,\"asked\":{\"view\":\"general\"}}")"
echo "way pair:  $(steps "{\"do\":\"steps\",\"from\":\"$E\",\"ways\":[{\"pair\":[\"subject\",\"value\"]}],\"steps\":9,\"asked\":{\"view\":\"general\"}}")"
say C15 "a view as an item, a field value and a member"; t list change hers --add v-hers; t list show v-hers
say C16 "a rule kept as a text today, and run by hand through the shell"
"$DNA" datum add "bakers in Rome" rule='{"do":"search","facts":[{"field":"job","content":"baker"},{"field":"city","content":"Rome"}],"asked":{"view":"general"}}' >/dev/null
rule() { "$DNA" --format json fact show "bakers in Rome" rule | jq -r '.facts[0].value'; }
J=$(dna --format json field show job | jq -r .field.id); C=$(dna --format json field show city | jq -r .field.id)
echo "bakers in Rome: $("$DNA" --format json request "$(rule | sed "s#\"job\"#\"$J\"#; s#\"city\"#\"$C\"#")" | jq -r '.answers[].datums[].id' | name | xargs)"
say C17 "more than 1,000 found: how many come back?"
printf '{"do":"capture","by":"%s","view":"general","datums":[' "$(dna --format json datum show Ada | jq -r .datum)" >"$DIR/many"
for i in $(seq 1200); do printf '{"key":"k%s"},{"content":"wet","connects":{"subject":"#k%s","field":"%s"}},' "$i" "$i" "$J"; done | sed 's/,$//' >>"$DIR/many"; echo ']}' >>"$DIR/many"
"$DNA" request <"$DIR/many" | grep -m2 -E "error|cause"
t datum search job=wet --limit 1; echo "with --limit all: $("$DNA" --format json datum search job=wet --limit all | jq '.answers[0].datums | length') come back"
"$DNA" datum search job=wet --limit all | tail -4 | cut -c1-200
dna service stop >/dev/null 2>&1
