//! Copying a store: `.agents/spec/store/copy`. First the store by itself, then the `dna` command.
#![cfg(unix)]

use dna::{
    ask::{Network, Reader, Reading, Refusal, Settings},
    capture::*,
    copy::{elsewhere, CopyRefusal, Request},
    datum::{vocabulary as v, *},
    follow::BEGINNING,
    forget,
    sqlite::{Begun, OpenRefusal, Settled, Sqlite},
    store::Store,
};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const NOW: i64 = 1_800_000_000_000_000;

fn new(place: &Path) -> (Sqlite, Id) {
    let mut store = Sqlite::open(place).unwrap();
    let me = Who::Named("me".into());
    let view = NewView {
        name: "copying".into(),
        by: Some(me.clone()),
        include: vec![me],
        ..Default::default()
    };
    let capture = view.capture(&store).unwrap();
    let me = store.capture(&capture, NOW).unwrap().recording.by;
    (store, me)
}

fn main_view(store: &Sqlite) -> Option<Id> {
    views(store).unwrap().first().copied()
}

fn say(store: &mut Sqlite, text: &str, me: Id) -> Id {
    let capture = Capture {
        datums: vec![NewDatum::saying(text)],
        by: Some(me.into()),
        view: main_view(store),
        ..Default::default()
    };
    store.capture(&capture, NOW).unwrap().ids()[0]
}

fn begin(store: &mut Sqlite, place: &Path, me: Id) -> Result<Begun, CopyRefusal> {
    let request = Request {
        place: place.into(),
        by: me,
        why: None,
    };
    store.begin_copy(&request, NOW)
}

fn copy(store: &mut Sqlite, place: &Path, me: Id) -> Id {
    let begun = begin(store, place, me).unwrap();
    let (token, record) = (begun.token.clone(), begun.record);
    begun.write(|| true).unwrap();
    assert_eq!(store.settle_copy(&token, NOW).unwrap(), Settled::Finished);
    record
}

fn files(folder: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    found
}

fn holds(file: &Path, text: &str) -> bool {
    let bytes = fs::read(file).unwrap();
    bytes.windows(text.len()).any(|part| part == text.as_bytes())
}

fn is_withdrawn(store: &Sqlite, record: Id) -> bool {
    !store.attached(record, Some(v::COPIED)).unwrap().is_empty()
}

#[test]
fn a_copy_holds_everything_up_to_its_record_and_nothing_later() {
    let folder = tempfile::tempdir().unwrap();
    let (mut store, me) = new(&folder.path().join("a.dna"));
    say(&mut store, "before", me);
    let place = folder.path().join("b.dna");
    let begun = begin(&mut store, &place, me).unwrap();
    let (token, last) = (begun.token.clone(), begun.recording.id);
    assert_eq!(
        store.last().unwrap().unwrap().id,
        last,
        "R709: recorded before it is written"
    );
    let later = say(&mut store, "said-too-late", me);
    begun.write(|| true).unwrap();
    assert_eq!(store.settle_copy(&token, NOW).unwrap(), Settled::Finished);
    assert!(!holds(&place, "said-too-late"), "R700");
    assert_eq!(
        files(folder.path())
            .iter()
            .filter(|name| name.starts_with("b.dna"))
            .count(),
        1,
        "R702"
    );

    let moved = folder.path().join("moved.dna");
    fs::rename(&place, &moved).unwrap();
    let copied = Sqlite::open(&moved).unwrap();
    let upto: Vec<_> = store.changes(BEGINNING, usize::MAX).unwrap();
    let upto: Vec<_> = upto.into_iter().filter(|change| change.recording.id <= last).collect();
    assert_eq!(copied.changes(BEGINNING, usize::MAX).unwrap(), upto, "R700, R702, R719");
    assert!(copied.find(later).unwrap().is_none(), "R700");
    assert_eq!(views(&copied).unwrap(), views(&store).unwrap(), "R715");
}

#[test]
fn a_copy_answers_the_same_of_lines_and_removals() {
    let folder = tempfile::tempdir().unwrap();
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let [ann, job] = ["ann", "job"].map(|text| say(&mut store, text, me));
    let mut put = |datum: NewDatum| {
        let capture = Capture {
            datums: vec![datum],
            by: Some(me.into()),
            view: main_view(&store),
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap().ids()[0]
    };
    let nurse = put(NewDatum::fact(ann, job)
        .with("nurse")
        .link(v::STARTS_AT, Ref::Recording));
    let vet = put(NewDatum::fact(ann, job).with("vet").link(v::ADDED_BESIDE, job));
    let cook = put(NewDatum::fact(ann, job).with("cook").link(v::ADDED_BESIDE, job));
    put(NewDatum::new().link(v::REMOVES, vet).link(v::STARTS_AT, Ref::Recording));
    let place = folder.path().join("b.dna");
    copy(&mut store, &place, me);
    let copied = Sqlite::open(&place).unwrap();
    let state = |store: &Sqlite| {
        let view = views(store).unwrap()[0];
        let reader = Reader::new(store, &Settings::of(view, NOW)).unwrap();
        let state = reader.field(ann, job).unwrap().remove(0);
        (reader.others(ann, &state).unwrap(), state)
    };
    assert_eq!(state(&copied), state(&store), "R700");
    let Reading::Facts(facts) = state(&copied).1.reading else {
        panic!("facts");
    };
    let held: Vec<Id> = facts.iter().map(|one| one.fact.id).collect();
    assert_eq!(held, [nurse, cook], "ask#R1019, ask#R1032");
}

#[test]
fn no_two_copies_give_the_same_identity() {
    let folder = tempfile::tempdir().unwrap();
    let at = |name: &str| folder.path().join(name);
    let (mut store, me) = new(&at("a.dna"));
    copy(&mut store, &at("b.dna"), me);
    for twin in ["c.dna", "d.dna"] {
        fs::copy(at("b.dna"), at(twin)).unwrap();
    }
    let mut marks = HashSet::from([store.marks().unwrap()[0].1.clone()]);
    for name in ["b.dna", "c.dna", "d.dna"] {
        let mut copied = Sqlite::open(&at(name)).unwrap();
        let first = copied.marks().unwrap();
        let said = say(&mut copied, name, me);
        assert!(said >= first[1].0, "R716");
        assert!(marks.insert(first[1].1.clone()), "R716");
        // A copy of a copy, and opening again, which draws nothing new.
        let of_it = at(&format!("{name}.dna"));
        copy(&mut copied, &of_it, me);
        drop(copied);
        assert_eq!(Sqlite::open(&at(name)).unwrap().marks().unwrap(), first, "R716");
        let third = Sqlite::open(&of_it).unwrap().marks().unwrap();
        assert_eq!(third[..2], first[..], "R716");
        assert!(marks.insert(third[2].1.clone()), "R716");
    }
    assert_eq!(marks.len(), 7);
}

#[test]
fn what_was_erased_is_not_in_a_copy() {
    let folder = tempfile::tempdir().unwrap();
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let secret = say(&mut store, "the-first-secret", me);
    let same = say(&mut store, "kept-by-another", me);
    let also = say(&mut store, "kept-by-another", me);
    // Another reader holds the log up, so the erasure stays pending.
    let reader = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    let place = folder.path().join("b.dna");
    reader
        .at_one_moment(|reader| {
            assert!(reader.find(secret).unwrap().is_some());
            let request = forget::Request {
                datums: vec![secret, same],
                fields: vec![],
                by: me,
                why: None,
                what: Default::default(),
                view: None,
            };
            assert!(store.erase(&request, NOW).unwrap().pending);
            copy(&mut store, &place, me);
        })
        .unwrap();
    assert!(!holds(&place, "the-first-secret"), "R713");
    assert!(holds(&place, "kept-by-another"), "R713");
    let copied = Sqlite::open(&place).unwrap();
    assert_eq!(copied.erasure(secret).unwrap(), Some(forget::Erasure::Finished), "R713");
    assert_eq!(
        copied.find(also).unwrap().unwrap().content(),
        Some(&"kept-by-another".into())
    );
}

#[cfg(unix)]
#[test]
fn a_copy_in_a_folder_that_cannot_be_opened_leaves_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    let closed = folder.path().join("closed");
    fs::create_dir(&closed).unwrap();
    let allow = |mode| fs::set_permissions(&closed, fs::Permissions::from_mode(mode)).unwrap();
    allow(0o300);
    if fs::read_dir(&closed).is_ok() {
        return; // An administrator can read every folder.
    }
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let begun = begin(&mut store, &closed.join("b.dna"), me).unwrap();
    let (token, record) = (begun.token.clone(), begun.record);
    let made = begun.write(|| true);
    let settled = store.settle_copy(&token, NOW).unwrap();
    allow(0o700);
    assert!(matches!(made, Err(CopyRefusal::NotFinished(_))), "R711: {made:?}");
    assert_eq!(settled, Settled::Withdrawn, "R711");
    assert_eq!(files(&closed), [] as [String; 0], "R711");
    assert!(is_withdrawn(&store, record), "R711");
}

/// As when the disk does not confirm the name of the copy, after the copy got it.
#[test]
fn a_copy_that_fails_at_its_place_is_taken_away() {
    let folder = tempfile::tempdir().unwrap();
    let far = folder.path().join("far");
    fs::create_dir(&far).unwrap();
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let fail = |store: &mut Sqlite| {
        let begun = begin(store, &far.join("b.dna"), me).unwrap();
        let (token, record) = (begun.token.clone(), begun.record);
        begun.write(|| true).unwrap();
        (token, record)
    };
    let (token, record) = fail(&mut store);
    assert_eq!(store.end_copy(&token, false, NOW).unwrap(), Settled::Withdrawn, "R711");
    assert_eq!(files(&far), [] as [String; 0], "R711");
    assert!(is_withdrawn(&store, record), "R711");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let allow = |mode| fs::set_permissions(&far, fs::Permissions::from_mode(mode)).unwrap();
        let (token, record) = fail(&mut store);
        allow(0o500);
        if fs::write(far.join("probe"), "").is_ok() {
            return; // An administrator can write everywhere.
        }
        // It cannot be removed now, and is not taken for a finished copy later.
        assert_eq!(store.end_copy(&token, false, NOW).unwrap(), Settled::Left, "R711");
        assert!(store.settle_copies(&HashSet::new(), NOW).unwrap(), "R711");
        assert!(!is_withdrawn(&store, record), "R711");
        allow(0o700);
        assert!(!store.settle_copies(&HashSet::new(), NOW).unwrap(), "R711");
        assert_eq!(files(&far), [] as [String; 0], "R711");
        assert!(is_withdrawn(&store, record), "R711");
    }
}

#[test]
fn a_copy_that_was_cut_short_leaves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("b.dna");
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let ended = begin(&mut store, &place, me).unwrap();
    let (token, record) = (ended.token.clone(), ended.record);
    assert!(
        matches!(ended.write(|| false), Err(CopyRefusal::NotFinished(_))),
        "R711"
    );
    assert_eq!(store.settle_copy(&token, NOW).unwrap(), Settled::Withdrawn);
    assert!(is_withdrawn(&store, record), "R711");
    assert_eq!(store.last().unwrap().unwrap().by, me, "R711");

    // DNA stops: once before anything is written, and once in the middle.
    let first = begin(&mut store, &place, me).unwrap().record;
    let second = folder.path().join("c.dna");
    let middle = begin(&mut store, &second, me).unwrap();
    let half = beside(&second, &format!(".copying-{}", middle.token));
    fs::write(&half, "half of it").unwrap();
    fs::write(beside(&half, "-wal"), "a log").unwrap();
    let (kept, middle) = (beside(&second, ".copying-notes"), middle.record);
    fs::write(&kept, "mine").unwrap();
    drop(store);
    let mut store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    assert!(!store.settle_copies(&HashSet::new(), NOW).unwrap());
    assert!(is_withdrawn(&store, first) && is_withdrawn(&store, middle), "R712");
    let left: Vec<_> = files(folder.path())
        .into_iter()
        .filter(|name| !name.starts_with("a.dna"))
        .collect();
    assert_eq!(left, ["c.dna.copying-notes"], "R712");
}

#[test]
fn a_copy_that_was_finished_stays_when_dna_stops() {
    let folder = tempfile::tempdir().unwrap();
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let mut records = vec![];
    for (name, moved) in [("b.dna", None), ("c.dna", Some("elsewhere.dna"))] {
        let begun = begin(&mut store, &folder.path().join(name), me).unwrap();
        records.push(begun.record);
        begun.write(|| true).unwrap();
        if let Some(moved) = moved {
            fs::rename(folder.path().join(name), folder.path().join(moved)).unwrap();
        }
    }
    assert!(!store.settle_copies(&HashSet::new(), NOW).unwrap());
    assert!(records.iter().all(|record| !is_withdrawn(&store, *record)), "R712");
    let left: Vec<_> = files(folder.path())
        .into_iter()
        .filter(|name| !name.starts_with("a.dna"))
        .collect();
    assert_eq!(left, ["b.dna", "elsewhere.dna"], "R712");
    // The copies hold a note of their own making, and leave it alone.
    let mut copied = Sqlite::open(&folder.path().join("b.dna")).unwrap();
    let before = copied.last().unwrap();
    assert!(!copied.settle_copies(&HashSet::new(), NOW).unwrap());
    assert_eq!(copied.last().unwrap(), before, "R721");
}

/// A person copies the files of the store while DNA makes a copy of it, and opens what they got.
#[test]
fn a_store_that_was_copied_by_hand_meanwhile_ends_the_copy() {
    let folder = tempfile::tempdir().unwrap();
    let at = |name: &str| folder.path().join(name);
    let (mut store, me) = new(&at("a.dna"));
    let begun = begin(&mut store, &at("b.dna"), me).unwrap();
    let (token, record) = (begun.token.clone(), begun.record);
    for ending in ["", "-wal"] {
        fs::copy(at(&format!("a.dna{ending}")), at(&format!("c.dna{ending}"))).unwrap();
    }
    let told = begun.write(|| {
        let mut by_hand = Sqlite::open(&at("c.dna")).unwrap();
        assert!(!by_hand.settle_copies(&HashSet::new(), NOW).unwrap(), "R721");
        true
    });
    assert!(matches!(told, Err(CopyRefusal::NotFinished(_))), "R721");
    assert_eq!(store.settle_copy(&token, NOW).unwrap(), Settled::Withdrawn, "R711");
    assert!(is_withdrawn(&store, record), "R711");
    assert!(!at("b.dna").exists(), "R711");
}

#[test]
fn a_disk_that_is_away_is_cleaned_up_when_it_is_back() {
    let folder = tempfile::tempdir().unwrap();
    let (disk, away) = (folder.path().join("disk"), folder.path().join("away"));
    fs::create_dir(&disk).unwrap();
    let (mut store, me) = new(&folder.path().join("a.dna"));
    let begun = begin(&mut store, &disk.join("b.dna"), me).unwrap();
    let (token, record) = (begun.token.clone(), begun.record);
    fs::rename(&disk, &away).unwrap();
    assert!(begun.write(|| true).is_err());
    assert_eq!(store.settle_copy(&token, NOW).unwrap(), Settled::Left, "R711");
    assert!(!is_withdrawn(&store, record), "R711");
    fs::rename(&away, &disk).unwrap();
    assert!(!store.settle_copies(&HashSet::new(), NOW).unwrap(), "R711");
    assert!(is_withdrawn(&store, record) && files(&disk).is_empty(), "R711");
}

#[test]
fn a_copy_never_takes_a_place_that_is_taken() {
    let folder = tempfile::tempdir().unwrap();
    let at = |name: &str| folder.path().join(name);
    let (mut store, me) = new(&at("a.dna"));
    let (mut other, other_me) = new(&at("other.dna"));
    fs::write(at("file"), "mine").unwrap();
    fs::create_dir(at("folder")).unwrap();
    std::os::unix::fs::symlink(at("nowhere"), at("link")).unwrap();
    for name in ["file", "folder", "link"] {
        assert_eq!(
            begin(&mut store, &at(name), me).err(),
            Some(CopyRefusal::Taken(at(name))),
            "R705"
        );
    }
    for ending in ["-wal", "-shm", "-journal", ".lock", ".door"] {
        let left = beside(&at("b.dna"), ending);
        fs::write(&left, "old").unwrap();
        assert_eq!(
            begin(&mut store, &at("b.dna"), me).err(),
            Some(CopyRefusal::Taken(left.clone())),
            "R705"
        );
        assert_eq!(fs::read(&left).unwrap(), b"old", "R705");
        fs::remove_file(left).unwrap();
    }
    let before = (files(folder.path()), store.last().unwrap());
    let begun = begin(&mut store, &at("b.dna"), me).unwrap();
    let claim = beside(&at("b.dna"), ".copying");
    // Of the same store, and of another one.
    assert_eq!(
        begin(&mut store, &at("b.dna"), me).err(),
        Some(CopyRefusal::Taken(claim.clone())),
        "R705"
    );
    assert_eq!(
        begin(&mut other, &at("b.dna"), other_me).err(),
        Some(CopyRefusal::Taken(claim)),
        "R705"
    );
    // Something appears after it was begun.
    fs::write(at("b.dna"), "new here").unwrap();
    let token = begun.token.clone();
    assert!(matches!(begun.write(|| true), Err(CopyRefusal::NotFinished(_))), "R723");
    assert_eq!(store.settle_copy(&token, NOW).unwrap(), Settled::Withdrawn);
    assert_eq!(fs::read(at("b.dna")).unwrap(), b"new here", "R723");
    fs::remove_file(at("b.dna")).unwrap();
    assert_eq!(files(folder.path()), before.0, "R705");
    assert!(
        matches!(begin(&mut store, &at("no/b.dna"), me), Err(CopyRefusal::BadPlace(_))),
        "R706"
    );
}

#[test]
fn an_erasure_names_the_copies_that_may_hold_the_content() {
    let folder = tempfile::tempdir().unwrap();
    let at = |name: &str| folder.path().join(name);
    let (mut store, me) = new(&at("a.dna"));
    let early = copy(&mut store, &at("early.dna"), me);
    let secret = say(&mut store, "secret", me);
    let held = copy(&mut store, &at("held.dna"), me);
    let ended = begin(&mut store, &at("ended.dna"), me).unwrap();
    let token = ended.token.clone();
    drop(ended);
    store.settle_copy(&token, NOW).unwrap();
    // A person says that no copy was made, and that something else is one.
    let forged = [
        NewDatum::new().link(v::WITHDRAWS, held),
        NewDatum::new().link(v::TYPED, secret).link(v::TYPE, v::COPIED),
        NewDatum::new().link(v::TYPED, held).link(v::TYPE, v::COPIED),
    ];
    let view = main_view(&store);
    let capture = |datums: Vec<NewDatum>| Capture {
        datums,
        by: Some(me.into()),
        view,
        ..Default::default()
    };
    store.capture(&capture(forged.into()), NOW).unwrap();
    let role = capture(vec![NewDatum::new().link(v::COPIED, held)]);
    assert_eq!(store.capture(&role, NOW), Err(CaptureRefusal::OnlyDnaWrites(0)), "R117");
    let request = |id| forget::Request {
        datums: vec![id],
        fields: vec![],
        by: me,
        why: None,
        what: Default::default(),
        view: None,
    };
    assert_eq!(
        store.erase(&request(held), NOW),
        Err(forget::EraseRefusal::NotAllowed(held)),
        "R414"
    );
    store.erase(&request(secret), NOW).unwrap();
    let late = copy(&mut store, &at("late.dna"), me);
    let found = elsewhere(&store, &[secret], None).unwrap();
    assert_eq!(
        (found.copies, found.copied_from),
        (vec![held], false),
        "R430, R121: not {early:?} or {late:?}"
    );

    // The copy that holds it says that others may, and does not name itself.
    let mut copied = Sqlite::open(&at("held.dna")).unwrap();
    let own = copied.marks().unwrap()[1].0;
    assert!(copied.find(secret).unwrap().unwrap().content().is_some(), "R720");
    let second = copy(&mut copied, &at("second.dna"), me);
    copied.erase(&request(secret), NOW).unwrap();
    let found = elsewhere(&copied, &[secret], Some(own)).unwrap();
    assert_eq!((found.copies, found.copied_from), (vec![second], true), "R430");
    let mine = say(&mut copied, "mine", me);
    assert!(!elsewhere(&copied, &[mine], Some(own)).unwrap().copied_from, "R430");
}

#[test]
fn a_copy_is_not_mixed_with_what_an_earlier_store_left() {
    let folder = tempfile::tempdir().unwrap();
    let at = |name: &str| folder.path().join(name);
    let (mut store, me) = new(&at("a.dna"));
    copy(&mut store, &at("b.dna"), me);
    say(&mut store, "only in the log", me);
    let log = beside(&at("a.dna"), "-wal");
    fs::rename(at("b.dna"), at("a.dna")).unwrap();
    let before = (fs::read(at("a.dna")).unwrap(), fs::read(&log).unwrap());
    let refused = Sqlite::open(&at("a.dna")).err();
    assert_eq!(refused, Some(OpenRefusal::Leftovers(vec![log.clone()])), "R722");
    assert_eq!(
        (fs::read(at("a.dna")).unwrap(), fs::read(&log).unwrap()),
        before,
        "R722"
    );
    fs::remove_file(&log).unwrap();
    assert!(Sqlite::open(&at("a.dna")).is_ok(), "R722");
}

/// The number by which the file holds a datum.
fn in_file(id: Id) -> i64 {
    match id.kind() {
        Kind::Word(word) => -i64::from(word.number()),
        Kind::Minted(number) => number.try_into().unwrap(),
    }
}

fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(ending);
    name.into()
}

// From here on, the command.

#[test]
fn a_check_names_what_is_wrong_and_changes_nothing() {
    // R725, R726, R730.
    let folder = tempfile::tempdir().unwrap();
    let whole = folder.path().join("whole.dna");
    let (mut store, me) = new(&whole);
    let (it, set) = (say(&mut store, "an alias", me), say(&mut store, "a set", me));
    let capture = Capture {
        datums: vec![
            NewDatum::saying(1i64).link(v::MEMBER, it).link(v::SET, set),
            NewDatum::new().link(v::ALIAS, it).link(v::OF, set),
            NewDatum::fact(it, v::NAME).with("x"),
            NewDatum::fact(it, v::TEXT).with("said in the set"),
        ],
        by: Some(me.into()),
        view: main_view(&store),
        ..Default::default()
    };
    let last = store.capture(&capture, NOW).unwrap().ids()[2];
    let erase = forget::Request {
        datums: vec![last],
        fields: vec![],
        by: me,
        why: None,
        what: Default::default(),
        view: None,
    };
    store.erase(&erase, NOW).unwrap();
    assert_eq!(store.check().unwrap().problems, vec![]);
    copy(&mut store, &folder.path().join("copy.dna"), me);
    let copied = Sqlite::open(&folder.path().join("copy.dna")).unwrap();
    assert!(copied.check().unwrap().is_whole(), "a copy can be checked too");
    drop((store, copied));

    let member = in_file(v::MEMBER);
    let it = in_file(it);
    let last_recording = "update recording";
    let mut missed = vec![];
    let is_last = "where id = (select max(id) from recording)";
    for (at, (damage, said)) in [
        (format!("delete from datum where id = {it}"), "is not in the store"),
        (
            "delete from recording where id = (select max(id) from recording)".into(),
            "nothing recorded",
        ),
        (
            "delete from recording where id = (select min(id) from recording)".into(),
            "nothing recorded",
        ),
        (
            "insert into datum values (900000, 0, null, x'')".into(),
            "nothing recorded",
        ),
        (
            format!("update datum set links = x'80' where id = {it}"),
            "cannot be read",
        ),
        (
            format!("update datum set links = x'03feff7f' where id = {it}"),
            "is not in the store",
        ),
        (
            format!("delete from attached where target = {it} and role = {member}"),
            "what connects each datum",
        ),
        // A number below 0 that is no word of this DNA.
        (
            format!("update datum set links = x'030b' where id = {it}"),
            "cannot be read",
        ),
        ("insert into datum values (-5, 0, null, x'')".into(), "no identity"),
        ("update place set position = 7".into(), "the order in sets"),
        (
            "update newest set membership = membership - 1".into(),
            "the newest members",
        ),
        ("delete from newest".into(), "the newest members"),
        (
            "update newest set target = 0, membership = 0 where target = (select max(target) from newest)".into(),
            "the newest members",
        ),
        // No word was ever recorded, so none is a recording, a first datum or a membership.
        (format!("update newest set membership = {member}"), "the newest members"),
        (
            "update newest set target = -9223372036854775808".into(),
            "the newest members",
        ),
        (
            format!("{last_recording} set first = -1 {is_last}"),
            "belong to another recording",
        ),
        (
            format!("{last_recording} set first = 1 {is_last}"),
            "belong to another recording",
        ),
        (format!("{last_recording} set id = -1 {is_last}"), "as a recording"),
        (
            format!("{last_recording} set id = 4611686018427387904 {is_last}"),
            "is not in the store",
        ),
        (
            format!("{last_recording} set id = 9223372036854775807 {is_last}"),
            "is not in the store",
        ),
        (
            format!("{last_recording} set id = 4611686018427387904, first = 4611686018427387904 {is_last}"),
            "nothing recorded",
        ),
        ("update mark set first = -1".into(), "the marks"),
        ("update mark set first = 2".into(), "the marks"),
        ("delete from handle".into(), "the aliases"),
        ("update handle set text = 'another'".into(), "the aliases"),
    ]
    .into_iter()
    .enumerate()
    {
        let place = folder.path().join(format!("{at}.dna"));
        fs::copy(&whole, &place).unwrap();
        let file = rusqlite::Connection::open(&place).unwrap();
        assert!(file.execute(&damage, []).unwrap() > 0, "{damage}");
        drop(file);
        let store = Sqlite::open(&place).unwrap();
        let before = store.changes(BEGINNING, 99);
        let checked = store.check().unwrap();
        let found = checked.problems.iter().any(|problem| problem.what.contains(said));
        if !found {
            missed.push((damage.clone(), checked));
        }
        assert_eq!(store.changes(BEGINNING, 99), before);
        // Asking may be refused, and never fails in another way.
        let asked = [store.newest_memberships(None, 99).err(), store.sets().err()];
        for refusal in asked.into_iter().flatten() {
            assert!(matches!(refusal, Refusal::Damaged(_)), "{damage}: {refusal:?}");
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// Each row of what is brought into a view is worked out again from the datums (copy#R725, decisions#D181).
#[test]
fn a_check_finds_a_row_of_a_view_that_was_taken_out_or_added() {
    let folder = tempfile::tempdir().unwrap();
    let whole = folder.path().join("whole.dna");
    let (mut store, me) = new(&whole);
    let main = store.last().unwrap().unwrap().view.unwrap();
    let mission = NewView {
        name: "mission".into(),
        by: Some(Who::Held(me)),
        include: vec![Who::Held(me)],
        ..Default::default()
    };
    let mission = store.capture(&mission.capture(&store).unwrap(), NOW).unwrap().datums[0].id;
    let (tom, ben, crew) = (
        say(&mut store, "Tom", me),
        say(&mut store, "Ben", me),
        say(&mut store, "crew", me),
    );
    let mut on = |who: Id, view: Id, replaces: Option<Id>| {
        let mut member = NewDatum::saying(1i64).link(v::MEMBER, who).link(v::SET, crew);
        if let Some(old) = replaces {
            member = member.link(v::REPLACES, old);
        }
        let capture = Capture {
            datums: vec![member],
            by: Some(me.into()),
            view: Some(view),
            ..Default::default()
        };
        store.capture(&capture, NOW).unwrap().ids()[0]
    };
    // Replaced from the other view, so the replacement is in both.
    let first = on(tom, mission, None);
    let second = on(ben, main, Some(first));
    assert_eq!(store.check().unwrap().problems, vec![]);
    drop(store);

    let [main, mission, tom, ben, second] = [main, mission, tom, ben, second].map(in_file);
    let brought = "what is brought into each view";
    let others = "the views of each datum";
    for (at, (damage, said)) in [
        (
            format!("delete from brought where view = {mission} and datum = {ben}"),
            brought,
        ),
        (
            format!("insert into brought values ({main}, {tom}, {second}, 1)"),
            brought,
        ),
        (
            format!("update brought set history = 1 - history where source = {second}"),
            brought,
        ),
        (
            format!("update brought set view = {tom} where source = {second} and view = {main}"),
            brought,
        ),
        (
            format!("delete from brought_other where datum = {ben} and view = {mission}"),
            others,
        ),
        (format!("insert into brought_other values ({tom}, {ben})"), others),
        (
            format!("update recording set view = {main} where view = {mission}"),
            brought,
        ),
        (
            "update recording set view = null where id = (select max(id) from recording)".into(),
            brought,
        ),
        ("update recording set view = 900000".into(), "is not in the store"),
        ("delete from view_name".into(), "the names of the views"),
        ("update view_name set text = 'other'".into(), "the names of the views"),
        (
            format!("insert into view_name values (900000, {tom}, 'Tom')"),
            "the names of the views",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let place = folder.path().join(format!("{at}.dna"));
        fs::copy(&whole, &place).unwrap();
        let file = rusqlite::Connection::open(&place).unwrap();
        assert!(file.execute(&damage, []).unwrap() > 0, "{damage}");
        drop(file);
        let checked = Sqlite::open(&place).unwrap().check().unwrap();
        assert!(
            checked.problems.iter().any(|problem| problem.what.contains(said)),
            "{damage}: {checked:#?}"
        );
    }
}

#[test]
fn a_check_finds_a_part_of_the_file_that_was_overwritten() {
    // R725, R730: named by the check, or refused as damaged by every request.
    let folder = tempfile::tempdir().unwrap();
    let whole = folder.path().join("whole.dna");
    let (mut store, me) = new(&whole);
    for at in 0..300 {
        say(&mut store, &format!("{at} {}", "word ".repeat(40)), me);
    }
    drop(store);
    let bytes = fs::read(&whole).unwrap();
    let pages = bytes.len() / 4096;
    let (mut named, mut refused) = (0, 0);
    for page in 0..pages {
        let place = folder.path().join("damaged.dna");
        let mut damaged = bytes.clone();
        damaged[page * 4096..(page + 1) * 4096].fill(0x5a);
        fs::write(&place, damaged).unwrap();
        for left in ["damaged.dna-wal", "damaged.dna-shm"] {
            let _ = fs::remove_file(folder.path().join(left));
        }
        match Sqlite::open(&place) {
            Err(_) => {
                refused += 1;
            }
            Ok(store) => match store.check() {
                Err(refusal) => panic!("page {page}: {refusal:?}"),
                Ok(checked) => {
                    assert!(!checked.is_whole(), "page {page} of {pages}");
                    assert!(checked.problems.len() <= 100);
                    named += 1;
                }
            },
        }
    }
    assert!(named > refused, "{named} named, {refused} refused");
}

/// The program, with a home of its own, so that it finds and changes nothing of the person who runs the tests.
fn program() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
    command
        .env("HOME", concat!(env!("CARGO_TARGET_TMPDIR"), "/home"))
        .env_remove("XDG_DATA_HOME");
    command
}

/// Answers as JSON, which the tests read. The commands that programs run keep their forms.
fn as_json(typed: &[&str]) -> &'static [&'static str] {
    match typed.first() {
        Some(&("door" | "speaks" | "serve" | "mcp" | "install-this")) => &[],
        _ => &["--format", "json"],
    }
}

/// Whether a command needs a view and names none.
fn needs_a_view(typed: &[&str]) -> bool {
    let of_view = ["datum", "fact", "alias", "set", "thread", "inbox"];
    typed.first().is_some_and(|first| of_view.contains(first))
        && !typed.iter().any(|one| ["--view", "--all"].contains(one))
}
struct Place(tempfile::TempDir);

impl Place {
    fn new() -> Self {
        Place(tempfile::tempdir().unwrap())
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    fn start(&self, store: &str, typed: &[&str]) -> Child {
        let mut command = program();
        command
            .current_dir(self.0.path())
            .env_remove("DNA_VIEW")
            .env_remove("DNA_FORMAT")
            .arg("--store");
        command.arg(self.at(store)).args(as_json(typed)).args(typed);
        if needs_a_view(typed) {
            command.env("DNA_VIEW", "copying");
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command.spawn().unwrap()
    }

    fn dna(&self, store: &str, typed: &[&str]) -> Result<Value, Value> {
        told(self.start(store, typed))
    }

    fn me(&self) -> String {
        let new_view = self.dna("a.dna", &["view", "add", "copying", "--by", "me"]).unwrap();
        new_view["by"].as_str().unwrap().into()
    }

    /// Enough that a copy takes a moment.
    fn fill(&self, me: &str) {
        let datums: Vec<Value> = (0..20_000)
            .map(|at| json!({ "content": format!("{at} {}", "x".repeat(2000)) }))
            .collect();
        let request = json!({ "do": "capture", "by": me, "view": "copying", "datums": datums }).to_string();
        fs::write(self.at("request"), request).unwrap();
        let mut command = program();
        command.arg("--store").arg(self.at("a.dna")).args(["request", "-"]);
        command
            .stdin(fs::File::open(self.at("request")).unwrap())
            .stdout(Stdio::null());
        assert!(command.status().unwrap().success());
        fs::remove_file(self.at("request")).unwrap();
    }

    fn door(&self, store: &str) -> Value {
        serde_json::from_slice(&fs::read(self.at(&format!("{store}.door"))).unwrap()).unwrap()
    }

    fn kill(&self, store: &str) {
        let process = self.door(store)["process"].to_string();
        assert!(Command::new("kill").args(["-9", &process]).status().unwrap().success());
        // The system takes a moment to end it. A service that starts meanwhile leaves, because the store has one.
        let lock = fs::File::open(self.at(&format!("{store}.lock"))).unwrap();
        lock.lock().unwrap();
        // A program that another test starts at this moment has the file open too for a short time, so closing it is not
        // enough.
        lock.unlock().unwrap();
    }

    /// Until something of the copy is written. Tells whether it was seen before the copy was finished.
    fn is_being_written(&self, name: &str) -> bool {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until && !self.at(name).exists() {
            let is_written = |file: &String| {
                file.starts_with(&format!("{name}.copying-"))
                    && fs::metadata(self.at(file)).is_ok_and(|file| file.len() > 0)
            };
            if files(self.0.path()).iter().any(is_written) {
                return true;
            }
        }
        false
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        for file in files(self.0.path()) {
            if let Some(store) = file.strip_suffix(".door") {
                let process = self.door(store)["process"].to_string();
                let _ = Command::new("kill")
                    .args(["-9", &process])
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }
}

fn told(child: Child) -> Result<Value, Value> {
    let output = child.wait_with_output().unwrap();
    let read = |bytes: &[u8]| serde_json::from_slice(bytes).unwrap_or_else(|_| panic!("{output:?}"));
    match output.status.success() {
        true => Ok(read(&output.stdout)),
        false => Err(read(&output.stderr)),
    }
}

#[test]
fn a_person_copies_a_store_and_goes_on_from_either() {
    let place = Place::new();
    let me = place.me();
    let capture = json!({ "do": "capture", "by": me, "view": "copying", "datums": [{ "content": "secret" }] });
    let secret = place.dna("a.dna", &["request", &capture.to_string()]).unwrap()["ids"][0].clone();
    let secret = secret.as_str().unwrap();
    let why = place
        .dna("a.dna", &["datum", "add", "before the move", "--by", &me])
        .unwrap()["ids"][0]
        .clone();
    let copied = place
        .dna(
            "a.dna",
            &["store", "copy", "b.dna", "--by", &me, "--why", why.as_str().unwrap()],
        )
        .unwrap();
    let full = place.at("b.dna").canonicalize().unwrap();
    assert_eq!(copied["copy"], full.to_str().unwrap(), "R708");
    let mode = fs::metadata(&full).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "R704");

    let point = copied["point"].as_str().unwrap();
    let last = place.dna("a.dna", &["request", r#"{"do":"recent","most":1}"#]).unwrap()["changes"][0].clone();
    assert_eq!(
        (&last["recording"]["by"], &last["recording"]["why"]),
        (&json!(me), &why),
        "R709: {last}"
    );
    let state = ["datum", "show", &me, "--view", "copying", "--recorded-by", point];
    let both = ["a.dna", "b.dna"].map(|store| place.dna(store, &state).unwrap());
    assert_eq!(both[0], both[1], "R714");

    let mine = ["a.dna", "b.dna"].map(|store| {
        let added = place.dna(store, &["datum", "add", store, "--by", &me]).unwrap();
        (
            added["ids"][0].as_str().unwrap().to_owned(),
            added["point"].as_str().unwrap().to_owned(),
        )
    });
    for (store, (other, later)) in [("a.dna", &mine[1]), ("b.dna", &mine[0])] {
        for typed in [
            &["datum", "show", other.as_str()][..],
            &["log", "--all", "--since", later],
            &["datum", "erase", other, "--yes", "--by", &me],
        ] {
            let refused = place.dna(store, typed).unwrap_err();
            assert_eq!(refused["cause"], "another-store", "R718: {typed:?}");
            assert!(refused["message"]
                .as_str()
                .unwrap()
                .contains(typed.iter().find(|one| one.contains('/')).unwrap()));
        }
        assert_eq!(
            place.dna(store, &["log", "--all", "--since", point]).unwrap()["steps"]
                .as_array()
                .unwrap()
                .len(),
            1,
            "R717, R719"
        );
    }

    let erased = place
        .dna("a.dna", &["datum", "erase", secret, "--yes", "--by", &me])
        .unwrap();
    assert_eq!(erased["copies"][0]["place"], copied["copy"], "R430");
    assert_eq!(erased["copies"][0]["at"], copied["at"], "R430");
    let there = place
        .dna("b.dna", &["datum", "show", secret, "--view", "copying"])
        .unwrap();
    assert_eq!(there["content"], "secret", "R720");
    let erased = place
        .dna("b.dna", &["datum", "erase", secret, "--yes", "--by", &me])
        .unwrap();
    assert_eq!(
        (&erased["erased"][0], &erased["copied_from_another"]),
        (&json!(secret), &json!(true)),
        "R720, R430"
    );
}

#[test]
fn a_request_to_copy_is_refused_for_the_first_cause_that_holds() {
    let place = Place::new();
    let me = place.me();
    fs::write(place.at("taken"), "").unwrap();
    let before = (files(place.0.path()), place.dna("a.dna", &["store", "show"]).unwrap());
    let ask = |request: Value| place.dna("a.dna", &["request", &request.to_string()]).unwrap_err()["cause"].clone();
    let taken = place.at("taken").to_str().unwrap().to_owned();
    assert_eq!(ask(json!({ "do": "copy", "place": "taken" })), "no-author", "R707");
    let unknown = format!("{}/999999", me.split('/').next().unwrap());
    assert_eq!(
        ask(json!({ "do": "copy", "place": "taken", "by": unknown })),
        "not-held",
        "R707"
    );
    assert_eq!(
        ask(json!({ "do": "copy", "place": "taken", "by": me })),
        "bad-location",
        "R706"
    );
    assert_eq!(
        ask(json!({ "do": "copy", "place": taken, "by": me })),
        "place-taken",
        "R705"
    );
    let nowhere = place.at("no/b.dna").to_str().unwrap().to_owned();
    assert_eq!(
        ask(json!({ "do": "copy", "place": nowhere, "by": me })),
        "bad-location",
        "R706"
    );
    if Path::new("/dev/shm").exists() && Path::new("/proc/1/mem").exists() {
        assert_eq!(
            ask(json!({ "do": "copy", "place": "/proc/b.dna", "by": me })),
            "bad-location",
            "R706"
        );
    }
    assert_eq!(
        (files(place.0.path()), place.dna("a.dna", &["store", "show"]).unwrap()),
        before,
        "R705, R706, R707"
    );
}

#[test]
fn of_many_requests_for_one_place_one_is_done() {
    let place = Place::new();
    let me = place.me();
    let asked: Vec<Child> = (0..8)
        .map(|_| place.start("a.dna", &["store", "copy", "b.dna", "--by", &me]))
        .collect();
    let told: Vec<_> = asked.into_iter().map(told).collect();
    assert_eq!(told.iter().filter(|told| told.is_ok()).count(), 1, "R705");
    let refused = told.iter().filter_map(|told| told.as_ref().err());
    assert!(
        refused.into_iter().all(|why| why["cause"] == "place-taken"),
        "R705: {told:?}"
    );
}

#[test]
fn a_store_is_used_while_it_is_copied_and_the_copy_outlives_who_asked() {
    let place = Place::new();
    let me = place.me();
    place.fill(&me);
    let mut asked = place.start("a.dna", &["store", "copy", "b.dna", "--by", &me]);
    let seen = place.is_being_written("b.dna");
    if seen {
        for file in files(place.0.path()).iter().filter(|file| file.starts_with("b.dna")) {
            let mode = fs::metadata(place.at(file)).map(|file| file.permissions().mode() & 0o777);
            assert!(mode.is_err() || mode.unwrap() == 0o600, "R704: {file}");
        }
    }
    asked.kill().unwrap();
    asked.wait().unwrap();
    place.dna("a.dna", &["datum", "add", "meanwhile", "--by", &me]).unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    while !place.at("b.dna").exists() {
        assert!(Instant::now() < until, "R710");
        std::thread::sleep(Duration::from_millis(5));
    }
    let count = |store| {
        place.dna(store, &["request", r#"{"do":"recent","most":9}"#]).unwrap()["changes"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!((count("a.dna"), count("b.dna")), (5, 4), "R700, R710");
}

#[test]
fn a_killed_service_leaves_no_half_copy() {
    let place = Place::new();
    let me = place.me();
    place.fill(&me);
    let mut cut_short = 0;
    for at in 0..6 {
        let name = format!("b{at}.dna");
        let asked = place.start("a.dna", &["store", "copy", &name, "--by", &me]);
        if !place.is_being_written(&name) {
            told(asked).unwrap();
            continue;
        }
        std::thread::sleep(Duration::from_millis(at * 7));
        place.kill("a.dna");
        let _ = told(asked);
        let last = place.dna("a.dna", &["request", r#"{"do":"recent","most":1}"#]).unwrap()["changes"][0].clone();
        let is_withdrawn = last["datums"][0]["connects"]["withdraws"].is_array();
        let left = files(place.0.path());
        assert!(!left.iter().any(|file| file.contains(".copying")), "R712: {left:?}");
        assert_eq!(is_withdrawn, !place.at(&name).exists(), "R712: {last}");
        cut_short += u32::from(is_withdrawn);
    }
    assert!(cut_short > 0, "no copy was cut short, so this showed nothing");
}

/// As a newer DNA does, which takes over from the service that makes the copy.
#[test]
fn a_service_that_must_leave_ends_its_copy_first() {
    use std::io::{Read, Write};
    let place = Place::new();
    let me = place.me();
    place.fill(&me);
    let mut ended = 0;
    for at in 0..6 {
        let name = format!("b{at}.dna");
        let asked = place.start("a.dna", &["store", "copy", &name, "--by", &me]);
        if place.is_being_written(&name) {
            let door = place.door("a.dna");
            let (port, key) = (door["port"].as_u64().unwrap() as u16, door["key"].as_str().unwrap());
            let mut line = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            let head = format!("POST /leave HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {key}");
            write!(line, "{head}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").unwrap();
            line.read_to_string(&mut String::new()).unwrap();
        }
        match told(asked) {
            Ok(_) => assert!(place.at(&name).exists(), "R506"),
            Err(refused) => {
                assert_eq!(refused["cause"], "copy-not-finished", "R506, R711");
                let left = files(place.0.path());
                assert!(!left.iter().any(|file| file.starts_with(&name)), "R711: {left:?}");
                let last = place.dna("a.dna", &["request", r#"{"do":"recent","most":1}"#]).unwrap();
                let last = &last["changes"][0]["datums"][0]["connects"];
                assert!(last["withdraws"].is_array(), "R711: {last}");
                ended += 1;
            }
        }
    }
    assert!(ended > 0, "no copy was ended, so this showed nothing");
}

#[test]
fn a_copy_takes_the_place_of_a_store_whose_service_still_runs() {
    let place = Place::new();
    let me = place.me();
    place.dna("a.dna", &["store", "copy", "b.dna", "--by", &me]).unwrap();
    place.dna("a.dna", &["datum", "add", "lost", "--by", &me]).unwrap();
    fs::remove_file(place.at("a.dna")).unwrap();
    assert_eq!(
        place.dna("a.dna", &["store", "show"]).unwrap_err()["cause"],
        "store-gone",
        "R724"
    );
    assert!(!place.at("a.dna").exists(), "R724");
    fs::rename(place.at("b.dna"), place.at("a.dna")).unwrap();
    let added = place.dna("a.dna", &["datum", "add", "kept", "--by", &me]).unwrap();
    place.kill("a.dna");
    let changes = place
        .dna("a.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(changes.contains("kept") && !changes.contains("lost"), "R722, R724");
    assert!(changes.contains(added["point"].as_str().unwrap()), "R724");
}

/// A store with a service, whose log holds a lot. A copy that went on by itself takes its place, once `before` had the
/// store. Gives the place, what the copy holds, and what `before` gave.
fn replaced<T>(before: impl FnOnce(&Place, &str) -> T) -> (Place, Value, T) {
    let place = Place::new();
    let me = place.me();
    place.dna("a.dna", &["store", "copy", "b.dna", "--by", &me]).unwrap();
    for store in ["a.dna", "b.dna"] {
        for at in 0..10 {
            let datums: Vec<_> = (0..20)
                .map(|one| json!({ "content": format!("{store} {at} {one} {}", "x".repeat(500)) }))
                .collect();
            let request = json!({ "do": "capture", "by": me, "view": "copying", "datums": datums }).to_string();
            fs::write(place.at("request"), request).unwrap();
            let mut command = program();
            command.arg("--store").arg(place.at(store)).args(["request", "-"]);
            let asked = fs::File::open(place.at("request")).unwrap();
            assert!(command.stdin(asked).stdout(Stdio::null()).status().unwrap().success());
        }
    }
    let held = place.dna("b.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
    place.dna("b.dna", &["service", "stop"]).unwrap();
    // Only the file itself is moved, so everything has to be in it.
    let file = rusqlite::Connection::open(place.at("b.dna")).unwrap();
    file.query_row("pragma wal_checkpoint(truncate)", [], |_| Ok(()))
        .unwrap();
    drop(file);
    let log = fs::metadata(place.at("a.dna-wal")).unwrap();
    assert!(log.len() > 0, "there is something to mix in");
    let given = before(&place, &me);
    fs::rename(place.at("b.dna"), place.at("a.dna")).unwrap();
    (place, held, given)
}

/// Refused, naming the log of the earlier store, until a person moves it away. Nothing is changed.
fn is_refused_until_the_log_is_gone(place: &Place, held: &Value, typed: &[&str]) {
    let log = place.at("a.dna-wal");
    let files = || (fs::read(place.at("a.dna")).unwrap(), fs::read(&log).unwrap());
    let before = files();
    for typed in [typed, &["store", "show"]] {
        let refused = place.dna("a.dna", typed).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "R722: {typed:?}: {refused}");
        assert!(
            refused["message"].as_str().unwrap().contains(log.to_str().unwrap()),
            "R722: {refused}"
        );
        assert!(files() == before, "R722: {typed:?}");
    }
    fs::remove_file(&log).unwrap();
    assert_eq!(
        place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
        *held,
        "R722, R724"
    );
}

#[test]
fn nothing_of_an_earlier_store_gets_into_the_copy_when_its_service_ends() {
    thread::scope(|scope| {
        for typed in [&["service", "stop"][..], &["service", "stop", "--now"]] {
            scope.spawn(move || {
                let (place, held, ()) = replaced(|_, _| ());
                place.dna("a.dna", typed).unwrap();
                assert_eq!(
                    place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
                    held,
                    "R722, R724: {typed:?}"
                );
            });
        }
        // Also when the copy comes only after the end.
        scope.spawn(|| {
            let (place, held, _) = replaced(|place, _| place.dna("a.dna", &["service", "stop"]).unwrap());
            assert_eq!(
                place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
                held,
                "R722, R724"
            );
        });
        // It ends by itself once an erasure is finished, which another reader holds up until the copy is there.
        scope.spawn(|| {
            let (place, held, (reader, mut service)) = replaced(|place, me| {
                let secret = place.dna("a.dna", &["datum", "add", "secret", "--by", me]).unwrap()["ids"][0].clone();
                let reader = reads(&place.at("a.dna"));
                place
                    .dna(
                        "a.dna",
                        &["datum", "erase", secret.as_str().unwrap(), "--yes", "--by", me],
                    )
                    .unwrap();
                place.kill("a.dna");
                let mut service = place.start("a.dna", &["serve", "--idle-minutes", "0"]);
                let until = Instant::now() + Duration::from_secs(20);
                while !place.at("a.dna.door").exists() || place.door("a.dna")["process"] != service.id() {
                    if service.try_wait().unwrap().is_some() {
                        panic!("it ended: {:?}", service.wait_with_output());
                    }
                    assert!(Instant::now() < until, "it has no door");
                    thread::sleep(Duration::from_millis(5));
                }
                (reader, service)
            });
            drop(reader);
            assert!(service.wait().unwrap().success());
            assert_eq!(fs::metadata(place.at("a.dna-wal")).unwrap().len(), 0, "R724");
            assert_eq!(
                place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
                held,
                "R722, R724"
            );
        });
    });
}

/// Another program that reads a store, and holds up that its log is emptied.
fn reads(store: &Path) -> rusqlite::Connection {
    let reader = rusqlite::Connection::open(store).unwrap();
    reader.execute_batch("begin; select count(*) from datum").unwrap();
    reader
}

#[test]
fn a_log_that_its_service_could_not_empty_is_not_taken_for_that_of_the_copy() {
    thread::scope(|scope| {
        scope.spawn(|| {
            let (place, held, ()) = replaced(|_, _| ());
            place.kill("a.dna");
            is_refused_until_the_log_is_gone(&place, &held, &["datum", "add", "lost", "--by", "me"]);
        });
        scope.spawn(|| {
            // The reader is older than the last datums, so they cannot leave the log.
            let (place, held, reader) = replaced(|place, me| {
                let reader = reads(&place.at("a.dna"));
                place.dna("a.dna", &["datum", "add", "later", "--by", me]).unwrap();
                reader
            });
            place.dna("a.dna", &["service", "stop"]).unwrap();
            let refused = place.dna("a.dna", &["service", "start"]).unwrap_err();
            assert_eq!(refused["cause"], "leftovers", "R722: {refused}");
            drop(reader);
            is_refused_until_the_log_is_gone(&place, &held, &["service", "start"]);
        });
    });
}

/// A store whose service was killed has its own log beside it, also where the whole folder was put back from a backup.
#[test]
fn the_log_of_a_store_itself_is_no_leftover() {
    let place = Place::new();
    let me = place.me();
    // This puts everything so far into the file, the mark too.
    place.dna("a.dna", &["service", "stop"]).unwrap();
    place.dna("a.dna", &["datum", "add", "kept", "--by", &me]).unwrap();
    place.kill("a.dna");
    let backup = Place::new();
    for file in files(place.0.path()) {
        fs::copy(place.at(&file), backup.at(&file)).unwrap();
    }
    for place in [&place, &backup] {
        assert!(fs::metadata(place.at("a.dna-wal")).unwrap().len() > 0);
        let changes = place
            .dna("a.dna", &["request", r#"{"do":"changes"}"#])
            .unwrap()
            .to_string();
        assert!(changes.contains("\"kept\""), "R5, R722");
    }
}

/// Two stores whose services were killed, each with confirmed captures in its log only. Gives what each holds.
fn killed(names: [&str; 2]) -> (Place, [Value; 2]) {
    let place = Place::new();
    let held = names.map(|name| {
        let me = place.dna(name, &["view", "add", "copying", "--by", "me"]).unwrap()["by"].clone();
        place.dna(name, &["service", "stop"]).unwrap();
        for at in 0..30 {
            let text = format!("{name} {at} {}", "x".repeat(3000));
            place
                .dna(name, &["datum", "add", &text, "--by", me.as_str().unwrap()])
                .unwrap();
        }
        let held = place.dna(name, &["request", r#"{"do":"changes"}"#]).unwrap();
        place.kill(name);
        held
    });
    (place, held)
}

fn moves(place: &Place, from: &str, to: &str) {
    fs::rename(place.at(from), place.at(to)).unwrap();
}

/// Refused with what a person can do. Nothing is changed.
fn is_not_mixed(place: &Place) {
    let seen = || {
        let all = files(place.0.path())
            .into_iter()
            .filter(|name| !name.ends_with("-shm") && !name.ends_with(".lock"));
        all.map(|name| (fs::read(place.at(&name)).unwrap(), name))
            .collect::<Vec<_>>()
    };
    let before = seen();
    let refused = place.dna("a.dna", &["store", "show"]).unwrap_err();
    assert_eq!(refused["cause"], "leftovers", "R722: {refused}");
    let message = refused["message"].as_str().unwrap();
    for told in ["a.dna-wal does not fit", "Move it away, and keep it", "nowhere else"] {
        assert!(message.contains(told), "R722: {told}: {message}");
    }
    assert!(seen() == before, "R722");
}

#[test]
fn a_store_that_came_with_its_log_is_opened_with_all_of_it() {
    let (place, [_, held]) = killed(["a.dna", "o.dna"]);
    moves(&place, "a.dna", "old.dna");
    moves(&place, "a.dna-wal", "old.dna-wal");
    moves(&place, "o.dna", "a.dna");
    moves(&place, "o.dna-wal", "a.dna-wal");
    for _ in 0..3 {
        assert_eq!(
            place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
            held,
            "R5, R722"
        );
        place.kill("a.dna");
    }

    // Written over the files that were there, which leaves the door of the earlier store.
    let (place, [_, held]) = killed(["a.dna", "o.dna"]);
    for ending in ["", "-wal"] {
        fs::copy(place.at(&format!("o.dna{ending}")), place.at(&format!("a.dna{ending}"))).unwrap();
    }
    assert_eq!(
        place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
        held,
        "R5, R722"
    );
}

/// A backup is the same store, so nothing in the two files tells them apart.
#[test]
fn a_backup_is_not_mixed_with_the_log_of_the_store_it_replaces() {
    let ways: [fn(&Place); 2] = [
        |place| moves(place, "backup", "a.dna"),
        // The new file can get the number of the one that is gone.
        |place| {
            fs::remove_file(place.at("a.dna")).unwrap();
            fs::copy(place.at("backup"), place.at("a.dna")).unwrap();
            let number = fs::metadata(place.at("a.dna")).unwrap().ino();
            tells(place, |door| {
                // Without the moment when it was made, nothing could tell. On macOS a copy keeps the moment of the file it
                // was made from, and no number is given again.
                if !cfg!(target_os = "macos") && !door["files"]["store"]["made"].is_null() {
                    door["files"]["store"]["number"] = number.into();
                }
            });
        },
    ];
    for put_back in ways {
        let place = Place::new();
        let me = place.me();
        let held = place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
        place.dna("a.dna", &["service", "stop"]).unwrap();
        fs::copy(place.at("a.dna"), place.at("backup")).unwrap();
        for at in 0..90 {
            let text = format!("{at} {}", "x".repeat(3000));
            place.dna("a.dna", &["datum", "add", &text, "--by", &me]).unwrap();
        }
        place.kill("a.dna");
        put_back(&place);
        is_not_mixed(&place);
        moves(&place, "a.dna-wal", "kept-wal");
        assert_eq!(
            place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
            held,
            "R722"
        );
        assert_eq!(place.dna("a.dna", &["store", "check"]).unwrap()["whole"], true, "R722");
    }
}

/// SQLite removes a log that is beside an empty file.
#[test]
fn the_log_of_a_store_that_was_moved_away_is_kept_for_it() {
    let (place, [held, _]) = killed(["a.dna", "o.dna"]);
    moves(&place, "a.dna", "away");
    let log = fs::read(place.at("a.dna-wal")).unwrap();
    for step in ["killed", "door removed"] {
        if step == "door removed" {
            fs::remove_file(place.at("a.dna.door")).unwrap();
        }
        let before = files(place.0.path());
        let refused = place.dna("a.dna", &["store", "show"]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "R722: {step}: {refused}");
        let message = refused["message"].as_str().unwrap();
        for told in [
            "no store is at",
            "a.dna-wal",
            "Put the store back",
            "move the log away and keep it",
        ] {
            assert!(message.contains(told), "R722: {step}: {told}: {message}");
        }
        assert!(!message.contains(".door"), "R722: {step}: {message}");
        assert_eq!(files(place.0.path()), before, "R722: {step}");
        assert!(fs::read(place.at("a.dna-wal")).unwrap() == log, "R722: {step}");
    }
    moves(&place, "away", "a.dna");
    assert_eq!(
        place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
        held,
        "R5"
    );
}

#[test]
fn an_empty_log_keeps_no_new_store_away() {
    let place = Place::new();
    fs::write(place.at("a.dna-wal"), "").unwrap();
    let me = place.me();
    place.dna("a.dna", &["store", "copy", "b.dna", "--by", &me]).unwrap();
    place.dna("b.dna", &["store", "show"]).expect("R716");
}

/// `cp` writes into the file that is there, so nothing tells that it is another store now.
#[test]
fn a_damaged_store_with_a_log_says_what_to_do_after_a_backup() {
    let place = Place::new();
    let me = place.me();
    // More than a service reads when it starts.
    for _ in 0..20 {
        place
            .dna("a.dna", &["datum", "add", &"x".repeat(20_000), "--by", &me])
            .unwrap();
    }
    place.dna("a.dna", &["service", "stop"]).unwrap();
    let damage = |place: &Place| {
        let mut bytes = fs::read(place.at("a.dna")).unwrap();
        bytes[4096..].fill(0x5a);
        fs::write(place.at("a.dna"), bytes).unwrap();
    };
    let way = "If a backup was just written over this store";
    let told = |typed: &[&str]| {
        let refused = place.dna("a.dna", typed).unwrap_err();
        assert_eq!(refused["cause"], "damaged", "R9: {refused}");
        refused["message"].as_str().unwrap().to_owned()
    };
    let whole = fs::read(place.at("a.dna")).unwrap();
    damage(&place);
    assert!(
        !told(&["request", r#"{"do":"changes"}"#]).contains(way),
        "R9: no log is there"
    );
    let _ = place.dna("a.dna", &["service", "stop"]);
    fs::write(place.at("a.dna"), whole).unwrap();
    place
        .dna("a.dna", &["datum", "add", "in the log", "--by", &me])
        .unwrap();
    place.kill("a.dna");
    let (whole, log) = (
        fs::read(place.at("a.dna")).unwrap(),
        fs::read(place.at("a.dna-wal")).unwrap(),
    );
    for runs in [false, true] {
        fs::write(place.at("a.dna"), &whole).unwrap();
        if runs {
            place.dna("a.dna", &["service", "start"]).unwrap();
        }
        damage(&place);
        let message = told(&["request", r#"{"do":"changes"}"#]);
        for part in [
            way,
            "first copy",
            "a.dna-wal",
            "Then stop the service",
            "copy the backup again",
        ] {
            assert!(message.contains(part), "R9: {runs}: {part}: {message}");
        }
        // What it says to keep is still there.
        assert!(fs::read(place.at("a.dna-wal")).unwrap().starts_with(&log), "R9: {runs}");
    }
}

/// Changes what the door tells, as another DNA or another drive would have.
fn tells(place: &Place, change: impl FnOnce(&mut Value)) {
    let mut door = place.door("a.dna");
    change(&mut door);
    fs::write(place.at("a.dna.door"), door.to_string()).unwrap();
}

#[test]
fn a_killed_service_never_keeps_the_next_one_from_its_store() {
    let (place, [held, _]) = killed(["a.dna", "o.dna"]);
    let changes: [fn(&mut Value); 5] = [
        |_| (),
        // From a DNA that did not write all of it.
        |door| drop(door.as_object_mut().unwrap().remove("files")),
        |door| {
            door.as_object_mut().unwrap().remove("files");
            door.as_object_mut().unwrap().remove("mark");
        },
        // The drive gives its files other numbers each time, and one of them fits by chance.
        |door| {
            for file in ["store", "door"] {
                door["files"][file]["number"] = 1.into();
            }
        },
        |door| door["files"]["store"]["made"] = Value::Null,
    ];
    for (at, change) in changes.into_iter().enumerate() {
        tells(&place, change);
        assert!(fs::metadata(place.at("a.dna-wal")).unwrap().len() > 0);
        assert_eq!(
            place.dna("a.dna", &["request", r#"{"do":"changes"}"#]).unwrap(),
            held,
            "R5: {at}"
        );
        place.kill("a.dna");
    }
    // The door is not needed to tell that another store is there.
    tells(&place, |door| drop(door.as_object_mut().unwrap().remove("files")));
    moves(&place, "o.dna", "a.dna");
    is_not_mixed(&place);
}

#[test]
fn agents_and_the_dashboard_make_no_copy() {
    use std::io::{BufRead, BufReader, Read, Write};
    let place = Place::new();
    let me = place.me();
    let mut agent = program();
    agent.arg("--store").arg(place.at("a.dna")).args(["mcp", "--by", &me]);
    let mut agent = agent.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut heard = BufReader::new(agent.stdout.take().unwrap());
    let mut ask = |id: u32, method: &str, params: Value| {
        let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(agent.stdin.as_ref().unwrap(), "{message}").unwrap();
        let mut line = String::new();
        heard.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()
    };
    let hello =
        json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } });
    ask(1, "initialize", hello);
    assert!(
        !ask(2, "tools/list", json!({})).to_string().contains("dna_copy"),
        "R551"
    );
    let to = place.at("b.dna").to_str().unwrap().to_owned();
    let refused = ask(
        3,
        "tools/call",
        json!({ "name": "dna_copy", "arguments": { "place": to } }),
    );
    assert!(
        refused.get("error").is_some() || refused["result"]["isError"] == true,
        "R551: {refused}"
    );
    agent.kill().unwrap();
    agent.wait().unwrap();

    let opened = place.dna("a.dna", &["gui", "--no-browser"]).unwrap();
    let address = opened["address"].as_str().unwrap();
    let port = place.door("a.dna")["port"].as_u64().unwrap() as u16;
    let send = |head: String, body: &str| {
        let mut line = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            line,
            "{head}\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut told = String::new();
        line.read_to_string(&mut told).unwrap();
        told
    };
    let path = address.split_once(&format!(":{port}")).unwrap().1;
    let entered = send(format!("GET {path} HTTP/1.1"), "");
    let cookie = entered
        .lines()
        .find_map(|line| line.strip_prefix("set-cookie: "))
        .unwrap();
    let cookie = cookie.split(';').next().unwrap();
    let head = format!("POST /do HTTP/1.1\r\nCookie: {cookie}\r\nOrigin: http://127.0.0.1:{port}");
    assert!(send(head.clone(), r#"{"do":"about"}"#).starts_with("HTTP/1.1 200"));
    let body = json!({ "do": "copy", "place": to, "by": me }).to_string();
    assert!(send(head, &body).starts_with("HTTP/1.1 403"), "D72");
    assert!(!place.at("b.dna").exists(), "R551");
}

/// Tells whether a copy was finished, and checks that it was either finished or named as ended.
fn is_finished(place: &Place, name: &str, asked: Child) -> bool {
    match told(asked) {
        Ok(_) => true,
        Err(refused) => {
            assert_eq!(refused["cause"], "copy-not-finished", "R553, R711");
            assert!(!place.at(name).exists(), "R711");
            false
        }
    }
}

#[test]
fn a_stop_waits_for_a_copy_and_the_service_goes_on_meanwhile() {
    use std::io::{BufRead, BufReader, Read};
    let place = Place::new();
    let me = place.me();
    place.fill(&me);
    let mut waited = 0;
    for at in 0..8 {
        // One of them is from before the numbers, and does not tell that it makes a copy.
        if at % 4 == 3 {
            let mut door = place.door("a.dna");
            door["speaks"] = 0.into();
            fs::write(place.at("a.dna.door"), door.to_string()).unwrap();
        }
        let (name, second) = (format!("b{at}.dna"), format!("c{at}.dna"));
        let asked = place.start("a.dna", &["store", "copy", &name, "--by", &me]);
        if !place.is_being_written(&name) {
            told(asked).unwrap();
            continue;
        }
        let before = place.door("a.dna")["process"].clone();
        let mut stop = place.start("a.dna", &["service", "stop"]);
        let mut said = BufReader::new(stop.stderr.take().unwrap());
        let mut line = String::new();
        said.read_line(&mut line).unwrap();
        if line.is_empty() {
            // The copy ended before the service was asked.
            assert!(stop.wait().unwrap().success());
            assert!(is_finished(&place, &name, asked), "R569");
            continue;
        }
        assert!(line.contains(place.at("a.dna").to_str().unwrap()), "R569: {line}");
        assert!(
            place.dna("a.dna", &["store", "show"]).is_ok(),
            "R569: it goes on answering"
        );
        if at % 4 == 2 {
            // The person ends the command.
            stop.kill().unwrap();
            stop.wait().unwrap();
            assert!(is_finished(&place, &name, asked), "R569");
            assert!(place.dna("a.dna", &["store", "show"]).is_ok());
            assert_eq!(place.door("a.dna")["process"], before, "R569: it was not stopped");
        } else {
            let meanwhile = place.start("a.dna", &["store", "copy", &second, "--by", &me]);
            let mut told = String::new();
            stop.stdout.take().unwrap().read_to_string(&mut told).unwrap();
            said.read_to_string(&mut line).unwrap();
            assert!(stop.wait().unwrap().success(), "R569: {line}");
            let told: Value = serde_json::from_str(&told).unwrap();
            assert_eq!(
                (&told["stopped"], &told["copies_ended"]),
                (&json!(true), &json!([])),
                "R569"
            );
            assert!(is_finished(&place, &name, asked), "R553, R569");
            // One from before the numbers cannot be kept from beginning another one in the last moment.
            assert!(
                is_finished(&place, &second, meanwhile) || at % 4 == 3,
                "R569: begun meanwhile"
            );
        }
        waited += 1;
        // A stopped one starts again here.
        place.dna("a.dna", &["store", "show"]).unwrap();
    }
    assert!(waited > 3, "R569: too few copies were waited for, {waited}");
}

#[test]
fn a_stop_without_waiting_names_the_copies_it_ended() {
    let place = Place::new();
    let me = place.me();
    place.fill(&me);
    let mut ended = 0;
    for at in 0..6 {
        let name = format!("b{at}.dna");
        let asked = place.start("a.dna", &["store", "copy", &name, "--by", &me]);
        place.is_being_written(&name);
        // One of them is from before the numbers.
        if at % 3 == 2 {
            let mut door = place.door("a.dna");
            door["speaks"] = 0.into();
            fs::write(place.at("a.dna.door"), door.to_string()).unwrap();
        }
        let told = place.dna("a.dna", &["service", "stop", "--now"]).expect("R566");
        assert_eq!(told["stopped"], true, "R566");
        let expected = if is_finished(&place, &name, asked) {
            json!([])
        } else {
            ended += 1;
            json!([fs::canonicalize(place.0.path()).unwrap().join(&name)])
        };
        assert_eq!(told["copies_ended"], expected, "R553, R566: {at}");
        place.dna("a.dna", &["store", "show"]).unwrap();
    }
    assert!(ended > 2, "R566: too few copies were ended, {ended}");
}
