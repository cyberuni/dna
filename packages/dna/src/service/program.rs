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
const SPEAKS: u32 = 1;
/// The lowest number of a service that a program of this DNA can work with.
const OLDEST_SERVICE: u32 = 1;
/// The lowest number of a program that a service of this DNA can work with.
const OLDEST_PROGRAM: u32 = 1;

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
            version: env!("CARGO_PKG_VERSION").into(),
            speaks: SPEAKS,
            oldest_service: OLDEST_SERVICE,
            oldest_program: OLDEST_PROGRAM,
            form: FORM,
        }
    }

    /// The program that a service would be started from now, as it tells of itself.
    pub fn current(until: Instant) -> Result<Self, Refused> {
        let place = place()?;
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
        parts(&self.version) > parts(&other.version)
    }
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
    Some(std::env::home_dir()?.join(".local/share/dna"))
}

/// Where the current program is. It is found out once, when the process starts: when the file of a process is replaced
/// or removed later, the system no longer tells where it was.
pub fn place() -> Result<&'static Path, Refused> {
    static PLACE: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    PLACE
        .get_or_init(|| find().map_err(|error| error.to_string()))
        .as_deref()
        .map_err(|why| refused("trouble", format!("it is not known where this DNA is: {why}")))
}

fn find() -> Result<PathBuf, Error> {
    let own = std::env::current_exe()?;
    let versions = own_folder().and_then(|folder| folder.join("versions").canonicalize().ok());
    // Of an installed program, the link says which version is the current one (D106).
    let is_installed = versions.is_some_and(|versions| own.starts_with(versions));
    Ok(match std::env::home_dir().filter(|_| is_installed) {
        Some(home) => home.join(".local/bin/dna"),
        None => own,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
