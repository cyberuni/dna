//! R112 and R113, for a process that is stopped at any moment. A child captures in a loop, and is killed.
//!
//! This does not test a loss of power. After a kill, the system still writes to the disk what the process gave it.
//! A loss of power also takes what the disk had not kept yet, and nothing here would notice a missing flush.

use dna::{
    ask::Network,
    capture::*,
    datum::{vocabulary as v, *},
    follow::{Change, BEGINNING},
    sqlite::Sqlite,
    store::Store,
};
use std::{
    collections::hash_map::RandomState,
    env,
    hash::BuildHasher,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const NOW: i64 = 1_800_000_000_000_000;
const PLACE: &str = "DNA_CRASH_TEST_STORE";
/// Long enough to stop many children. Short enough for every run of the tests.
const ENOUGH: Duration = Duration::from_secs(8);
/// A slow or busy disk gets more time, up to this, before the test says that it tried too little.
const AT_MOST: Duration = Duration::from_secs(60);

/// The capture with this number. Each of its datums says so, and says how many there are.
fn numbered(number: usize, me: Id) -> Capture {
    let count = 1 + number * 7 % 12;
    // Some are longer than a page. So the log is soon folded into the file, and children die during that too.
    let filling = "x".repeat(number * 997 % 6000);
    let datums = (0..count).map(|at| {
        let datum = NewDatum::saying(format!("{number} {at} {count} {filling}").as_str());
        datum.link(v::PART, Ref::New(0))
    });
    Capture {
        datums: datums.collect(),
        by: Some(me.into()),
        ..Default::default()
    }
}

/// The number of a capture, when all of it is held.
fn whole(store: &Sqlite, change: &Change) -> Result<usize, String> {
    let wrong = || format!("a part of a capture is held: {:?}", change.recording);
    let first = change.datums.first().ok_or_else(wrong)?;
    let number = match first.content() {
        Some(Content::Text(text)) => text.split(' ').next().and_then(|number| number.parse().ok()),
        _ => None,
    };
    let number = number.ok_or_else(wrong)?;
    let asked = numbered(number, change.recording.by);
    let content = change.datums.iter().map(|datum| datum.content());
    if !content.eq(asked.datums.iter().map(|datum| datum.content.as_ref())) {
        return Err(wrong());
    }
    // What finds a datum is written with it.
    let parts = store
        .attached(first.id, Some(v::PART))
        .map_err(|why| format!("{why:?}"))?;
    if !parts
        .iter()
        .map(|(_, id)| *id)
        .eq(change.datums.iter().map(|datum| datum.id))
    {
        return Err(wrong());
    }
    Ok(number)
}

/// The numbered captures that are held after a point, each whole.
fn held(store: &Sqlite, after: Id) -> Vec<(usize, Id)> {
    let changes = store.changes(after, usize::MAX).unwrap();
    let numbered = changes
        .iter()
        .filter(|change| change.datums[0].links.first().is_some_and(|link| link.role == v::PART));
    numbered
        .map(|change| (whole(store, change).unwrap(), change.recording.id))
        .collect()
}

fn new_view(store: &mut Sqlite) -> Id {
    if let Some(me) = runner(store).unwrap() {
        return me;
    }
    let me = Who::Named("me".into());
    let view = NewView {
        name: "crash".into(),
        by: Some(me.clone()),
        include: vec![me],
        ..Default::default()
    };
    let capture = view.capture(store).unwrap();
    store.capture(&capture, NOW).unwrap().recording.by
}

/// Not a test by itself. The test below runs it as a child, and kills it.
#[test]
fn child_that_captures_until_it_is_killed() {
    let Some(place) = env::var_os(PLACE) else { return };
    let mut store = Sqlite::open(Path::new(&place)).unwrap();
    let me = new_view(&mut store);
    let mut next = held(&store, BEGINNING).len();
    let mut out = std::io::stdout();
    loop {
        let group: Vec<Capture> = (next..next + 1 + next % 5).map(|number| numbered(number, me)).collect();
        // The test runner may have begun a line.
        let mut told = String::from("\n");
        for written in store.capture_all(&group, NOW) {
            told += &format!("confirmed {next} {} .\n", written.unwrap().recording.id);
            next += 1;
        }
        out.write_all(told.as_bytes()).unwrap();
        out.flush().unwrap();
    }
}

/// The service holds several connections to one store. A process loses all its locks on a file when it closes that file
/// anywhere, and SQLite cannot tell. Another program that looks into the store, with a SQLite older than 3.51, then
/// deletes the log when it leaves, and every later capture is confirmed and lost (R112).
#[cfg(target_os = "linux")]
#[test]
fn a_store_that_is_opened_again_keeps_its_locks() {
    use dna::sqlite::read_ahead;
    use std::{collections::BTreeSet, os::unix::fs::MetadataExt};
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a store? 100% #1.db");
    let first = Sqlite::open(&place).unwrap();
    let file = format!(":{} ", std::fs::metadata(&place).unwrap().ino());
    let mine = format!(" {} ", std::process::id());
    // The kernel gives this list in pieces. When other locks come and go meanwhile, a piece can leave out a lock that is held.
    // So it is read in large pieces and several times. A lock that is gone is in none of them.
    let locks = || {
        let (mut held, mut piece) = (BTreeSet::new(), vec![0; 1 << 20]);
        for _ in 0..10 {
            let (mut list, mut all) = (std::fs::File::open("/proc/locks").unwrap(), Vec::new());
            while let Ok(size @ 1..) = list.read(&mut piece) {
                all.extend_from_slice(&piece[..size]);
            }
            let all = String::from_utf8(all).unwrap();
            let ours = all.lines().filter(|lock| lock.contains(&file) && lock.contains(&mine));
            // Without its number in the list, which changes.
            held.extend(ours.filter_map(|lock| Some(lock.split_once(": ")?.1.to_owned())));
        }
        held
    };
    let before = locks();
    assert!(!before.is_empty());
    let second = Sqlite::open(&place).unwrap();
    read_ahead(&place).unwrap();
    assert!(before.is_subset(&locks()), "a lock is gone");
    drop((first, second));
}

#[test]
fn a_capture_outlives_a_kill_whole_or_not_at_all() {
    // On a real disk each flush takes a while, so many children die between a flush and its confirmation.
    let folder = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let begun = Instant::now();
    let (mut rounds, mut confirmed_in_all, mut unconfirmed) = (0, 0, 0);
    let tried = |rounds, confirmed| rounds >= 10 && confirmed >= 100;
    while begun.elapsed() < ENOUGH || (!tried(rounds, confirmed_in_all) && begun.elapsed() < AT_MOST) {
        // A new store now and then, so that children also die while they make one.
        let place = folder.path().join(format!("{}.db", rounds / 8));
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "child_that_captures_until_it_is_killed", "--nocapture"])
            .env(PLACE, &place)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = child.stdout.take().unwrap();
        // It reads all the time, so the child never waits for a full pipe.
        let listening = std::thread::spawn(move || {
            let mut told = String::new();
            out.read_to_string(&mut told).map(|_| told)
        });
        let moment = RandomState::new().hash_one(rounds) % 200_000;
        sleep(Duration::from_micros(moment));
        child.kill().unwrap();
        let ended = child.wait().unwrap();
        assert_eq!(ended.code(), None, "the child ended by itself");
        let told = listening.join().unwrap().unwrap();

        let store = Sqlite::open(&place).unwrap();
        let held = held(&store, BEGINNING);
        assert!(
            held.iter().map(|(number, _)| *number).eq(0..held.len()),
            "one is missing or held twice"
        );
        let mut confirmed = 0;
        for line in told
            .lines()
            .filter(|line| line.starts_with("confirmed ") && line.ends_with(" ."))
        {
            let words: Vec<u64> = line.split(' ').filter_map(|word| word.parse().ok()).collect();
            let (number, recording) = (words[0] as usize, Id::minted(words[1]).unwrap());
            assert_eq!(
                held.get(number),
                Some(&(number, recording)),
                "R112: it was confirmed, and is not held"
            );
            confirmed = number + 1;
        }
        confirmed_in_all += told.matches("confirmed ").count();
        unconfirmed += usize::from(confirmed > 0 && confirmed < held.len());
        rounds += 1;
    }
    for entry in std::fs::read_dir(folder.path()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|end| end == "db") {
            let file = rusqlite::Connection::open(path).unwrap();
            let found: String = file.query_row("pragma integrity_check", [], |row| row.get(0)).unwrap();
            assert_eq!(found, "ok");
        }
    }
    println!("{rounds} children killed, {confirmed_in_all} captures confirmed, {unconfirmed} times one was held and not confirmed");
    assert!(tried(rounds, confirmed_in_all), "too little was tried to say anything");
}

const RAISED: &str = "DNA_CRASH_TEST_RAISED";
const STORES: usize = 40;

/// Not a test by itself. The test below runs it as a child, and kills it while it raises stores.
#[test]
fn child_that_raises_stores_until_it_is_killed() {
    let Some(folder) = env::var_os(RAISED) else { return };
    for at in 0..STORES {
        drop(Sqlite::open(&Path::new(&folder).join(format!("{at}.dna"))).unwrap());
    }
    // It waits to be killed.
    sleep(Duration::from_secs(60));
}

fn older() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/form-6.dna")
}

/// What the file holds of the form that came with the views: the column and the four tables.
fn of_the_later_form(place: &Path) -> i64 {
    let file = rusqlite::Connection::open(place).unwrap();
    let sql = "select (select count(*) from pragma_table_info('recording') where name = 'view')
        + (select count(*) from sqlite_schema where type = 'table' and name in ('brought', 'brought_other', 'taken_over', 'listed'))";
    file.query_row(sql, [], |row| row.get(0)).unwrap()
}

/// Reads the number of the form with SQLite itself, which first undoes what was left half done.
fn form(place: &Path) -> i64 {
    let file = rusqlite::Connection::open(place).unwrap();
    file.pragma_query_value(None, "user_version", |row| row.get(0)).unwrap()
}

#[test]
fn a_store_is_raised_whole_or_not_at_all_when_a_kill_comes_between() {
    let mut met = [0, 0];
    let began = Instant::now();
    for round in 0.. {
        let folder = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let places: Vec<_> = (0..STORES).map(|at| folder.path().join(format!("{at}.dna"))).collect();
        for place in &places {
            std::fs::copy(older(), place).unwrap();
        }
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "child_that_raises_stores_until_it_is_killed", "--nocapture"])
            .env(RAISED, folder.path())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        sleep(Duration::from_micros(RandomState::new().hash_one(round) % 300_000));
        child.kill().unwrap();
        assert_eq!(child.wait().unwrap().code(), None, "the child ended by itself");
        for place in &places {
            let is_raised = form(place) == dna::sqlite::FORM;
            assert!(is_raised || form(place) == 6, "R1255");
            assert_eq!(of_the_later_form(place), if is_raised { 5 } else { 0 }, "R1255");
            met[usize::from(is_raised)] += 1;
            let store = Sqlite::open(place).unwrap();
            assert_eq!(store.check().unwrap().problems, vec![]);
        }
        if (round >= 5 && met.iter().all(|count| *count > 0)) || began.elapsed() > AT_MOST {
            break;
        }
    }
    println!("{} stores were still of the older form, {} were raised", met[0], met[1]);
    assert!(met.iter().all(|count| *count > 0), "too little was tried: {met:?}");
}

/// Raising fails at its last table, so everything before it is undone.
#[test]
fn a_store_that_cannot_be_raised_keeps_its_older_form() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    std::fs::copy(older(), &place).unwrap();
    let on_file = |sql: &str| rusqlite::Connection::open(&place).unwrap().execute_batch(sql).unwrap();
    for (made, name) in [
        ("table taken_over", "taken_over"),
        ("view saying_listed", "saying_listed"),
    ] {
        let what = if made.starts_with("view") {
            " as select 1"
        } else {
            " (in_the_way integer)"
        };
        on_file(&format!("create {made}{what}"));
        assert!(Sqlite::open(&place).is_err(), "{name}");
        let of_its_own = i64::from(name == "taken_over");
        assert_eq!((form(&place), of_the_later_form(&place)), (6, of_its_own), "R1255");
        on_file(&format!("drop {made}"));
    }
    let store = Sqlite::open(&place).unwrap();
    assert_eq!(store.check().unwrap().problems, vec![]);
    drop(store);
    assert_eq!((form(&place), of_the_later_form(&place)), (dna::sqlite::FORM, 5));
}
