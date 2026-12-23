//! The services that run for a user, whatever the place of their stores (D109). Each has a file in one folder.

use super::{
    door::{is_owned, private},
    program::own_folder,
};
use std::{
    ffi::OsString,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{Error, Write},
    path::{Path, PathBuf},
};

fn folder() -> Option<PathBuf> {
    Some(own_folder()?.join("services"))
}

/// A store has one file, also after a service of it was killed and could not remove it.
fn entry(folder: &Path, store: &Path) -> PathBuf {
    let mut name = DefaultHasher::new();
    store.hash(&mut name);
    folder.join(format!("{:016x}", name.finish()))
}

/// Only the process that owns the store may do this. A service that cannot be listed serves all the same.
pub fn add(store: &Path) {
    let _ = folder().map(|folder| add_to(&folder, store));
}

fn add_to(folder: &Path, store: &Path) -> Result<(), Error> {
    fs::create_dir_all(folder)?;
    let written = serde_json::to_vec(store.as_os_str())?;
    private().open(entry(folder, store))?.write_all(&written)
}

/// Only the process that owns the store may do this.
pub fn remove(store: &Path) {
    let _ = folder().map(|folder| fs::remove_file(entry(&folder, store)));
}

/// The stores of this user that have a service now.
pub fn running() -> Vec<PathBuf> {
    folder().map(|folder| running_in(&folder)).unwrap_or_default()
}

/// What a killed service left in the folder names a store that no process owns.
fn running_in(folder: &Path) -> Vec<PathBuf> {
    let store_of = |entry: fs::DirEntry| serde_json::from_slice::<OsString>(&fs::read(entry.path()).ok()?).ok();
    let mut stores: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(store_of(entry.ok()?)?.into()))
        .filter(|store: &PathBuf| is_owned(store).unwrap_or(true))
        .collect();
    stores.sort_unstable();
    stores.dedup();
    stores
}

#[cfg(test)]
mod tests {
    use super::{super::door::own, *};

    #[test]
    fn only_a_store_with_a_service_is_listed_as_running() {
        let folder = tempfile::tempdir().unwrap();
        let services = folder.path().join("services");
        assert!(running_in(&services).is_empty());
        let stores = ["a.dna", "b.dna", "é \n.dna"].map(|name| folder.path().join(name));
        let owned = [&stores[0], &stores[2]].map(|store| own(store).unwrap().unwrap());
        for store in stores.iter().chain(&stores) {
            add_to(&services, store).unwrap();
        }
        assert_eq!(running_in(&services), [stores[0].clone(), stores[2].clone()], "D109");
        drop(owned);
        assert!(running_in(&services).is_empty(), "D109: a service that was killed");
    }
}
