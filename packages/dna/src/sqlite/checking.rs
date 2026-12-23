//! Checks the file of a store: that SQLite can read all of it, that everything connected is held, and that what is
//! kept beside the datums to find them agrees with the datums.

use super::{packed, place_key, Sqlite, FRACTION, NO_FIELD, SEVERAL_FIELDS, TEXT, WHOLE};
use crate::{
    ask::{Place, Refusal},
    check::{Checked, MOST_PROBLEMS},
    datum::{vocabulary as v, Id, Link, FIRST_MINTED},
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

/// A set of numbers, one bit for each. A store of 30 million datums needs 4 MB.
#[derive(Default)]
struct Marked(Vec<u64>);

impl Marked {
    fn up_to(last: u64) -> Self {
        Marked(vec![0; (last / 64 + 1) as usize])
    }

    fn mark(&mut self, id: u64) {
        if let Some(bits) = self.0.get_mut((id / 64) as usize) {
            *bits |= 1 << (id % 64);
        }
    }

    fn has(&self, id: u64) -> bool {
        self.0
            .get((id / 64) as usize)
            .is_some_and(|bits| bits & (1 << (id % 64)) != 0)
    }
}

/// The rows of a table as one number, in whatever order they come. A row that is lost, added or changed changes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rows {
    count: u64,
    sum: u64,
}

impl Rows {
    fn add(&mut self, row: &[u64]) {
        let mixed = row.iter().fold(0x9e37_79b9_7f4a_7c15, |mixed: u64, part| {
            let mut next = (mixed ^ part).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            next ^= next >> 29;
            next = next.wrapping_mul(0x94d0_49bb_1331_11eb);
            next ^ (next >> 32)
        });
        self.count += 1;
        self.sum = self.sum.wrapping_add(mixed);
    }
}

fn place_row((set, unplaced, position, datum): (i64, bool, f64, i64)) -> [u64; 4] {
    // 0 and -0 are one place to SQLite.
    [set as u64, unplaced.into(), (position + 0.0).to_bits(), datum as u64]
}

/// What the file should hold beside the datums, by the datums themselves.
#[derive(Default)]
struct Expected {
    attached: Rows,
    placed: Rows,
    /// The newest membership of each set, and whether some member says something.
    newest: HashMap<u64, (u64, bool)>,
    saying: Marked,
}

impl Expected {
    fn attach(&mut self, id: u64, links: &[Link]) {
        let mut fields = links.iter().filter(|link| link.role == v::FIELD);
        let field = match (fields.next(), fields.next()) {
            (None, _) => NO_FIELD,
            (Some(field), None) => field.to.0 as i64,
            _ => SEVERAL_FIELDS,
        };
        for (at, link) in links.iter().enumerate() {
            if link.role != v::RECORDED && !links[..at].contains(link) {
                self.attached.add(&[link.to.0, link.role.0, field as u64, id]);
            }
        }
    }

    fn place(&mut self, id: u64, position: Option<f64>, links: &[Link]) {
        let mut members = links.iter().filter(|link| link.role == v::MEMBER).peekable();
        let is_member = members.peek().is_some();
        let says = members.any(|link| self.saying.has(link.to.0));
        for (at, link) in links.iter().enumerate() {
            if link.role != v::SET || links[..at].contains(link) {
                continue;
            }
            let place = Place {
                position,
                membership: Id(id),
            };
            self.placed.add(&place_row(place_key(link.to, &place)));
            if is_member {
                let (newest, is_said) = self.newest.entry(link.to.0).or_default();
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
        let last = self.next()?.0;
        let (mut held, mut texts, mut handles) = (Marked::up_to(last), Marked::up_to(last), Marked::up_to(last));
        let mut expected = Expected {
            saying: Marked::up_to(last),
            ..Expected::default()
        };

        let mut find = self.file.prepare("select id, kind from datum")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let id = row.get::<_, i64>(0)? as u64;
            held.mark(id);
            if row.get::<_, i64>(1)? == TEXT {
                texts.mark(id);
            }
        }

        // Each capture is a run of datums, and its recording comes right after them.
        let mut find = self
            .file
            .prepare("select id, first, by, source, why from recording order by id")?;
        let mut rows = find.query([])?;
        let mut next = FIRST_MINTED;
        while let Some(row) = rows.next()? {
            let (id, first) = (row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u64);
            if first > next {
                checked.note("nothing recorded the datums from {} on", &[Id(next)]);
            }
            for lost in (first.max(next)..id).filter(|id| !held.has(*id)) {
                checked.note("{} was recorded by {} and is not in the store", &[Id(lost), Id(id)]);
                if checked.more {
                    return Ok(());
                }
            }
            next = id + 1;
        }
        let newest: Option<i64> = self.file.query_row("select max(id) from datum", [], |row| row.get(0))?;
        if newest.is_some_and(|newest| newest as u64 >= next) {
            checked.note("nothing recorded the datums from {} on", &[Id(next)]);
        }
        drop(rows);
        let mut rows = find.query([])?;
        let mut recordings = vec![];
        while let Some(row) = rows.next()? {
            let id = row.get::<_, i64>(0)? as u64;
            held.mark(id);
            let mut links = vec![];
            for (at, role) in [(2, v::BY), (3, v::FROM), (4, v::WHY)] {
                let to: Option<i64> = row.get(at)?;
                links.extend(to.map(|to| Link {
                    role,
                    to: Id(to as u64),
                }));
            }
            expected.attach(id, &links);
            // What a recording connects can be a later datum of the same capture, so it is looked at in the end.
            recordings.extend(
                links
                    .iter()
                    .filter(|link| !held.has(link.to.0))
                    .map(|link| (id, link.to)),
            );
        }
        for (id, to) in recordings.into_iter().filter(|(_, to)| !held.has(to.0)) {
            checked.note("the recording {} connects {}, which is not in the store", &[Id(id), to]);
        }

        let mut attached = Rows::default();
        let mut find = self.file.prepare("select target, role, field, datum from attached")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let part = |at| row.get::<_, i64>(at).map(|part| part as u64);
            let row = [part(0)?, part(1)?, part(2)?, part(3)?];
            attached.add(&row);
            if row[1] == v::SUBJECT.0 && (row[2] == v::TEXT.0 || row[2] == SEVERAL_FIELDS as u64) {
                expected.saying.mark(row[0]);
            }
        }

        let mut find = self.file.prepare("select id, kind, content, links from datum")?;
        let mut rows = find.query([])?;
        while let Some(row) = rows.next()? {
            let id = row.get::<_, i64>(0)? as u64;
            if id >= FIRST_MINTED {
                checked.datums += 1;
            }
            let ValueRef::Blob(links) = row.get_ref(3)? else {
                checked.note("the connections of {} cannot be read", &[Id(id)]);
                continue;
            };
            if links.is_empty() {
                continue;
            }
            let Some(links) = packed::unpack(links) else {
                checked.note("the connections of {} cannot be read", &[Id(id)]);
                continue;
            };
            for link in &links {
                for to in [link.role, link.to] {
                    if !held.has(to.0) {
                        checked.note("{} connects {}, which is not in the store", &[Id(id), to]);
                    }
                }
                if link.role == v::ALIAS {
                    handles.mark(link.to.0);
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
        self.check_found_by(
            checked,
            &expected,
            &attached,
            |id| handles.has(id) && texts.has(id),
            last,
        )
    }

    /// The tables that only serve to find datums. Asking goes wrong when one of them does not agree with the datums.
    fn check_found_by(
        &self,
        checked: &mut Checked,
        expected: &Expected,
        attached: &Rows,
        is_handle: impl Fn(u64) -> bool,
        last: u64,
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
            let (set, membership) = (row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u64);
            newest += 1;
            agrees &= expected.newest.get(&set) == Some(&(membership, true));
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
        if wrong > 0 || count != (0..=last).filter(|id| is_handle(*id)).count() as u64 {
            checked.note("the table of the handles does not agree with the datums", &[]);
        }
        Ok(())
    }
}
