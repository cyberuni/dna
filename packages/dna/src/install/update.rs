//! `dna update`: gets the newest version, makes it the current one, and has each older service run it.

use super::{at, releases::Releases, remove_version, Home};
use crate::service::{
    above, is_installed, is_newer, known_above, place, refused, running, Client, Program, Refused, Renewal, SOON,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    thread::sleep,
    time::{Duration, Instant},
};

/// A service that was being started from the version before is in the list of services after this.
const LISTED: Duration = Duration::from_millis(300);

/// What an update did, and what a person still has to look at.
pub struct Updated {
    pub told: Value,
    pub trouble: Option<Refused>,
}

/// A store, and why its service is not one of the current version.
type Failed = (PathBuf, Refused);

#[derive(Default)]
struct Restarted {
    answering: Vec<PathBuf>,
    /// The earlier service goes on.
    going_on: Vec<Failed>,
    /// The new service does not answer.
    not_started: Vec<Failed>,
}

/// Tells the person what is going on through `says`.
pub fn update(says: impl Fn(&str)) -> Result<Updated, Refused> {
    if !is_installed()? {
        return Err(not_the_installed_one(place()?));
    }
    let home = Home::of_user()?;
    let _held = home.hold()?;
    let gone = || {
        refused(
            "not-installed",
            "no DNA is at the place where the install command puts it",
        )
    };
    let file_before = home.current()?.ok_or_else(gone)?;
    let before = Program::at(&home.link, Instant::now() + SOON)?;
    let releases = Releases::known();
    let newest = releases.newest()?;
    if !is_newer(&newest, &before.version) {
        let version = &before.version;
        says(&format!(
            "DNA {version} is installed. The newest that is offered is {newest}."
        ));
        let restarted = restart_older(&before, &says);
        home.clear(version);
        return Ok(updated(version, version, &newest, &restarted));
    }

    says(&format!("Getting DNA {newest}."));
    let (file, new) = get(&home, &releases, &newest)?;
    let raised_before = known_above(before.form);
    home.lead_to(&file)?;
    says(&format!("DNA {newest} is installed."));
    sleep(LISTED);
    let mut restarted = restart_older(&new, &says);
    let stores: Vec<_> = restarted.not_started.iter().map(|(store, _)| store.clone()).collect();
    // An older DNA cannot open a store that got a newer form, so then DNA stays (D109).
    let is_any_raised = || {
        above(before.form, &stores)
            .iter()
            .any(|store| !raised_before.contains(store))
    };
    if !stores.is_empty() && !is_any_served(&new) && !is_any_raised() {
        if let Some(failed) = go_back(&home, &file_before, (&file, &new), &stores, is_any_raised) {
            home.clear(&before.version);
            let causes = std::mem::replace(&mut restarted.not_started, failed);
            restarted.answering.clone_from(&stores);
            restarted
                .answering
                .retain(|store| store.exists() && restarted.not_started.iter().all(|(failed, _)| failed != store));
            return Ok(went_back(&before.version, &newest, &causes, &restarted));
        }
        // Whatever stopped it, the new version is the current one.
        home.lead_to(&file)?;
    }
    home.clear(&newest);
    Ok(updated(&before.version, &newest, &newest, &restarted))
}

/// Gets a version, sees it run here, and puts it beside the current one, which is not touched.
fn get(home: &Home, releases: &Releases, version: &str) -> Result<(PathBuf, Program), Refused> {
    let folder = home.incoming()?;
    let new = folder.join("dna");
    let make_ready = || {
        releases.fetch(version, &new)?;
        make_executable(&new)?;
        let told = Program::at(&new, Instant::now() + SOON)?;
        if told.version != version {
            let message = format!(
                "the program that is offered as DNA {version} says that it is {}",
                told.version
            );
            return Err(refused("wrong-version", message));
        }
        Ok((home.add(&new, version)?, told))
    };
    let ready = make_ready();
    remove_version(&folder);
    ready
}

#[cfg(unix)]
fn make_executable(file: &Path) -> Result<(), Refused> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).map_err(at(file))
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<(), Refused> {
    Ok(())
}

/// Restarts each service that is older than the current program, also one that came into the list meanwhile.
fn restart_older(current: &Program, says: &impl Fn(&str)) -> Restarted {
    let is_older = |service: &Program| current.is_newer_than(service);
    let (mut seen, mut restarted) = (vec![], Restarted::default());
    while let Some(store) = running().into_iter().find(|store| !seen.contains(store)) {
        seen.push(store.clone());
        let place = store.display();
        let found = Client::of(&store).and_then(|client| Ok((client.serving()?, client)));
        let client = match found {
            Ok((Some(service), client)) if is_older(&service) => client,
            Ok(_) => continue,
            Err(why) => {
                restarted.going_on.push((store, why));
                continue;
            }
        };
        // A new service would make an empty store there.
        let is_gone = || says(&format!("The store at {place} is gone. No service is started for it."));
        if !store.exists() {
            is_gone();
            continue;
        }
        let waits = || {
            says(&format!(
                "The service of the store at {place} is making a copy. The update waits until it ended."
            ));
        };
        match client.renew(is_older, waits) {
            Renewal::Answers => restarted.answering.push(store),
            Renewal::GoesOn(why) => restarted.going_on.push((store, why)),
            Renewal::Gone => is_gone(),
            Renewal::NotStarted(why) => restarted.not_started.push((store, why)),
        }
    }
    restarted
}

/// Whether some service of this version or a newer one answers.
fn is_any_served(version: &Program) -> bool {
    let is_served = |store: &PathBuf| {
        Client::of(store).is_ok_and(|client| client.answers(|service| !version.is_newer_than(service)))
    };
    running().iter().any(is_served)
}

/// Makes the version before the current one again, and starts the services of these stores from it. Gives those that do
/// not answer on it either. None is started for a store whose file is gone, because that would make an empty one there.
/// `None` when it is not safe after all.
fn go_back(
    home: &Home,
    file: &Path,
    (new_file, new): (&Path, &Program),
    stores: &[PathBuf],
    is_any_raised: impl Fn() -> bool,
) -> Option<Vec<Failed>> {
    home.lead_to(file).ok()?;
    // Nobody starts a service of the new version any more. One may have begun to answer since that was asked.
    if is_any_served(new) {
        return None;
    }
    let clients: Vec<_> = stores.iter().map(|store| (store, Client::of(store))).collect();
    for client in clients.iter().filter_map(|(_, client)| client.as_ref().ok()) {
        // One that cannot be ended keeps the next one from starting, and that is told.
        let _ = client.kill(new_file);
    }
    // One of them may have gone on until it was ended.
    if is_any_raised() {
        return None;
    }
    let starts = |(store, client): (&PathBuf, Result<Client, Refused>)| {
        let started = client.and_then(|client| client.start_anew());
        started.err().map(|why| (store.clone(), why))
    };
    let is_there = |(store, _): &(&PathBuf, _)| store.exists();
    Some(clients.into_iter().filter(is_there).filter_map(starts).collect())
}

fn listed(failed: &[Failed]) -> String {
    let one = |(store, why): &Failed| {
        let why = why["message"].as_str().unwrap_or_default();
        format!(" {}: {}.", store.display(), why.trim_end_matches('.'))
    };
    failed.iter().map(one).collect()
}

fn told(before: &str, version: &str, newest: &str, restarted: &Restarted) -> Value {
    let failed = restarted.going_on.iter().chain(&restarted.not_started);
    let failed: Vec<_> = failed
        .map(|(store, why)| json!({ "store": store.to_string_lossy(), "cause": why["cause"], "message": why["message"] }))
        .collect();
    let answering: Vec<_> = restarted
        .answering
        .iter()
        .map(|store| store.to_string_lossy())
        .collect();
    json!({
        "before": before, "version": version, "newest": newest, "went_back": false,
        "restarted": answering, "not_restarted": failed,
    })
}

fn updated(before: &str, version: &str, newest: &str, restarted: &Restarted) -> Updated {
    let failed = listed(&restarted.going_on) + &listed(&restarted.not_started);
    let message = format!("DNA {version} is installed, and some services were not restarted from it.{failed}");
    Updated {
        told: told(before, version, newest, restarted),
        trouble: (!failed.is_empty()).then(|| refused("not-restarted", message)),
    }
}

fn went_back(version: &str, newest: &str, causes: &[Failed], restarted: &Restarted) -> Updated {
    let mut message = format!(
        "DNA went back to {version}, because no service answers on {newest}.{}",
        listed(causes)
    );
    let failed = [&restarted.not_started, &restarted.going_on]
        .map(|failed| listed(failed))
        .concat();
    if !failed.is_empty() {
        message += &format!(" Some services were not started from {version} either.{failed}");
    }
    let mut told = told(version, version, newest, restarted);
    told["went_back"] = true.into();
    Updated {
        told,
        trouble: Some(refused("went-back", message)),
    }
}

fn not_the_installed_one(place: &Path) -> Refused {
    // Cargo lists what it installed beside the folder where it puts programs.
    let list = place
        .parent()
        .and_then(Path::parent)
        .map(|root| root.join(".crates.toml"));
    let is_from_cargo = list.is_some_and(|list| list.exists());
    let how = if is_from_cargo {
        "It came through cargo, which updates it: `cargo install --git https://github.com/cyberuni/dna dna`"
    } else {
        "Update it the way it came"
    };
    let message = format!(
        "the install command did not put the DNA at {} there, so an update does not change it. {how}",
        place.display()
    );
    refused("not-installed", message)
}
