//! The program that a service is started from, and the numbers by which a program and a service know whether they can
//! work with each other (D106, D107).

use super::{client::Refused, refused};
use crate::sqlite::FORM;
use serde::{Deserialize, Serialize};
use std::{
    io::{Error, ErrorKind},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::OnceLock,
    time::{Duration, Instant},
};

/// What a program and a service of this DNA say to each other. It rises only when that changes, and not with the
/// version. The client for TypeScript has a number of its own, in `client/index.js`.
const SPEAKS: u32 = 15;
const SAID: &str = concat!("this is DNA ", env!("CARGO_PKG_VERSION"));

/// The version of this DNA. The file of the program holds it only as text, in this sentence, so a test can make another
/// version of the very program that is released. Without `black_box`, the compiler puts it into the comparisons too.
pub fn version() -> &'static str {
    std::hint::black_box(SAID).trim_start_matches("this is DNA ")
}

/// The lowest number of a service that a program of this DNA can work with.
/// A service from before 4 knows an alias by its old name, `handle` (D145). One from before 5 does not understand
/// `any_case`, which the commands send (D146). One from before 6 has no words `added_beside` and `removes`,
/// so it refuses what `fact add` and `fact remove` capture, no `also` in an edit, and no `others_too` (D147). One from before 7
/// does not know the request `newest`, nor `scopes_too` in a question for a state, nor `count_to`, `kind`, `not_kind` and
/// `merged_too` in one for what connects a datum (D148). One from before 8 does not know the request `search`, nor
/// `derived_from` in an edit (D150). One from before 9 does not know `most`, `count_to` and `planned_too` in a question for
/// a state, nor `only_names` in one for datums, and does not tell what a datum takes over (D153). One
/// from before 11 does not know the requests `view` and `change-view`, nor `any_case` in one for a new view, nor `only` in
/// one for datums (D162). One from before 12 does not know `view` in a request that captures, posts, copies, or sets up a
/// view (D182). One from before 13 calls each word without its prefix, and does not know what is seen in a view (D234).
/// One from before 14 does not know `built_in_too` in the request `views`, `views_too` in one for datums, `ended_too` in one
/// for what connects a datum, `only_tell` in one that sets up or changes a view, nor `content` in a condition. Nor does it
/// know `recorded_by` in a request to remove, and what is taken back so is passed over only from form 9 on (D281). One from
/// before 15 does not know the requests `lists`, `change-list` and `log`, and does not tell whether a set is a list.
const OLDEST_SERVICE: u32 = 15;
/// The lowest number of a program that a service of this DNA can work with.
/// One from before 4 looks every text up by the old name of an alias, so it could name nothing by a text (D145).
/// One from before 13 writes `name` for the word `dna:name`, so what it captures would be in a field of a person (D234).
const OLDEST_PROGRAM: u32 = 13;

/// What a DNA tells of itself. One from before it had numbers tells none, and they are 0 here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Program {
    pub version: String,
    pub speaks: u32,
    pub oldest_service: u32,
    pub oldest_program: u32,
    /// The latest form of a store that it reads. Its service gives every store this form.
    pub form: i64,
}

impl Program {
    pub fn this() -> Self {
        Program {
            version: version().into(),
            speaks: SPEAKS,
            oldest_service: OLDEST_SERVICE,
            oldest_program: OLDEST_PROGRAM,
            form: FORM,
        }
    }

    /// The program that a service would be started from now, as it tells of itself.
    pub fn current(until: Instant) -> Result<Self, Refused> {
        Self::at(place()?, until)
    }

    /// The program at this place, as it tells of itself.
    pub fn at(place: &Path, until: Instant) -> Result<Self, Refused> {
        let fails = |why: &str| refused("trouble", format!("the DNA at {} does not run: {why}", place.display()));
        let ask = |typed| said(place, typed, until).map_err(|error| fails(&error.to_string()));
        if let Some(told) = ask("speaks")?.and_then(|told| serde_json::from_str(&told).ok()) {
            return Ok(told);
        }
        // One from before the numbers knows its version only.
        let told = ask("--version")?.unwrap_or_default();
        let version = told
            .strip_prefix("dna ")
            .ok_or_else(|| fails("it does not say which DNA it is"))?;
        Ok(Program {
            version: version.trim().into(),
            ..Program::default()
        })
    }

    /// This program cannot work with a service of `service`, because that one is too old.
    pub fn finds_too_old(&self, service: &Program) -> bool {
        service.speaks == 0 || service.speaks < self.oldest_service
    }

    /// A service of `service` cannot work with this program, because this one is too old. One that tells no number
    /// never is.
    pub fn is_too_old_for(&self, service: &Program) -> bool {
        self.speaks != 0 && self.speaks < service.oldest_program
    }

    pub fn is_newer_than(&self, other: &Program) -> bool {
        is_newer(&self.version, &other.version)
    }
}

/// Whether one version comes after another.
pub fn is_newer(one: &str, other: &str) -> bool {
    parts(one) > parts(other)
}

/// The parts of a version, in order. What is no version is older than any.
fn parts(version: &str) -> Vec<u64> {
    let release = version.split(['-', '+']).next().unwrap_or_default();
    release.split('.').map_while(|part| part.parse().ok()).collect()
}

/// What a program prints. `None` when it says that it failed.
fn said(program: &Path, typed: &str, until: Instant) -> Result<Option<String>, Error> {
    let mut asked = Command::new(program)
        .arg(typed)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    while asked.try_wait()?.is_none() {
        if Instant::now() >= until {
            asked.kill()?;
            asked.wait()?;
            return Err(ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let output = asked.wait_with_output()?;
    Ok(output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into()))
}

/// The folder that DNA has for each user, wherever that user keeps stores.
pub fn own_folder() -> Option<PathBuf> {
    Some(folder_in(&std::env::home_dir()?))
}

fn folder_in(home: &Path) -> PathBuf {
    home.join(".local/share/dna")
}

struct Found {
    place: PathBuf,
    is_installed: bool,
}

/// Where the current program is. It is found out once, when the process starts: when the file of a process is replaced
/// or removed later, the system no longer tells where it was.
fn found() -> Result<&'static Found, Refused> {
    static FOUND: OnceLock<Result<Found, String>> = OnceLock::new();
    FOUND
        .get_or_init(|| {
            let own = std::env::current_exe().map_err(|error| error.to_string())?;
            Ok(find(own, std::env::home_dir()))
        })
        .as_ref()
        .map_err(|why| refused("trouble", format!("it is not known where this DNA is: {why}")))
}

pub fn place() -> Result<&'static Path, Refused> {
    Ok(&found()?.place)
}

/// Whether this process runs the installed program, in whichever version (K42).
pub fn is_installed() -> Result<bool, Refused> {
    Ok(found()?.is_installed)
}

fn find(own: PathBuf, home: Option<PathBuf>) -> Found {
    // macOS tells of the link by which it was started, and Linux of the file.
    let own = own.canonicalize().unwrap_or(own);
    let is_in = |home: &PathBuf| {
        let versions = folder_in(home).join("versions").canonicalize();
        // What an install makes ready there is not installed yet.
        let is_version = |rest: &Path| !rest.to_string_lossy().starts_with('.');
        versions.is_ok_and(|versions| own.strip_prefix(versions).is_ok_and(is_version))
    };
    // Of an installed program, the link says which version is the current one (D106).
    match home.filter(is_in) {
        Some(home) => Found {
            place: home.join(".local/bin/dna"),
            is_installed: true,
        },
        None => Found {
            place: own,
            is_installed: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Linux never tells of the link, so this stands in for macOS.
    #[cfg(unix)]
    #[test]
    fn an_installed_program_that_was_started_by_its_link_is_known() {
        use std::{fs, os::unix::fs::symlink};
        let folder = tempfile::tempdir().unwrap();
        let home = folder.path().canonicalize().unwrap();
        let (link, version) = (home.join(".local/bin/dna"), folder_in(&home).join("versions/1.0.0/dna"));
        for file in [&link, &version, &home.join("built/dna")] {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
        }
        fs::write(&version, "").unwrap();
        fs::write(home.join("built/dna"), "").unwrap();
        symlink(&version, &link).unwrap();
        for own in [&link, &version] {
            let found = find(own.clone(), Some(home.clone()));
            assert!(found.is_installed && found.place == link, "R858: {}", own.display());
        }
        let ready = folder_in(&home).join("versions/.incoming.1/dna");
        assert!(!find(ready, Some(home.clone())).is_installed, "R858");
        let found = find(home.join("built/dna"), Some(home.clone()));
        assert!(!found.is_installed && found.place == home.join("built/dna"), "R858");
    }

    #[test]
    fn numbers_decide_who_is_too_old_and_versions_do_not() {
        let with = |speaks, oldest_service, oldest_program| Program {
            speaks,
            oldest_service,
            oldest_program,
            ..Program::this()
        };
        let (program, untold) = (with(5, 3, 0), Program::default());
        assert!(program.finds_too_old(&with(2, 0, 0)) && !program.finds_too_old(&with(3, 0, 0)));
        assert!(program.is_too_old_for(&with(9, 0, 6)) && !program.is_too_old_for(&with(9, 0, 5)));
        assert!(
            untold.finds_too_old(&untold),
            "a service that tells no number is too old"
        );
        assert!(
            !untold.is_too_old_for(&with(9, 0, 9)),
            "a program that tells none is not"
        );
    }

    #[test]
    fn versions_are_compared_by_number() {
        let of = |version: &str| Program {
            version: version.into(),
            ..Program::default()
        };
        assert!(of("0.10.0").is_newer_than(&of("0.9.1")) && of("0.1.0").is_newer_than(&of("")));
        assert!(!of("0.1.0").is_newer_than(&of("0.1.0")) && !of("0.1.0").is_newer_than(&of("0.2.0")));
    }
}
