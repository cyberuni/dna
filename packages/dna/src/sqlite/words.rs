//! What is kept to find datums by their words: an index in SQLite that keeps no text, fed with the words as DNA splits
//! them. It only proposes. A store whose datums were captured before it had one is prepared in steps.

use super::{number, stored::stored, Sqlite, DROPPED, TEXT};
use crate::{
    ask::{
        words::{self, form, split},
        Proposed, Refusal, Toward, Words,
    },
    datum::Id,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{BTreeSet, HashSet};

/// `secure-delete` takes a word out of the file when its datum goes, and not only out of the answers. `columnsize=0`
/// keeps no number of words for each text, and `content=''` keeps no text.
const INDEX: &str = "
create virtual table words using fts5(said, content='', tokenize='ascii', detail=none, columnsize=0, prefix='1 2 3');
insert into words (words, rank) values ('secure-delete', 1);
";

/// `prepared.upto`: the datums up to this number are not in the index yet, and 0 when all are.
const TABLES: &str = "
create table prepared (upto integer not null, rule text not null);
create table dropped (datum integer primary key);
";

/// The most text that is made ready in one step, so that a request does not wait long for it. A longer text goes alone.
const TEXT_AT_ONCE: usize = 1_000_000;
/// The most texts that one erasure or drop takes out of the index one by one. For more, it is quicker to write the whole
/// index anew.
const ONE_BY_ONE: usize = 400;

/// More of them would make an expression that SQLite refuses. The text is looked at anyway.
const MOST_TERMS: usize = 32;
/// The most characters of a beginning that the index keeps apart, as `INDEX` says.
const LONGEST_BEGINNING: usize = 3;
/// The most characters of a word that the index is given and asked for. A longer word is looked at in its text.
const LONGEST_TERM: usize = 256;

fn last_datum(file: &Connection) -> rusqlite::Result<i64> {
    file.query_row("select max(0, coalesce(max(id), 0)) from datum", [], |row| row.get(0))
}

/// Sets the index up, with every datum that the store holds left to prepare.
pub(super) fn set_up(file: &Connection) -> rusqlite::Result<()> {
    file.execute_batch(TABLES)?;
    file.execute_batch(INDEX)?;
    let upto = last_datum(file)?;
    file.execute("insert into prepared values (?, ?)", params![upto, words::rule()])?;
    Ok(())
}

/// Begins the index anew when it was made by another rule of what a word is, and so would not fit what this DNA takes
/// out of it.
pub(super) fn keep_to_the_rule(file: &Connection) -> rusqlite::Result<()> {
    let rule: String = file.query_row("select rule from prepared", [], |row| row.get(0))?;
    if rule != words::rule() {
        file.execute_batch("drop table words")?;
        file.execute_batch(INDEX)?;
        let upto = last_datum(file)?;
        file.execute("update prepared set upto = ?, rule = ?", params![upto, words::rule()])?;
    }
    Ok(())
}

/// What the index is given for a text, each once: its words, and for a word of a script without spaces each pair of
/// neighbours and the last character, so that any part of it is found.
pub(super) fn terms(text: &str) -> Vec<String> {
    let form = form(text);
    let mut terms = vec![];
    for word in split(&form) {
        if !word.anywhere {
            terms.push(word.text.to_owned());
            continue;
        }
        let mut before = None;
        for (at, one) in word.text.char_indices() {
            if let Some(before) = before.replace(at) {
                terms.push(word.text[before..at + one.len_utf8()].to_owned());
            }
        }
        terms.extend(before.map(|at| word.text[at..].to_owned()));
    }
    for term in &mut terms {
        if let Some((end, _)) = term.char_indices().nth(LONGEST_TERM) {
            term.truncate(end);
        }
    }
    terms.sort_unstable();
    terms.dedup();
    terms
}

/// The question to the index. Every word it gives may be asked for, so none has a sign that means something to it.
/// `goes_on` says whether the index has a longer word that begins with one.
fn expression(words: &Words, goes_on: impl Fn(&str) -> Result<bool, Refusal>) -> Result<String, Refusal> {
    let mut terms = vec![];
    for word in words.iter() {
        let chars: Vec<char> = word.text.chars().take(LONGEST_TERM).collect();
        if word.anywhere && chars.len() > 1 {
            terms.extend(
                chars
                    .windows(2)
                    .map(|pair| format!("\"{}\"", pair.iter().collect::<String>())),
            );
        } else {
            // The index first gathers all that a beginning stands for, unless it is so short that this is kept. A whole word it
            // can give one by one, so a word that no other begins with is asked for as a whole.
            let whole = chars.len() > LONGEST_BEGINNING && !goes_on(&word_of(&chars))?;
            terms.push(format!("\"{}\"{}", word_of(&chars), if whole { "" } else { " *" }));
        }
    }
    // The longest say the most.
    terms.sort_by_key(|term| std::cmp::Reverse(term.len()));
    terms.truncate(MOST_TERMS);
    Ok(terms.join(" "))
}

fn word_of(chars: &[char]) -> String {
    chars.iter().collect()
}

/// Whether whatever the index gives for these words holds them. Pairs of characters need not stand in a row, and the
/// index was asked for only a part of very many or very long words.
fn is_exact(words: &Words) -> bool {
    words.iter().count() <= MOST_TERMS
        && words
            .iter()
            .all(|word| !word.anywhere && word.text.chars().count() <= LONGEST_TERM)
}

impl Sqlite {
    /// The datums up to this number are not in the index.
    pub(super) fn unprepared(&self) -> Result<i64, Refusal> {
        let mut find = self.file.prepare_cached("select upto from prepared")?;
        Ok(find.query_row([], |row| row.get(0))?)
    }

    pub(super) fn index_text(&self, id: i64, text: &str) -> Result<(), Refusal> {
        let terms = terms(text);
        if !terms.is_empty() {
            let mut keep = self
                .file
                .prepare_cached("insert into words (rowid, said) values (?, ?)")?;
            keep.execute(params![id, terms.join(" ")])?;
        }
        Ok(())
    }

    /// Takes a text out of the index, and notes the words that went. SQLite has to be told exactly what it was given,
    /// so this comes before the text is gone from its datum.
    pub(super) fn unindex_text(&self, id: i64, text: &str, gone: &mut BTreeSet<String>) -> Result<(), Refusal> {
        let terms = terms(text);
        if !terms.is_empty() && id > self.unprepared()? {
            let mut forget = self
                .file
                .prepare_cached("insert into words (words, rowid, said) values ('delete', ?, ?)")?;
            forget.execute(params![id, terms.join(" ")])?;
            gone.extend(terms);
        }
        Ok(())
    }

    /// SQLite takes a word out of the pages of the index, and not out of its list of the pages, which holds the beginning
    /// of the first word of each, at times the whole word. When such a beginning is one of a word that went, and of no
    /// word that stays, the index is written anew from what stays.
    pub(super) fn leave_no_beginning(&self, gone: &BTreeSet<String>) -> Result<(), Refusal> {
        if gone.is_empty() {
            return Ok(());
        }
        self.file.execute_batch(
            "insert into words (words) values ('flush');
             create virtual table if not exists temp.stays using fts5vocab(main, words, row);",
        )?;
        let mut find = self.file.prepare_cached("select term from words_idx")?;
        // The first byte of each says which index of beginnings it is of.
        let listed = find.query_map([], |row| Ok(row.get_ref(0)?.as_bytes()?.get(1..).map(<[u8]>::to_vec)))?;
        let listed: HashSet<Vec<u8>> = listed.filter_map(Result::transpose).collect::<Result<_, _>>()?;
        let mut checked = HashSet::new();
        let mut next = self
            .file
            .prepare_cached("select cast(term as blob) from temp.stays where term >= cast(?1 as text) limit 1")?;
        for word in gone {
            for long in 1..=word.len() {
                let beginning = &word.as_bytes()[..long];
                if !listed.contains(beginning) || !checked.insert(beginning) {
                    continue;
                }
                let found: Option<Vec<u8>> = next.query_row([beginning], |row| row.get(0)).optional()?;
                if !found.is_some_and(|found| found.starts_with(beginning)) {
                    return self.write_the_index_anew();
                }
            }
        }
        Ok(())
    }

    /// Merges the whole index into one new part. SQLite does that only when there are two parts, so one is made with a
    /// row that is no datum's.
    fn write_the_index_anew(&self) -> Result<(), Refusal> {
        self.file.execute_batch(
            "insert into words (rowid, said) values (0, '0');
             insert into words (words) values ('flush');
             insert into words (words) values ('optimize');
             insert into words (words, rowid, said) values ('delete', 0, '0');
             insert into words (words) values ('flush');",
        )?;
        Ok(())
    }

    /// Takes texts out of the index while `go` empties their datums, and leaves nothing of their words. SQLite takes a
    /// few out one by one. For many it is far quicker to only mark them, and to write the index anew.
    pub(super) fn taking_out(
        &self,
        ids: &[Id],
        go: impl FnOnce(&mut BTreeSet<String>) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let upto = self.unprepared()?;
        let mut is_text = self
            .file
            .prepare_cached("select 1 from datum where id = ? and kind = ?")?;
        let mut texts = 0;
        for id in ids.iter().map(|id| stored(*id)).filter(|id| *id > upto) {
            texts += usize::from(is_text.exists([id, TEXT])?);
            if texts > ONE_BY_ONE {
                break;
            }
        }
        let mut gone = BTreeSet::new();
        if texts <= ONE_BY_ONE {
            go(&mut gone)?;
            return self.leave_no_beginning(&gone);
        }
        // All of this is in the transaction of the caller, so whatever stops it half way also takes the setting back.
        self.take_words_from_the_file(false)?;
        go(&mut gone)?;
        self.write_the_index_anew()?;
        self.take_words_from_the_file(true)
    }

    fn take_words_from_the_file(&self, at_once: bool) -> Result<(), Refusal> {
        let mut set = self
            .file
            .prepare_cached("insert into words (words, rank) values ('secure-delete', ?)")?;
        set.execute([at_once])?;
        Ok(())
    }

    /// Prepares the newest of what is left, at most `most` datums and about `TEXT_AT_ONCE` of text, all or none.
    pub(super) fn prepare_some(&self, most: usize) -> Result<bool, Refusal> {
        if self.unprepared()? == 0 {
            return Ok(false);
        }
        self.change(|| {
            let mut find = self.file.prepare_cached(
                "select id, kind, iif(kind = ?3, content, null) from datum where id <= ?1 and id > 0
                 order by id desc limit ?2",
            )?;
            let most = i64::try_from(most).unwrap_or(i64::MAX);
            let mut rows = find.query(params![self.unprepared()?, most, TEXT])?;
            let (mut taken, mut lowest, mut long, mut is_full) = (0, 0, 0, false);
            while let Some(row) = rows.next()? {
                let (id, kind): (i64, i64) = (row.get(0)?, row.get(1)?);
                if kind == TEXT {
                    let text: String = row.get(2)?;
                    long += text.len();
                    if long > TEXT_AT_ONCE && taken > 0 {
                        is_full = true;
                        break;
                    }
                    self.index_text(id, &text)?;
                } else if kind == DROPPED {
                    self.note_dropped(id)?;
                }
                (taken, lowest) = (taken + 1, id);
            }
            drop(rows);
            let upto = if taken < most && !is_full { 0 } else { lowest - 1 };
            self.file.execute("update prepared set upto = ?", [upto])?;
            Ok::<_, Refusal>(upto > 0)
        })
    }

    pub(super) fn note_dropped(&self, id: i64) -> Result<(), Refusal> {
        let mut keep = self.file.prepare_cached("insert or ignore into dropped values (?)")?;
        keep.execute([id])?;
        Ok(())
    }

    /// The index for what is prepared, and every text for what is not. Both are read in the same order.
    pub(super) fn find_holding(
        &self,
        words: &Words,
        after: Option<Id>,
        way: Toward,
        most: usize,
    ) -> Result<Vec<Proposed>, Refusal> {
        let upto = self.unprepared()?;
        let mut found = vec![];
        match way {
            Toward::Start => {
                let before = after.map_or(i64::MAX, stored);
                self.in_index(
                    words,
                    "rowid > ?2 and rowid < ?3 order by rowid desc",
                    [upto, before],
                    most,
                    &mut found,
                )?;
                let below = before.min(upto.saturating_add(1));
                self.in_texts(
                    words,
                    "id > ?2 and id < ?3 order by id desc",
                    [0, below],
                    most,
                    &mut found,
                )?;
            }
            Toward::End => {
                let after = after.map_or(0, stored).max(0);
                self.in_texts(
                    words,
                    "id > ?2 and id <= ?3 order by id",
                    [after, upto],
                    most,
                    &mut found,
                )?;
                let above = after.max(upto);
                self.in_index(
                    words,
                    "rowid > ?2 and rowid <= ?3 order by rowid",
                    [above, i64::MAX],
                    most,
                    &mut found,
                )?;
            }
        }
        Ok(found)
    }

    fn in_index(
        &self,
        words: &Words,
        range: &str,
        [from, to]: [i64; 2],
        most: usize,
        found: &mut Vec<Proposed>,
    ) -> Result<(), Refusal> {
        let missing = i64::try_from(most - found.len()).unwrap_or(i64::MAX);
        if missing == 0 {
            return Ok(());
        }
        let sql = format!("select rowid from words where words match ?1 and {range} limit ?4");
        let mut find = self.file.prepare_cached(&sql)?;
        let certain = is_exact(words);
        let asked = expression(words, |word| self.goes_on(word))?;
        let proposed = find.query_map(params![asked, from, to, missing], |row| {
            Ok(Proposed {
                datum: number(row, 0)?,
                certain,
            })
        })?;
        for one in proposed {
            found.push(one?);
        }
        Ok(())
    }

    /// Whether the index has a word that begins with this one and is longer.
    fn goes_on(&self, word: &str) -> Result<bool, Refusal> {
        self.file
            .execute_batch("create virtual table if not exists temp.said using fts5vocab(main, words, instance)")?;
        let mut find = self
            .file
            .prepare_cached("select term from temp.said where term >= ? limit 1")?;
        // No character of a word comes before this one.
        let next = find.query_row([format!("{word}\u{1}")], |row| {
            Ok(row.get_ref(0)?.as_bytes()?.starts_with(word.as_bytes()))
        });
        Ok(next.optional()?.unwrap_or(false))
    }

    fn in_texts(
        &self,
        words: &Words,
        range: &str,
        [from, to]: [i64; 2],
        most: usize,
        found: &mut Vec<Proposed>,
    ) -> Result<(), Refusal> {
        // Nothing is left to prepare in most stores.
        if found.len() == most || to <= from {
            return Ok(());
        }
        let sql = format!("select id, content from datum where kind = ?1 and {range}");
        let mut find = self.file.prepare_cached(&sql)?;
        let mut rows = find.query([TEXT, from, to])?;
        while found.len() < most {
            let Some(row) = rows.next()? else { break };
            if words.held_by(&row.get::<_, String>(1)?) {
                found.push(Proposed {
                    datum: number(row, 0)?,
                    certain: true,
                });
            }
        }
        Ok(())
    }

    pub(super) fn find_dropped(&self, after: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let after = after.map_or(0, stored).max(0);
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let mut find = self
            .file
            .prepare_cached("select datum from dropped where datum > ? order by datum limit ?")?;
        let found = find.query_map([after, limit], |row| number(row, 0))?;
        let mut found: Vec<Id> = found.collect::<Result<_, _>>()?;
        // Those not yet prepared are not noted yet.
        let upto = self.unprepared()?;
        if after < upto {
            let mut find = self
                .file
                .prepare_cached("select id from datum where id > ?1 and id <= ?2 and kind = ?3 order by id limit ?4")?;
            for id in find.query_map([after, upto, DROPPED, limit], |row| number(row, 0))? {
                found.push(id?);
            }
            found.sort_unstable();
            found.dedup();
            found.truncate(most);
        }
        Ok(found)
    }
}

/// Whether the index was ever set up.
pub(super) fn is_set_up(file: &Connection) -> rusqlite::Result<bool> {
    let one = "select 1 from sqlite_schema where name = 'prepared'";
    Ok(file.query_row(one, [], |_| Ok(())).optional()?.is_some())
}
