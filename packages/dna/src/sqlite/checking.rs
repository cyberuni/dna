//! Checks the file of a store: that SQLite can read all of it, that everything connected is held, and that what is
//! kept beside the datums to find them agrees with the datums.

use super::{
    number, number_if_any, packed, place_key,
    stored::{restored, stored},
    Sqlite, FRACTION, NO_FIELD, SEVERAL_FIELDS, TEXT, WHOLE,
};
use crate::{
    ask::{Place, Refusal},
    check::{Checked, MOST_PROBLEMS},
    datum::{vocabulary as v, Id, Kind, Link},
};
use rusqlite::types::ValueRef;
use std::collections::HashMap;

const TABLES_IN_WORDS: [(&str, &str); 8] = [
    ("datum", "the table of the datums"),
    ("recording", "the table of the recordings"),
    ("attached", "the table of what connects each datum"),
    ("place", "the table of the order in sets"),
    ("newest", "the table of the newest members"),
    ("handle", "the table of the handles"),
    ("erasing", "the table of what is being erased"),
    ("copying", "the table of the copies that are being made"),
];

/// A set of identities, one bit for each. A store of 30 million datums needs 4 MB.
#[derive(Default)]
struct Marked {
    words: Vec<u64>,
    minted: Vec<u64>,
}

impl Marked {
    /// Room for every word, and for what a store minted up to `last`.
    fn up_to(last: Id) -> Self {
        let mut marked = Marked::default();
        for id in v::ALL.iter().map(|(word, _)| *word).chain([last]) {
            let (bits, at) = marked.place(id);
            let long = bits.len().max(at / 64 + 1);
            bits.resize(long, 0);
        }
        marked
    }

    fn place(&mut self, id: Id) -> (&mut Vec<u64>, usize) {
        match id.kind() {
            Kind::Word(word) => (&mut self.words, word.number().into()),
            Kind::Minted(number) => (&mut self.minted, number as usize),
        }
    }

    fn mark(&mut self, id: Id) {
        let (bits, at) = self.place(id);
        if let Some(bits) = bits.get_mut(at / 64) {
            *bits |= 1 << (at % 64);
        }
    }

    fn has(&self, id: Id) -> bool {
        let (bits, at) = match id.kind() {
            Kind::Word(word) => (&self.words, word.number().into()),
            Kind::Minted(number) => (&self.minted, number as usize),
        };
        bits.get(at / 64).is_some_and(|bits| bits & (1 << (at % 64)) != 0)
    }

    /// How many are in both.
    fn shared(&self, other: &Marked) -> u64 {
        let pairs = |one: &[u64], other: &[u64]| -> u64 {
            let both = one.iter().zip(other).map(|(one, other)| (one & other).count_ones());
            both.map(u64::from).sum()
        };
        pairs(&self.words, &other.words) + pairs(&self.minted, &other.minted)
    }
}

/// The rows of a table as one number, in whatever order they come. A row that is lost, added or changed changes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rows {
    count: u64,
    sum: u64,
}

impl Rows {
    fn add(&mut self, row: &[i64]) {
        let mixed = row.iter().fold(0x9e37_79b9_7f4a_7c15, |mixed: u64, part| {
            let mut next = (mixed ^ *part as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            next ^= next >> 29;
            next = next.wrapping_mul(0x94d0_49bb_1331_11eb);
            next ^ (next >> 32)
        });
        self.count += 1;
        self.sum = self.sum.wrapping_add(mixed);
    }
}

fn place_row((set, unplaced, position, datum): (i64, bool, f64, i64)) -> [i64; 4] {
    // 0 and -0 are one place to SQLite.
    [set, unplaced.into(), (position + 0.0).to_bits() as i64, datum]
}

/// What the file should hold beside the datums, by the datums themselves.
#[derive(Default)]
struct Expected {
    attached: Rows,
    placed: Rows,
    /// The newest membership of each set, and whether some member says something.
    newest: HashMap<Id, (Id, bool)>,
    saying: Marked,
}

impl Expected {
    fn attach(&mut self, id: Id, links: &[Link]) {
        let mut fields = links.iter().filter(|link| link.role == v::FIELD);
        let field = match (fields.next(), fields.next()) {
            (None, _) => NO_FIELD,
            (Some(field), None) => stored(field.to),
            _ => SEVERAL_FIELDS,
        };
        for (at, link) in links.iter().enumerate() {
            if link.role != v::RECORDED && !links[..at].contains(link) {
                self.attached
                    .add(&[stored(link.to), stored(link.role), field, stored(id)]);
            }
        }
    }

    fn place(&mut self, id: Id, position: Option<f64>, links: &[Link]) {
        let mut members = links.iter().filter(|link| link.role == v::MEMBER).peekable();
        let is_member = members.peek().is_some();
        let says = members.any(|link| self.saying.has(link.to));
        for (at, link) in links.iter().enumerate() {
            if link.role != v::SET || links[..at].contains(link) {
                continue;
            }
            let place = Place {
                position,
                membership: id,
            };
            self.placed.add(&place_row(place_key(link.to, &place)));
            if is_member {
                let (newest, is_said) = self.newest.entry(link.to).or_insert((id, false));
                *newest = id.max(*newest);
                *is_said |= says;
            }
        }
    }
}

impl Sqlite {
    pub(super) fn check_all(&self) -> Result<Checked, Refusal> {
        let mut checked = Checked::default();
        // SQLite first. When it cannot read its own file, the rest would only name the same damage again.
        if !self.is_read_by_sqlite("", &mut checked)? {
            // It gave up. Each table alone says where the damage is.
            for (table, what) in TABLES_IN_WORDS {
                if !self.is_read_by_sqlite(table, &mut checked)? {
                    checked.note(format!("{what} cannot be read"), &[]);
                }
            }
            if checked.is_whole() {
                checked.note("a part of the file cannot be read", &[]);
            }
        }
        if checked.is_whole() {
            match self.check_datums(&mut checked) {
                Err(Refusal::Damaged(why)) => checked.note(why.replace("{}", "()"), &[]),
                done => done?,
            }
        }
        Ok(checked)
    }

    /// Notes what SQLite finds wrong with one table, or with the whole file. `false` when the damage stopped it.
    fn is_read_by_sqlite(&self, table: &str, checked: &mut Checked) -> Result<bool, Refusal> {
        let of = if table.is_empty() {
            (MOST_PROBLEMS + 1).to_string()
        } else {
            table.to_owned()
        };
        let read = || -> Result<Vec<String>, Refusal> {
            let mut check = self.file.prepare(&format!("pragma integrity_check({of})"))?;
            let found = check.query_map([], |row| row.get(0))?;
            Ok(found.collect::<Result<_, _>>()?)
        };
        let found = match read() {
            Err(Refusal::Damaged(_)) => return Ok(false),
            found => found?,
        };
        for line in found
            .iter()
            .flat_map(|found| found.lines())
            .filter(|line| *line != "ok")
        {
            checked.note(line.replace("{}", "()"), &[]);
        }
        Ok(true)
    }

    fn check_datums(&self, checked: &mut Checked) -> Result<(), Refusal> {
        let last = self.next()?;
        let (mut held, mut texts, mut handles) = (Marked::up_to(last), Marked::up_to(last), Marked::up_to(last));
        let mut expected = Expected {
            saying: Marked::up_to(last),
            ..Expected::default()
        };

        let mut newest = Id::BEFORE_MINTED;
        let mut find = self.file.prepare("select id, kind from datum")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let id = number(row, 0)?;
            held.mark(id);
            newest = newest.max(id);
            if row.get::<_, i64>(1)? == TEXT {
                texts.mark(id);
            }
        }

        // Each capture is a run of datums, and its recording comes right after them.
        let mut find = self
            .file
            .prepare("select id, first, by, source, why from recording order by id")?;
        let mut rows = find.query([])?;
        let mut next = Id::FIRST_MINTED;
        while let Some(row) = rows.next()? {
            let (id, first) = (number(row, 0)?, number(row, 1)?);
            if first > next {
                checked.note("nothing recorded the datums from {} on", &[next]);
            }
            for lost in first.max(next).until(id).filter(|id| !held.has(*id)) {
                checked.note("{} was recorded by {} and is not in the store", &[lost, id]);
                if checked.more {
                    return Ok(());
                }
            }
            next = id.later(1);
        }
        if newest >= next {
            checked.note("nothing recorded the datums from {} on", &[next]);
        }
        drop(rows);
        let mut rows = find.query([])?;
        let mut recordings = vec![];
        while let Some(row) = rows.next()? {
            let id = number(row, 0)?;
            held.mark(id);
            let mut links = vec![];
            for (at, role) in [(2, v::BY), (3, v::FROM), (4, v::WHY)] {
                links.extend(number_if_any(row, at)?.map(|to| Link { role, to }));
            }
            expected.attach(id, &links);
            // What a recording connects can be a later datum of the same capture, so it is looked at in the end.
            recordings.extend(links.iter().filter(|link| !held.has(link.to)).map(|link| (id, link.to)));
        }
        for (id, to) in recordings.into_iter().filter(|(_, to)| !held.has(*to)) {
            checked.note("the recording {} connects {}, which is not in the store", &[id, to]);
        }

        let mut attached = Rows::default();
        let mut find = self.file.prepare("select target, role, field, datum from attached")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let [target, role, field, datum] = [row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?];
            attached.add(&[target, role, field, datum]);
            if role == stored(v::SUBJECT) && [stored(v::TEXT), SEVERAL_FIELDS].contains(&field) {
                // A number that is no identity makes the tables disagree, which is found below.
                restored(target).into_iter().for_each(|id| expected.saying.mark(id));
            }
        }

        let mut find = self.file.prepare("select id, kind, content, links from datum")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let id = number(row, 0)?;
            checked.datums += u64::from(!id.is_vocabulary());
            let ValueRef::Blob(links) = row.get_ref(3)? else {
                checked.note("the connections of {} cannot be read", &[id]);
                continue;
            };
            if links.is_empty() {
                continue;
            }
            let Some(links) = packed::unpack(links) else {
                checked.note("the connections of {} cannot be read", &[id]);
                continue;
            };
            for link in &links {
                for to in [link.role, link.to] {
                    if !held.has(to) {
                        checked.note("{} connects {}, which is not in the store", &[id, to]);
                    }
                }
                if link.role == v::ALIAS {
                    handles.mark(link.to);
                }
            }
            expected.attach(id, &links);
            if links.iter().any(|link| link.role == v::SET) {
                let position = match (row.get::<_, i64>(1)?, row.get_ref(2)?) {
                    (WHOLE, ValueRef::Integer(number)) => Some(number as f64),
                    (FRACTION, ValueRef::Blob(bytes)) => bytes.try_into().ok().map(f64::from_be_bytes),
                    _ => None,
                };
                expected.place(id, position, &links);
            }
        }
        self.check_found_by(checked, &expected, &attached, handles.shared(&texts))
    }

    /// The tables that only serve to find datums. Asking goes wrong when one of them does not agree with the datums.
    fn check_found_by(
        &self,
        checked: &mut Checked,
        expected: &Expected,
        attached: &Rows,
        handles_held: u64,
    ) -> Result<(), Refusal> {
        if *attached != expected.attached {
            checked.note(
                "the table of what connects each datum does not agree with the datums",
                &[],
            );
        }

        let mut placed = Rows::default();
        let mut find = self
            .file
            .prepare("select target, unplaced, position, datum from place")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            placed.add(&place_row((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)));
        }
        if placed != expected.placed {
            checked.note("the table of the order in sets does not agree with the datums", &[]);
        }

        let mut newest = 0;
        let mut agrees = true;
        let mut find = self.file.prepare("select target, membership from newest")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let (set, membership) = (restored(row.get(0)?), restored(row.get(1)?));
            newest += 1;
            agrees &= set.and_then(|set| expected.newest.get(&set)).copied() == membership.map(|one| (one, true));
        }
        if !agrees || newest != expected.newest.values().filter(|(_, is_said)| *is_said).count() {
            checked.note("the table of the newest members does not agree with the datums", &[]);
        }

        let handles =
            "select count(*), count(*) filter (where datum.kind is not ? or datum.content is not handle.text) \
                       from handle left join datum on datum.id = handle.datum";
        let (count, wrong): (u64, u64) = self.file.query_row(handles, [TEXT], |row| {
            Ok((row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u64))
        })?;
        if wrong > 0 || count != handles_held {
            checked.note("the table of the handles does not agree with the datums", &[]);
        }
        Ok(())
    }
}
