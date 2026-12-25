//! Checks the file of a store: that SQLite can read all of it, that everything connected is held, and that what is
//! kept beside the datums to find them agrees with the datums.

use super::{
    number, number_if_any, packed, place_key,
    stored::{restored, stored},
    words::terms,
    Sqlite, DROPPED, FRACTION, NO_FIELD, SEVERAL_FIELDS, TEXT, WHOLE,
};
use crate::{
    ask::{moment, Place, Refusal},
    check::{Checked, MOST_PROBLEMS},
    datum::{vocabulary as v, Id, Kind, Link},
    store::Store,
};
use rusqlite::{types::ValueRef, OptionalExtension};
use std::{
    collections::{hash_map::DefaultHasher, HashMap, HashSet},
    hash::{Hash, Hasher},
};

const TABLES_IN_WORDS: [(&str, &str); 13] = [
    ("datum", "the table of the datums"),
    ("recording", "the table of the recordings"),
    ("attached", "the table of what connects each datum"),
    ("place", "the table of the order in sets"),
    ("newest", "the table of the newest members"),
    ("handle", "the table of the handles"),
    ("erasing", "the table of what is being erased"),
    ("copying", "the table of the copies that are being made"),
    ("dropped", "the table of what was dropped"),
    ("prepared", "the table of how far the words are prepared"),
    ("words_data", "the index of the words"),
    ("words_idx", "the list of the parts of the index of the words"),
    ("words_config", "the settings of the index of the words"),
];

/// A set of identities, one bit for each. A store of 30 million datums needs 4 MB.
#[derive(Default)]
struct Marked {
    words: Vec<u64>,
    minted: Vec<u64>,
    /// What lies past the bits. Only a damaged store has such a number, and it can be of any size.
    beyond: HashSet<Id>,
}

impl Marked {
    /// Room for every word, and for so many minted identities.
    fn with_room(minted: usize) -> Self {
        let words = v::ALL.iter().map(|(word, _)| Marked::at(*word).1).max();
        Marked {
            words: vec![0; words.map_or(0, |most| most / 64 + 1)],
            minted: vec![0; minted / 64 + 1],
            beyond: HashSet::new(),
        }
    }

    /// Whether it is a word, and which bit it has among its kind.
    fn at(id: Id) -> (bool, usize) {
        match id.kind() {
            Kind::Word(word) => (true, word.number().into()),
            Kind::Minted(number) => (false, number as usize),
        }
    }

    fn mark(&mut self, id: Id) {
        let (is_word, at) = Marked::at(id);
        let bits = if is_word { &mut self.words } else { &mut self.minted };
        match bits.get_mut(at / 64) {
            Some(bits) => *bits |= 1 << (at % 64),
            None => {
                self.beyond.insert(id);
            }
        }
    }

    fn has(&self, id: Id) -> bool {
        let (is_word, at) = Marked::at(id);
        let bits = if is_word { &self.words } else { &self.minted };
        match bits.get(at / 64) {
            Some(bits) => bits & (1 << (at % 64)) != 0,
            None => self.beyond.contains(&id),
        }
    }

    /// How many are in both.
    fn shared(&self, other: &Marked) -> u64 {
        let pairs = |one: &[u64], other: &[u64]| -> u64 {
            let both = one.iter().zip(other).map(|(one, other)| (one & other).count_ones());
            both.map(u64::from).sum()
        };
        let beyond = self.beyond.intersection(&other.beyond).count() as u64;
        pairs(&self.words, &other.words) + pairs(&self.minted, &other.minted) + beyond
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

/// One word that leads to one datum, as a row of numbers.
fn leads(term: &str, datum: i64) -> [i64; 2] {
    let mut hasher = DefaultHasher::new();
    term.hash(&mut hasher);
    [hasher.finish() as i64, datum]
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
    /// The datums up to this number are not in the index of the words yet.
    upto: i64,
    words: Rows,
    dropped: Rows,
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
        // The index of the words keeps what it read of itself, and SQLite's check does not look whether others wrote
        // since. A question to the index does.
        let asked = "select rowid from words where words match '0' limit 1";
        match self
            .file
            .query_row(asked, [], |_| Ok(()))
            .optional()
            .map_err(Refusal::from)
        {
            // A damaged index is found below.
            Err(Refusal::Damaged(_)) | Ok(_) => {}
            Err(refusal) => return Err(refusal),
        }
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
        // The numbers have no gap, and every datum takes some bytes. So only damage gives one that is larger than the file.
        let most = "select max(0, min(page_count * page_size, (select max(id) from recording))) \
                    from pragma_page_count, pragma_page_size";
        let most: Option<i64> = self.file.query_row(most, [], |row| row.get(0))?;
        let last = most.unwrap_or(0) as usize;
        let marked = || Marked::with_room(last);
        let (mut held, mut texts, mut handles) = (marked(), marked(), marked());
        let mut expected = Expected {
            saying: marked(),
            upto: self.unprepared()?,
            ..Expected::default()
        };

        // Each mark goes with what was minted from its first number on, until the next one.
        let marks = self.marks()?;
        if marks.first().map(|(first, _)| *first) != Some(Id::FIRST_MINTED) {
            checked.note("the marks of the store do not begin at its first datum", &[]);
        }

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
            if id.is_vocabulary() {
                checked.note("{} is a word, and is in the store as a recording", &[id]);
                continue;
            }
            if first > next {
                checked.note("nothing recorded the datums from {} on", &[next]);
            }
            if first < next {
                checked.note("the recording {} names datums that belong to another recording", &[id]);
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
            // What it says is its time, which can be a handle too.
            texts.mark(id);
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
            // What the index of the words should hold. It does not hold the words of the vocabulary.
            if stored(id) > expected.upto {
                match row.get::<_, i64>(1)? {
                    TEXT => {
                        // What is not text is found by SQLite, above.
                        if let Ok(text) = row.get_ref(2)?.as_str() {
                            for term in terms(text) {
                                expected.words.add(&leads(&term, stored(id)));
                            }
                        }
                    }
                    DROPPED => expected.dropped.add(&[stored(id)]),
                    _ => {}
                }
            }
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
            agrees &= match (set, membership) {
                (Some(set), Some(membership)) => expected.newest.get(&set) == Some(&(membership, true)),
                _ => false,
            };
        }
        if !agrees || newest != expected.newest.values().filter(|(_, is_said)| *is_said).count() {
            checked.note("the table of the newest members does not agree with the datums", &[]);
        }

        self.check_words(checked, expected)?;

        let handles = "select count(*) from handle where datum not in (select id from recording)";
        let mut count = self.file.query_row(handles, [], |row| row.get::<_, i64>(0))? as u64;
        let differing = "select handle.datum, handle.text from handle left join datum on datum.id = handle.datum \
                         where handle.datum not in (select id from recording) \
                         and (datum.kind is not ? or datum.content is not handle.text)";
        let mut find = self.file.prepare(differing)?;
        let mut rows = find.query([TEXT])?;
        let mut agrees = true;
        while let Some(row) = rows.next()? {
            // The file may hold the name that a word had in an older DNA, beside a handle kept under its name now (D144).
            let word = restored(row.get(0)?).filter(|id| id.is_vocabulary());
            agrees &= word.is_some_and(|word| row.get_ref(1).is_ok_and(|text| text.as_str() == Ok(v::named_as(word))));
        }
        let times = "select handle.text, recording.at from handle join recording on recording.id = handle.datum";
        let mut find = self.file.prepare(times)?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            count += 1;
            agrees &= row.get_ref(0)?.as_str().ok() == Some(&moment::format(row.get(1)?));
        }
        if !agrees || count != handles_held {
            checked.note("the table of the handles does not agree with the datums", &[]);
        }
        Ok(())
    }

    /// The index of the words lists each word with the datums it leads to. It has to be the words of the texts that
    /// are prepared, and no others, so none of an erased or a dropped datum.
    fn check_words(&self, checked: &mut Checked, expected: &Expected) -> Result<(), Refusal> {
        let list = "create virtual table if not exists temp.word_list using fts5vocab(main, words, instance)";
        self.file.execute_batch(list)?;
        let mut words = Rows::default();
        let mut find = self.file.prepare("select term, doc from temp.word_list")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let term = row.get_ref(0)?.as_bytes().map_err(rusqlite::Error::from)?;
            words.add(&leads(&String::from_utf8_lossy(term), row.get(1)?));
        }
        if words != expected.words {
            checked.note("the index of the words does not agree with the datums", &[]);
        }
        let mut dropped = Rows::default();
        let mut find = self.file.prepare("select datum from dropped where datum > ?")?;
        let mut rows = find.query([expected.upto])?;
        while let Some(row) = rows.next()? {
            dropped.add(&[row.get(0)?]);
        }
        if dropped != expected.dropped {
            checked.note("the table of what was dropped does not agree with the datums", &[]);
        }
        Ok(())
    }
}
