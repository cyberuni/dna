//! The program that the install command put on the machine: where it is, and how a version becomes the current one (D106).

mod advice;
mod releases;
mod update;

pub use update::update;

use crate::service::{self, own_folder, refused, Program, Refused, SOON};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{Error, ErrorKind},
    path::{Path, PathBuf},
    time::Instant,
};

/// What begins the names of the folders in which a version is made ready. The install script uses them too.
const INCOMING: &str = "incoming";
/// The one that holds it is the only install or update that runs. The system takes it back from one that was killed.
const LOCK: &str = "install.lock";

/// Where the installed program of a person is.
struct Home {
    /// Holds the versions, each in a folder of its own.
    folder: PathBuf,
    /// The link to the current version, by which a person starts DNA.
    link: PathBuf,
}

fn failed(what: impl std::fmt::Display) -> impl Fn(Error) -> Refused {
    move |error| refused("trouble", format!("{what}: {error}"))
}

fn at(place: &Path) -> impl Fn(Error) -> Refused + '_ {
    failed(place.display())
}

/// Has the names in a folder reach the disk, so that a crash of the machine does not undo a move.
fn keep(folder: &Path) -> Result<(), Refused> {
    let kept = File::open(folder).and_then(|folder| folder.sync_all());
    // Windows opens no folder.
    if cfg!(unix) {
        kept.map_err(at(folder))
    } else {
        Ok(())
    }
}

fn remove(place: &Path) {
    let _ = fs::remove_dir_all(place).or_else(|_| fs::remove_file(place));
}

impl Home {
    fn of_user() -> Result<Self, Refused> {
        let homes = own_folder().zip(std::env::home_dir());
        let (folder, home) = homes.ok_or_else(|| refused("trouble", "it is not known where your home folder is"))?;
        Ok(Home {
            folder,
            link: home.join(".local/bin/dna"),
        })
    }

    fn versions(&self) -> PathBuf {
        self.folder.join("versions")
    }

    /// Keeps every other install and update away, until the file is closed.
    fn hold(&self) -> Result<File, Refused> {
        let place = self.folder.join(LOCK);
        fs::create_dir_all(&self.folder).map_err(at(&self.folder))?;
        let own = || OpenOptions::new().append(true).create(true).open(&place);
        let file = handed_over(&place).map_or_else(own, Ok).map_err(at(&place))?;
        match file.try_lock() {
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(refused(
                "running",
                "an install or an update of DNA is running. Nothing was changed",
            )),
            Err(TryLockError::Error(error)) => Err(at(&place)(error)),
        }
    }

    /// The file of the current version, which may be missing. `None` when nothing is at the place for DNA.
    fn current(&self) -> Result<Option<PathBuf>, Refused> {
        let is_there = match fs::symlink_metadata(&self.link) {
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            found => found.map(|_| true).map_err(at(&self.link))?,
        };
        if !is_there {
            return Ok(None);
        }
        let leads_to = fs::read_link(&self.link).ok().filter(|file| {
            let is_in = |file: &Path, versions: &Path| file.starts_with(versions);
            let full = file.canonicalize().ok().zip(self.versions().canonicalize().ok());
            is_in(file, &self.versions()) || full.is_some_and(|(file, versions)| is_in(&file, &versions))
        });
        leads_to.map(Some).ok_or_else(|| {
            let message = format!(
                "the install command did not put the dna at {} there, so it is left as it is",
                self.link.display()
            );
            refused("not-installed", message)
        })
    }

    /// A new folder in which a version is made ready. What an earlier one left is not used.
    fn incoming(&self) -> Result<PathBuf, Refused> {
        let folder = self.folder.join(INCOMING);
        remove(&folder);
        fs::create_dir_all(&folder).map_err(at(&folder))?;
        Ok(folder)
    }

    /// Takes a program that is whole and runs here among the versions. It is not the current one yet.
    fn add(&self, program: &Path, version: &str) -> Result<PathBuf, Refused> {
        let folder = self.versions().join(version);
        fs::create_dir_all(&folder).map_err(at(&folder))?;
        let place = folder.join("dna");
        let moved = File::open(program)
            .and_then(|file| file.sync_all())
            .and_then(|()| fs::rename(program, &place));
        moved.map_err(at(&place))?;
        keep(&folder)?;
        keep(&self.versions())?;
        Ok(place)
    }

    fn new_link(&self) -> PathBuf {
        self.link.with_file_name(".dna.new")
    }

    /// Makes a version the current one, in one step.
    fn lead_to(&self, version: &Path) -> Result<(), Refused> {
        let (new, folder) = (self.new_link(), self.link.parent().unwrap_or(&self.link));
        fs::create_dir_all(folder).map_err(at(folder))?;
        remove(&new);
        link(version, &new).map_err(at(&new))?;
        // Something else may have been put there since it was looked at.
        self.current()?;
        fs::rename(&new, &self.link).map_err(at(&self.link))?;
        keep(folder)
    }

    /// Removes what installs and updates that were cut short left, and every version but the current one and the one
    /// before it. An update installs newer versions only, so the one before is the newest of the older ones, and a newer
    /// one never became the current one, or DNA went back from it.
    fn clear(&self, current: &str) {
        remove(&self.new_link());
        let names = |folder: &Path| -> Vec<String> {
            let all = fs::read_dir(folder).into_iter().flatten().flatten();
            all.filter_map(|entry| entry.file_name().into_string().ok()).collect()
        };
        for name in names(&self.folder).iter().filter(|name| name.starts_with(INCOMING)) {
            remove(&self.folder.join(name));
        }
        let as_program = |version: &str| Program {
            version: version.into(),
            ..Program::default()
        };
        let (current, none) = (as_program(current), Program::default());
        let mut versions: Vec<_> = names(&self.versions())
            .iter()
            .map(|name| as_program(name))
            // What is no version is not from DNA.
            .filter(|version| version.is_newer_than(&none))
            .collect();
        versions.retain(|version| version.is_newer_than(&current) || current.is_newer_than(version));
        let older = versions.iter().filter(|version| current.is_newer_than(version));
        let before = older.reduce(|one, other| if other.is_newer_than(one) { other } else { one });
        for version in versions.iter().filter(|version| Some(*version) != before) {
            remove(&self.versions().join(&version.version));
        }
    }
}

/// The install script holds the lock from its beginning, and hands it over as the standard input.
#[cfg(unix)]
fn handed_over(place: &Path) -> Option<File> {
    use std::os::{fd::AsFd, unix::fs::MetadataExt};
    let given = File::from(std::io::stdin().as_fd().try_clone_to_owned().ok()?);
    let which = |file: fs::Metadata| (file.dev(), file.ino());
    let is_it = which(given.metadata().ok()?) == which(fs::metadata(place).ok()?);
    is_it.then_some(given)
}

#[cfg(not(unix))]
fn handed_over(_: &Path) -> Option<File> {
    None
}

#[cfg(unix)]
fn link(to: &Path, place: &Path) -> Result<(), Error> {
    std::os::unix::fs::symlink(to, place)
}

/// No version is offered for such a system (D108).
#[cfg(not(unix))]
fn link(_: &Path, _: &Path) -> Result<(), Error> {
    Err(ErrorKind::Unsupported.into())
}

/// Puts the program that runs this in place, and gives what the person is told at the end of the install. The install
/// script checked it, and it runs, or it would not be here.
pub fn install_this(offered: &str) -> Result<String, Refused> {
    let version = service::version();
    if version != offered {
        let message = format!("the program that is offered as DNA {offered} says that it is {version}");
        return Err(refused("wrong-version", message));
    }
    let home = Home::of_user()?;
    let _held = home.hold()?;
    // Another install may have come first, when this one could not hold the lock from its beginning.
    if home.current()?.is_some() {
        if let Ok(installed) = Program::at(&home.link, Instant::now() + SOON) {
            return Ok(format!("DNA {} is installed already.", installed.version));
        }
    }
    let new = home.incoming()?.join("dna");
    let own = std::env::current_exe().map_err(failed("it is not known where this DNA is"))?;
    fs::copy(own, &new).map_err(at(&new))?;
    home.lead_to(&home.add(&new, version)?)?;
    home.clear(version);
    Ok(format!("DNA {version} is installed.\n{}", advice::on_path(&home.link)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> (tempfile::TempDir, Home) {
        let place = tempfile::tempdir().unwrap();
        let home = Home {
            folder: place.path().join("share/dna"),
            link: place.path().join("bin/dna"),
        };
        (place, home)
    }

    fn add(home: &Home, version: &str) -> PathBuf {
        let new = home.incoming().unwrap().join("dna");
        fs::write(&new, version).unwrap();
        home.add(&new, version).unwrap()
    }

    fn versions(home: &Home) -> Vec<String> {
        let all = fs::read_dir(home.versions()).unwrap();
        let mut names: Vec<_> = all
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The steps between which a test cannot stop a process at will: each leaves what was there, or a whole version.
    #[test]
    fn a_version_becomes_the_current_one_in_one_step() {
        let (_place, home) = home();
        assert_eq!(home.current().unwrap(), None);
        let first = add(&home, "0.9.0");
        assert_eq!(
            home.current().unwrap(),
            None,
            "R847: added, and not the current one yet"
        );
        home.lead_to(&first).unwrap();
        let second = add(&home, "0.10.0");
        assert_eq!(fs::read_to_string(&home.link).unwrap(), "0.9.0", "R852, R854");
        // Stopped before the new link took the place of the old one.
        link(&first, &home.new_link()).unwrap();
        assert_eq!(fs::read_to_string(&home.link).unwrap(), "0.9.0", "R852, R854");
        home.lead_to(&second).unwrap();
        assert_eq!(fs::read_to_string(&home.link).unwrap(), "0.10.0", "R847, R855");
        assert!(fs::symlink_metadata(home.new_link()).is_err(), "R853");
    }

    #[test]
    fn what_the_install_did_not_put_there_is_never_replaced() {
        let (place, home) = home();
        let first = add(&home, "0.1.0");
        fs::create_dir_all(home.link.parent().unwrap()).unwrap();
        let other = place.path().join("other");
        fs::write(&other, "other").unwrap();
        fs::write(&home.link, "mine").unwrap();
        assert_eq!(home.lead_to(&first).unwrap_err()["cause"], "not-installed", "R842");
        assert_eq!(fs::read_to_string(&home.link).unwrap(), "mine", "R842");
        fs::remove_file(&home.link).unwrap();
        link(&other, &home.link).unwrap();
        assert_eq!(home.lead_to(&first).unwrap_err()["cause"], "not-installed", "R842");
        assert_eq!(fs::read_link(&home.link).unwrap(), other, "R842");
    }

    #[test]
    fn only_the_current_version_and_the_one_before_it_are_kept() {
        let (_place, home) = home();
        for version in ["0.2.0", "0.9.0", "0.10.0", "0.11.0", "0.12.0", "notes"] {
            add(&home, version);
        }
        for left in ["incoming", "incoming.x1"] {
            fs::create_dir_all(home.folder.join(left)).unwrap();
        }
        home.lead_to(&home.versions().join("0.11.0/dna")).unwrap();
        home.clear("0.11.0");
        assert_eq!(versions(&home), ["0.10.0", "0.11.0", "notes"], "R853, R861");
        assert_eq!(fs::read_dir(&home.folder).unwrap().count(), 1, "R853");
        home.clear("0.11.0");
        assert_eq!(versions(&home), ["0.10.0", "0.11.0", "notes"], "R861");
    }

    #[test]
    fn one_that_is_gone_holds_back_no_other() {
        let (_place, home) = home();
        let held = home.hold().unwrap();
        assert_eq!(home.hold().unwrap_err()["cause"], "running", "R850");
        drop(held);
        home.hold().expect("R850");
    }
}
