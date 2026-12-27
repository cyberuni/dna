//! What persons and machines do to stores, in a random order. It counts what was confirmed, and looks for it.
//!
//! It takes some seconds. `DNA_ANY_ORDER_SECONDS` has it go on for longer, and `DNA_ANY_ORDER_SEED` begins with that one.

use super::place::*;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    os::unix::fs::MetadataExt,
    path::Path,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

/// Every text that is in a store, by its number.
type Held = BTreeSet<usize>;

/// What is known of one file.
#[derive(Clone, Default)]
struct Of {
    /// What it has to hold, or to say that it lacks something.
    held: Held,
    /// What was erased from it for good.
    erased: Held,
    /// Something else than a text can be what is missing: the record of a copy or of an erasure, or the note alone.
    is_noted: bool,
    /// Which of the two stores it is, or a copy of that.
    store: usize,
}

/// What is known of one text.
struct Text {
    store: usize,
    /// Those that were asked for at the same moment have the same one.
    moment: usize,
    /// Its datum, once it was confirmed.
    id: Option<String>,
}

struct Run {
    place: Place,
    seed: u64,
    random: u64,
    /// A file is known by its number on the drive.
    expected: BTreeMap<u64, Of>,
    /// Copies that were made together with their logs, by all of their bytes, and what each holds.
    whole: Vec<(u64, Of)>,
    texts: BTreeMap<usize, Text>,
    moment: usize,
    /// Who records, in each of the two stores.
    by: Vec<String>,
    /// Which file is at each place, after the last thing that a person did to them. DNA moves, makes and removes none.
    there: BTreeMap<String, u64>,
    /// How often a store was opened without what is missing, because it said so.
    told: usize,
    /// How often a store said that it lacks something, and lacked nothing that was confirmed.
    wrongly: usize,
    /// Texts that a store was asked to keep, and nobody was told whether it did.
    unsure: Held,
    /// A service was killed. When that was in the milliseconds between the note in the file and the change that takes it
    /// back, the file alone says that it lacks something, and is whole (D158).
    is_cut: bool,
    /// What SQLite shares beside one store was put beside another one, or came back, and a service can still have it open.
    is_swapped: bool,
    /// How often a service was too slow to begin, or to let go of the file, and that was refused. A machine whose drive is
    /// busy can take longer than DNA waits.
    slow: usize,
    count: usize,
    folders: usize,
    reader: Option<Child>,
    done: Vec<String>,
}

const FOLDERS: [&str; 3] = ["a", "b", "c"];

impl Run {
    fn new(seed: u64) -> Self {
        let place = Place::empty();
        fs::create_dir(place.at("c")).unwrap();
        let mut run = Run {
            place,
            seed,
            random: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            expected: BTreeMap::new(),
            whole: vec![],
            texts: BTreeMap::new(),
            moment: 0,
            by: vec![],
            there: BTreeMap::new(),
            told: 0,
            wrongly: 0,
            unsure: Held::new(),
            is_cut: false,
            is_swapped: false,
            slow: 0,
            count: 0,
            folders: 0,
            reader: None,
            done: vec![],
        };
        run.begins("a/x.dna");
        if run.below(2) == 0 {
            run.place
                .dna("b/x.dna", &["view", "new", "home", "--by", "Ada"])
                .unwrap();
            run.begins("b/x.dna");
        }
        run
    }

    fn begins(&mut self, store: &str) {
        let of = Of {
            store: self.by.len(),
            ..Of::default()
        };
        self.expected.insert(self.file(store).unwrap(), of);
        let found = self.place.dna(store, &["view", "list"]).unwrap();
        self.by.push(found["views"][0]["includes"][0].as_str().unwrap().into());
        self.there = self.files();
        self.capture(store, 3);
    }

    fn below(&mut self, end: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random >> 16) as usize % end
    }

    fn fails(&self, why: impl std::fmt::Display) -> ! {
        self.keeps("at the failure");
        panic!("seed {}: {why}\n  {}", self.seed, self.done.join("\n  "));
    }

    /// The files as they are now, for whoever looks for the cause. `DNA_ANY_ORDER_KEEP` names a folder for them.
    fn keeps(&self, when: &str) {
        if let Some(folder) = env::var_os("DNA_ANY_ORDER_KEEP") {
            let to = Path::new(&folder).join(format!("{} {when}", self.seed));
            let _ = Command::new("cp").arg("-r").args([self.place.at(""), to]).status();
        }
    }

    fn file(&self, store: &str) -> Option<u64> {
        fs::metadata(self.place.at(store)).ok().map(|file| file.ino())
    }

    /// The place of a store that a link leads to, or its own.
    fn real(&self, store: &str) -> String {
        let real = fs::canonicalize(self.place.at(store)).ok();
        let real = real.and_then(|real| Some(real.strip_prefix(self.place.at("")).ok()?.to_str()?.to_owned()));
        real.unwrap_or_else(|| store.into())
    }

    fn is_link(&self, store: &str) -> bool {
        self.place.at(store).is_symlink()
    }

    /// Every file of a store, and no link.
    fn files(&self) -> BTreeMap<String, u64> {
        let all = self.stores().into_iter().filter(|store| !self.is_link(store));
        all.filter_map(|store| Some((store.clone(), self.file(&store)?)))
            .collect()
    }

    /// A person did something in these folders, and nobody did anything to the stores in the others.
    fn changed(&mut self, folders: &[&str]) {
        let there = self.files();
        let others = |all: &BTreeMap<String, u64>| {
            let mut all = all.clone();
            all.retain(|store, _| !folders.contains(&store.split_once('/').unwrap().0));
            all
        };
        if others(&there) != others(&self.there) {
            self.fails(format!("the stores were {:?}, and are {there:?}", self.there));
        }
        self.there = there;
    }

    /// Looks at what a store holds, against everything that was asked of it.
    fn judges(&mut self, store: &str, held: &Held, is_told: bool) {
        let file = self
            .file(store)
            .unwrap_or_else(|| self.fails(format!("{store} is gone")));
        let Some(of) = self.expected.get(&file).cloned() else {
            self.fails(format!("nobody made the store at {store}"));
        };
        let text = |text: &usize| &self.texts[text];
        let of_another: Vec<_> = held.iter().filter(|one| text(one).store != of.store).collect();
        if !of_another.is_empty() {
            self.fails(format!("{store} holds {of_another:?} of another store"));
        }
        let lost: Held = of.held.difference(held).copied().collect();
        if is_told {
            // It can lack the newest ones only.
            let newest = of.held.intersection(held).map(|one| text(one).moment).max();
            let wrong: Vec<_> = lost.iter().filter(|one| Some(text(one).moment) < newest).collect();
            if !wrong.is_empty() {
                self.fails(format!("{store} lacks {wrong:?}, and holds what came later: {held:?}"));
            }
            self.told += 1;
            self.wrongly += usize::from(lost.is_empty());
            if lost.is_empty() {
                let unsure: Vec<_> = self.unsure.difference(held).copied().collect();
                self.done.push(format!(
                    "{store} lacks nothing that was confirmed, and said that it lacks something. Not told of: {unsure:?}. A \
                     service was killed: {}",
                    self.is_cut
                ));
                if unsure.is_empty() && !self.is_cut && !of.is_noted {
                    self.fails(format!("{store} lacks nothing, and nothing explains why it says so"));
                }
            }
        } else {
            if !lost.is_empty() {
                self.fails(format!("{store} lacks {lost:?} without a word"));
            }
            let back: Vec<_> = of.erased.intersection(held).collect();
            if !back.is_empty() {
                self.fails(format!("{store} holds {back:?} again, which were erased"));
            }
        }
        let of = self.expected.get_mut(&file).unwrap();
        of.erased.retain(|one| !held.contains(one));
        of.held = held.clone();
    }

    fn stores(&self) -> Vec<String> {
        let all = fs::read_dir(self.place.at("")).unwrap().flatten();
        let names = all.map(|folder| format!("{}/x.dna", folder.file_name().to_string_lossy()));
        let mut found: Vec<_> = names.filter(|store| self.file(store).is_some()).collect();
        found.sort();
        found
    }

    /// What a store holds. A refusal is followed word by word, and what it says to be missing is no longer looked for.
    fn opens(&mut self, store: &str) -> Held {
        let mut is_told = false;
        for _ in 0..8 {
            let refused = match self.place.dna(store, &["change", "list", "--most", "5000"]) {
                Ok(held) => {
                    let held = numbers(&held);
                    self.judges(store, &held, is_told);
                    return held;
                }
                Err(refused) => refused,
            };
            let told = message(&refused);
            self.done.push(format!("{store}: {refused}"));
            // Asked again. One that never begins fails in the end.
            if is_slow(&refused) {
                self.slow += 1;
                continue;
            }
            let log = self.place.at(&format!("{}-wal", self.real(store)));
            if refused["cause"] == "damaged" && told.contains("Look at its last place") {
                if !self.finds_its_log(store) {
                    // Whatever has its log was written over since. The store said so.
                    self.told += 1;
                    let real = self.real(store);
                    fs::remove_file(self.place.at(&real)).unwrap();
                    self.changed(&[real.split_once('/').unwrap().0]);
                    return Held::new();
                }
            } else if self.is_swapped && told.contains("End that program") {
                // A service still has what was put beside this store.
                let process = told.split_whitespace().nth(1).unwrap();
                let _ = Command::new("kill")
                    .args(["-9", process])
                    .stderr(Stdio::null())
                    .status();
                ends(process.parse().unwrap());
            } else if refused["cause"] != "leftovers" {
                self.fails(format!("{store} does not open"));
            } else if let Some((_, rest)) = told.split_once(" beside it, and ") {
                self.count += 1;
                fs::rename(&log, self.place.at(&format!("kept {}", self.count))).unwrap();
                // It stays there, because another copy may need it too.
                fs::copy(rest.split_once(", which holds").unwrap().0, log).unwrap();
            } else if let Some((_, rest)) = told.split_once("Its log is ") {
                fs::rename(rest.split_once(". Move that to ").unwrap().0, log).unwrap();
            } else if told.contains("Move it away") || told.contains("may belong") {
                self.count += 1;
                fs::rename(log, self.place.at(&format!("kept {}", self.count))).unwrap();
            } else {
                self.place.does_what_it_says(&refused);
                is_told = true;
            }
        }
        self.fails(format!("what {store} says leads nowhere"));
    }

    /// Looks everywhere for a log with which a store can be read.
    fn finds_its_log(&mut self, store: &str) -> bool {
        let own = self.place.at(&format!("{}-wal", self.real(store)));
        let folders = fs::read_dir(self.place.at("")).unwrap().flatten();
        let files = folders
            .map(|folder| folder.path())
            .flat_map(|folder| match folder.is_dir() {
                true => vec![folder.join("x.dna-wal")],
                false => vec![folder],
            });
        let logs: Vec<_> = files
            .filter(|log| fs::metadata(log).is_ok_and(|log| log.len() > 0))
            .collect();
        logs.iter().any(|log| {
            fs::copy(log, &own).unwrap();
            let is_it = self.place.dna(store, &["store", "show"]).is_ok();
            if !is_it {
                fs::remove_file(&own).unwrap();
            }
            is_it
        })
    }

    /// New ones that a store is asked for at one moment.
    fn texts(&mut self, store: &str, many: usize) -> Vec<usize> {
        let from = self.count;
        self.count += many;
        self.moment += 1;
        let of = self.file(store).and_then(|file| self.expected.get(&file));
        let store = of
            .unwrap_or_else(|| self.fails(format!("nobody made the store at {store}")))
            .store;
        let (moment, all) = (self.moment, from..self.count);
        let new = |one| {
            (
                one,
                Text {
                    store,
                    moment,
                    id: None,
                },
            )
        };
        self.texts.extend(all.clone().map(new));
        all.collect()
    }

    /// Whoever got a confirmation can look for it in the file that is there.
    fn confirmed(&mut self, store: &str, text: usize, told: &Result<Value, Value>) {
        match told {
            Ok(told) => {
                let file = self.file(store).filter(|file| self.expected.contains_key(file));
                let Some(file) = file else {
                    self.fails(format!("{store}: {text} was confirmed, and its file is not there"));
                };
                self.expected.get_mut(&file).unwrap().held.insert(text);
                self.texts.get_mut(&text).unwrap().id = told["datum"].as_str().map(str::to_owned);
            }
            Err(refused) => {
                if refused["cause"] == "result-not-known" {
                    self.unsure.insert(text);
                }
                self.refused(store, refused);
            }
        }
    }

    /// Fails, unless this is what a store may say after what was done to it.
    fn refused(&mut self, store: &str, refused: &Value) {
        let known = ["leftovers", "result-not-known", "store-moved", "store-gone"];
        let is_read = refused["cause"] == "in-use" && (self.reader.is_some() || self.is_swapped);
        let is_slow = is_slow(refused);
        self.slow += usize::from(is_slow);
        // A kill while the log was put into the file, and then the file came here alone. Its log is looked for at the end.
        let is_torn = refused["cause"] == "damaged" && message(refused).contains("Look at its last place");
        // A copy that was never opened has no log yet. SQLite cannot give it one while another program reads it.
        let is_locked = self.reader.is_some() && message(refused).contains("database is locked");
        if !is_locked && !is_read && !is_slow && !is_torn && !known.iter().any(|cause| refused["cause"] == *cause) {
            self.fails(format!("{store}: {refused}"));
        }
        self.done.push(format!("  refused: {}", refused["cause"]));
    }

    fn capture(&mut self, store: &str, many: usize) {
        self.capture_each(store, many, 0);
    }

    fn capture_each(&mut self, store: &str, many: usize, longer: usize) {
        for _ in 0..many {
            let text = self.texts(store, 1)[0];
            let told = adds(&self.place, store, text, longer);
            let is_refused = told.is_err();
            self.confirmed(store, text, &told);
            if is_refused {
                break;
            }
        }
    }

    /// Captures while something else happens.
    fn capture_while(&mut self, stores: &[String], happens: impl FnOnce(&Place)) {
        let texts = self.texts(&stores[0], stores.len());
        let place = &self.place;
        let told: Vec<_> = thread::scope(|scope| {
            let asked: Vec<_> = stores
                .iter()
                .zip(&texts)
                .map(|(store, text)| scope.spawn(|| adds(place, store, *text, 0)))
                .collect();
            happens(place);
            asked.into_iter().map(|asked| asked.join().unwrap()).collect()
        });
        for ((store, text), told) in stores.iter().zip(texts).zip(told) {
            self.confirmed(store, text, &told);
        }
    }

    /// The file of a store is at another place too, as it was at the one, and whatever was there is gone.
    fn is_copied(&mut self, from: u64, to: &str) {
        let mut of = self.expected.get(&from).cloned().unwrap_or_default();
        // A service that ends writes to the file twice, and the copy can be from between the two (D158).
        of.is_noted = true;
        self.expected.insert(self.file(to).unwrap(), of);
    }

    /// All of the bytes of a store with a log, as one number.
    fn bytes(&self, store: &str) -> Option<u64> {
        let mut all = DefaultHasher::new();
        for ending in WITH_LOG {
            fs::read(self.place.at(&format!("{}{ending}", self.real(store))))
                .ok()?
                .hash(&mut all);
        }
        self.has_log(store).then(|| all.finish())
    }

    /// A copy that was made with its log can be put together again from parts, and nothing tells that it was.
    fn is_as_copied(&mut self, to: &str) {
        let Some(bytes) = self.bytes(to) else { return };
        if let Some((_, held)) = self.whole.iter().find(|(one, _)| *one == bytes) {
            self.expected.insert(self.file(to).unwrap(), held.clone());
        }
    }

    fn is_whole_copy(&mut self, to: &str) {
        if let Some(bytes) = self.bytes(to) {
            let held = self.expected[&self.file(to).unwrap()].clone();
            self.whole.push((bytes, held));
        }
    }

    /// What the store at `to` has to hold, when its file has the very bytes of the other one.
    fn is_same(&self, store: &str, to: &str) -> Option<Of> {
        let bytes = |store: &str| fs::read(self.place.at(store)).ok();
        let is_same = bytes(to).is_some() && bytes(store) == bytes(to);
        is_same.then(|| self.expected.get(&self.file(to)?).cloned())?
    }

    fn has_log(&self, store: &str) -> bool {
        fs::metadata(self.place.at(&format!("{}-wal", self.real(store)))).is_ok_and(|log| log.len() > 0)
    }

    /// Another program reads, or only has the store open. When one does already, it goes on.
    fn is_read(&mut self, store: &str, is_reading: bool) {
        if self.reader.is_none() {
            self.reader = Some(reads(&self.place.at(store), is_reading));
        }
    }

    fn kills(&mut self, store: &str) {
        self.is_cut = true;
        kills(&self.place, &self.real(store));
    }

    /// Asks something twice. Once a service runs, nothing holds an answer up.
    fn asks(&mut self, store: &str) {
        let service = |run: &Self| fs::read(run.place.at(&format!("{}.door", run.real(store)))).ok();
        if let Err(refused) = self.place.dna(store, &["view", "list"]) {
            return self.refused(store, &refused);
        }
        let (before, asked) = (service(self), Instant::now());
        let told = self.place.dna(store, &["view", "list"]);
        let time = asked.elapsed();
        if told.is_ok() && service(self) == before && time > Duration::from_secs(4) {
            self.fails(format!("{store}: a question took {time:?}"));
        }
    }

    /// Another program has the store open, and what SQLite shares with it is removed, or an older one comes back.
    fn shared_is_changed(&mut self, store: &str) {
        let (shared, kept) = (
            self.place.at(&format!("{}-shm", self.real(store))),
            self.place.at("kept-shm"),
        );
        if self.below(2) == 0 {
            self.is_read(store, false);
        }
        if kept.exists() {
            self.is_swapped = true;
            fs::rename(kept, shared).unwrap();
        } else if self.below(2) == 0 {
            let _ = fs::rename(shared, kept);
        } else {
            let _ = fs::remove_file(shared);
        }
        if self.below(2) == 0 {
            self.is_read(store, false);
        }
        self.capture(store, 1);
        match self.below(3) {
            0 => self.kills(store),
            1 => {
                let file = fs::OpenOptions::new().append(true).open(self.place.at(store)).unwrap();
                file.set_modified(std::time::SystemTime::now()).unwrap();
                self.capture(store, 1);
            }
            _ => {}
        }
    }

    fn is_noted(&mut self, store: &str) -> Of {
        let file = self.file(store).unwrap();
        let of = self.expected.get_mut(&file).unwrap();
        of.is_noted = true;
        of.clone()
    }

    fn store_is_copied(&mut self, store: &str) {
        let of = self.is_noted(store);
        if self.below(3) == 0 {
            self.kills(store);
            self.is_read(store, true);
        }
        self.folders += 1;
        let new = format!("made {}", self.folders);
        fs::create_dir(self.place.at(&new)).unwrap();
        let to = format!("{new}/x.dna");
        let copy = ["store", "copy", &self.place.text(&to), "--by", &self.by[of.store]];
        match self.place.dna(store, &copy) {
            Ok(_) => {
                self.changed(&[&new]);
                self.expected.insert(self.file(&to).unwrap(), of);
            }
            // Nothing is left of it, which is looked for.
            Err(refused) => self.refused(store, &refused),
        }
        self.asks(store);
    }

    fn erases(&mut self, store: &str) {
        let of = self.is_noted(store);
        let known: Vec<_> = of.held.iter().filter(|one| self.texts[one].id.is_some()).collect();
        if known.is_empty() {
            return;
        }
        let text = *known[self.below(known.len())];
        let (id, by) = (self.texts[&text].id.clone().unwrap(), &self.by[of.store]);
        let told = self
            .place
            .dna(store, &["datum", "erase", &id, "--field", "name", "--by", by]);
        let file = self.file(store).unwrap();
        match told {
            Ok(told) => {
                let of = self.expected.get_mut(&file).unwrap();
                of.held.remove(&text);
                of.erased.insert(text);
                let says = format!("text number {text}.");
                let has = |ending: &str| {
                    let bytes = fs::read(self.place.at(&format!("{}{ending}", self.real(store)))).unwrap_or_default();
                    bytes.windows(says.len()).any(|part| part == says.as_bytes())
                };
                if told["pending"] == false && WITH_LOG.iter().any(|ending| has(ending)) {
                    self.fails(format!("{store}: {text} was erased, and its bytes are there"));
                }
            }
            Err(refused) => {
                if refused["cause"] == "result-not-known" {
                    self.expected.get_mut(&file).unwrap().held.remove(&text);
                    self.unsure.insert(text);
                }
                self.refused(store, &refused);
            }
        }
    }

    fn step(&mut self) {
        let since = Instant::now();
        self.changed(&[]);
        let stores = self.stores();
        let Some(store) = (!stores.is_empty()).then(|| stores[self.below(stores.len())].clone()) else {
            return;
        };
        let file = self.file(&store).unwrap();
        let to = format!("{}/x.dna", FOLDERS[self.below(FOLDERS.len())]);
        let wait = Duration::from_micros(self.below(60_000) as u64);
        // The third one more often, because a service puts the log into the file only then while it runs.
        let what = self.below(26);
        let what = if what < 22 { what } else { 3 };
        self.done.push(format!("{what}: {store}, {to}, {wait:?}"));
        let is_other = to != store
            && self.file(&to) != Some(file)
            && self.place.at(&to).parent().unwrap().exists()
            && !self.is_link(&store)
            && !self.is_link(&to);
        let folder = |store: &str| store.split_once('/').unwrap().0.to_owned();
        let folders = [folder(&store), folder(&to)];
        let folders = folders.each_ref().map(String::as_str);
        match what {
            0..=2 => {
                let many = 1 + self.below(5);
                self.capture(&store, many);
            }
            // So long that the log is put into the file meanwhile.
            3 => {
                self.capture_each(&store, 12, 100_000);
                self.capture(&store, 1);
            }
            4..=6 if is_other => {
                let endings = if what == 4 { FILE } else { WITH_LOG };
                let same = self.is_same(&store, &to).filter(|_| self.has_log(&to));
                for ending in endings {
                    let (from, to) = (format!("{store}{ending}"), format!("{to}{ending}"));
                    let _ = fs::rename(self.place.at(&from), self.place.at(&to));
                }
                self.changed(&folders);
                // What is there now is what was there before, to the byte. Nothing can tell that it was another file.
                if let Some(held) = same.filter(|_| what == 4) {
                    self.expected.insert(file, held);
                }
                self.is_as_copied(&to);
            }
            7 | 8 if is_other => {
                let has_log = self.place.at(&format!("{store}-wal")).exists();
                let is_over = self.file(&to).is_some();
                let same = self.is_same(&store, &to).filter(|_| what == 7 || !has_log);
                for ending in if what == 7 { FILE } else { WITH_LOG } {
                    let (from, to) = (format!("{store}{ending}"), format!("{to}{ending}"));
                    let _ = fs::copy(self.place.at(&from), self.place.at(&to));
                }
                self.changed(&folders);
                self.is_copied(file, &to);
                // Nobody asks for anything, and what was written over the file stays as it is.
                if is_over {
                    let written = fs::read(self.place.at(&to)).unwrap();
                    thread::sleep(20 * wait);
                    if fs::read(self.place.at(&to)).unwrap() != written {
                        self.fails(format!("{to} was written over, and somebody wrote to it"));
                    }
                }
                // A copy of the same bytes changes nothing, by whatever name.
                if let Some(held) = same {
                    self.expected.insert(self.file(&to).unwrap(), held);
                }
                match what == 8 && has_log {
                    true => self.is_whole_copy(&to),
                    false => self.is_as_copied(&to),
                }
            }
            9 => {
                let folder = store.split_once('/').unwrap().0;
                self.folders += 1;
                let new = format!("renamed {}", self.folders);
                fs::rename(self.place.at(folder), self.place.at(&new)).unwrap();
                // Whoever comes next finds an empty folder of the old name.
                let _ = fs::create_dir(self.place.at(folder));
                self.changed(&[folder, &new]);
            }
            10 if self.folders < 6 => {
                let folder = store.split_once('/').unwrap().0;
                self.folders += 1;
                let new = format!("copied {}", self.folders);
                let done = Command::new("cp")
                    .arg("-r")
                    .args([self.place.at(folder), self.place.at(&new)])
                    .status();
                assert!(done.unwrap().success());
                self.changed(&[&new]);
                self.is_copied(file, &format!("{new}/x.dna"));
                self.is_whole_copy(&format!("{new}/x.dna"));
            }
            11 if is_other && self.file(&to).is_none() => {
                fs::hard_link(self.place.at(&store), self.place.at(&to)).unwrap();
                self.changed(&folders);
            }
            17 if is_other && self.file(&to).is_none() => {
                std::os::unix::fs::symlink(self.place.at(&store), self.place.at(&to)).unwrap();
            }
            18 => self.shared_is_changed(&store),
            19 if self.folders < 6 => self.store_is_copied(&store),
            20 => self.erases(&store),
            21 => self.asks(&store),
            12 => {
                self.is_cut = true;
                let (asked, real) = (vec![store.clone(); 3], self.real(&store));
                self.capture_while(&asked, |place| {
                    thread::sleep(wait);
                    kills(place, &real);
                });
            }
            13 => self.kills(&store),
            // The end of a service, cut short at any moment of it.
            14 => {
                self.is_cut = true;
                let (place, real) = (&self.place, self.real(&store));
                thread::scope(|scope| {
                    let asked = scope.spawn(|| place.dna(&store, &["service", "stop"]));
                    thread::sleep(Duration::from_millis(290) + wait);
                    kills(place, &real);
                    let _ = asked.join();
                });
            }
            15 => match self.reader.take() {
                Some(reader) => ends_reading(reader),
                None => self.reader = Some(reads(&self.place.at(&store), wait.as_micros().is_multiple_of(2))),
            },
            // Several begin at once, by every name that the file has.
            16 => {
                self.kills(&store);
                let names: Vec<_> = stores.iter().filter(|one| self.file(one) == Some(file)).collect();
                let asked: Vec<_> = (0..5).map(|at| names[at % names.len()].clone()).collect();
                self.capture_while(&asked, |_| ());
            }
            _ => {}
        }
        self.done.push(format!("  it took {:?}", since.elapsed()));
        if self.below(3) == 0 {
            // Longer than a service takes to see that its file was moved.
            thread::sleep(Duration::from_millis(1500));
        }
    }

    /// Every store that is left is opened, with no service of before. What a kill left counts as much as what an end did.
    fn ends(&mut self) {
        if let Some(reader) = self.reader.take() {
            ends_reading(reader);
        }
        self.changed(&[]);
        let is_killed = self.below(2) == 0;
        self.is_cut |= is_killed;
        self.done.push(format!("the end, killed: {is_killed}"));
        for store in self.stores() {
            match is_killed {
                true => kills(&self.place, &self.real(&store)),
                false => drop(self.place.dna(&store, &["service", "stop"])),
            }
        }
        self.changed(&[]);
        self.keeps("at the end");
        for store in self.stores() {
            self.opens(&store);
            if self.file(&store).is_none() {
                continue;
            }
            match self.place.dna(&store, &["store", "check"]) {
                Ok(told) if told["whole"] == true => {}
                told => self.fails(format!("{store} is not whole: {told:?}")),
            }
            // Two names of one file, and the next one is asked without this service.
            let _ = self.place.dna(&store, &["service", "stop"]);
        }
    }
}

/// A service that did not begin in time, or did not let go of the file in time.
fn is_slow(refused: &Value) -> bool {
    let is_held = || message(refused).contains("It is the service of the store at");
    refused["cause"] == "not-reached" || (refused["cause"] == "in-use" && is_held())
}

fn numbers(held: &Value) -> Held {
    let held = held.to_string();
    let texts = held.split("text number ").skip(1);
    texts.filter_map(|text| text.split_once('.')?.0.parse().ok()).collect()
}

fn adds(place: &Place, store: &str, text: usize, longer: usize) -> Result<Value, Value> {
    let text = format!("text number {text}.{}", "y".repeat(longer));
    place.dna(store, &["datum", "add", &text, "--by", "Ada"])
}

/// The service that the door beside a store leads to, when it is one.
fn kills(place: &Place, store: &str) {
    let door = fs::read(place.at(&format!("{store}.door"))).unwrap_or_default();
    let process = serde_json::from_slice::<Value>(&door)
        .ok()
        .and_then(|door| door["process"].as_u64());
    // The number can be that of another program by now.
    let serves = |process: &u64| {
        let typed = Command::new("ps")
            .args(["-o", "args=", "-p", &process.to_string()])
            .output();
        typed.is_ok_and(|typed| String::from_utf8_lossy(&typed.stdout).contains(&place.text("")))
    };
    if let Some(process) = process.filter(serves) {
        let mut kill = Command::new("kill");
        kill.args(["-9", &process.to_string()]).stderr(Stdio::null());
        let _ = kill.status();
        // The system is slow to end one while many others write.
        ends_within(process, Duration::from_secs(60));
    }
}

/// Another program that reads the store until it is told to end: this very test program.
fn reads(store: &Path, is_reading: bool) -> Child {
    let mut reader = Command::new(env::current_exe().unwrap());
    reader.args(["--exact", "any_order::another_program", "--ignored", "--nocapture"]);
    reader.env("DNA_READ", store).env("DNA_READING", is_reading.to_string());
    let mut reader = reader.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut said = String::new();
    let mut heard = [0];
    while !said.contains("it reads") && reader.stdout.as_mut().unwrap().read(&mut heard).unwrap() > 0 {
        said.push(heard[0] as char);
    }
    reader
}

fn ends_reading(mut reader: Child) {
    drop(reader.stdin.take());
    let _ = reader.wait();
}

#[test]
#[ignore = "the program that others start to read a store"]
fn another_program() {
    let Some(store) = env::var_os("DNA_READ") else { return };
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    if let Ok(file) = rusqlite::Connection::open_with_flags(store, flags) {
        let is_reading = env::var("DNA_READING").as_deref() == Ok("true");
        let _ = file.execute_batch("begin; select count(*) from datum");
        if !is_reading {
            let _ = file.execute_batch("commit");
        }
        println!("it reads");
        let _ = std::io::stdin().read_to_end(&mut vec![]);
    }
}

/// copy#R1108, copy#R1116, reach#R1103, reach#R1104
#[test]
fn nothing_that_was_confirmed_is_missing_without_a_word() {
    let set = |name: &str| env::var(name).ok().and_then(|value| value.parse().ok());
    let until = Instant::now() + Duration::from_secs(set("DNA_ANY_ORDER_SECONDS").unwrap_or(10));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let seed = AtomicU64::new(set("DNA_ANY_ORDER_SEED").unwrap_or(now.as_micros() as u64));
    let [runs, confirmed, told, wrongly, slow] = [const { AtomicUsize::new(0) }; 5];
    thread::scope(|scope| {
        for _ in 0..set("DNA_ANY_ORDER_AT_ONCE").unwrap_or(6) {
            scope.spawn(|| {
                while Instant::now() < until {
                    let mut run = Run::new(seed.fetch_add(1, Ordering::SeqCst));
                    for _ in 0..4 + run.below(14) {
                        run.step();
                    }
                    run.ends();
                    runs.fetch_add(1, Ordering::SeqCst);
                    confirmed.fetch_add(run.count, Ordering::SeqCst);
                    told.fetch_add(run.told, Ordering::SeqCst);
                    wrongly.fetch_add(run.wrongly, Ordering::SeqCst);
                    slow.fetch_add(run.slow, Ordering::SeqCst);
                    if run.wrongly > 0 && env::var_os("DNA_ANY_ORDER_SECONDS").is_some() {
                        eprintln!("seed {}\n  {}", run.seed, run.done.join("\n  "));
                    }
                }
            });
        }
    });
    let [runs, confirmed, told, wrongly, slow] = [runs, confirmed, told, wrongly, slow].map(AtomicUsize::into_inner);
    eprintln!("{runs} runs, {confirmed} captures; {told} stores said that they lack something, {wrongly} of them lack nothing that was confirmed; {slow} times a service was too slow");
}
