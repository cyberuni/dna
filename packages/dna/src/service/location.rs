//! Refuses a place that several processes cannot share safely, before anything is written there (R7).

use crate::api::Failure;
use std::path::{Path, PathBuf};

/// File systems whose locks do not reach every machine, or that WSL shares with Windows.
const SHARED: &[&str] = &[
    "9p",
    "afs",
    "ceph",
    "cifs",
    "drvfs",
    "fuse.rclone",
    "fuse.sshfs",
    "glusterfs",
    "ncpfs",
    "nfs",
    "nfs4",
    "prl_fs",
    "smb3",
    "smbfs",
    "vboxsf",
    "virtiofs",
    "vmhgfs",
    "fuse.vmhgfs-fuse",
];

/// The full path of a store, once its place is known to be safe.
pub fn checked(store: &Path) -> Result<PathBuf, Failure> {
    let full = std::path::absolute(store).map_err(|error| refused(store, &error.to_string()))?;
    // Links are followed, because the file they lead to decides what is safe. The store itself may not exist yet.
    let full = match (full.canonicalize(), full.parent(), full.file_name()) {
        (Ok(full), _, _) => full,
        (_, Some(folder), Some(name)) => existing(folder).join(name),
        _ => return Err(refused(store, "this is not a file")),
    };
    if full.to_string_lossy().starts_with(r"\\") && !full.to_string_lossy().starts_with(r"\\?\") {
        return Err(refused(&full, "it is on a network drive"));
    }
    if let Ok(mounts) = std::fs::read_to_string("/proc/self/mountinfo") {
        if let Some(kind) = shared(&mounts, &full) {
            return Err(refused(&full, &format!("it is on a shared or network drive ({kind})")));
        }
    }
    Ok(full)
}

pub fn refused(place: &Path, why: &str) -> Failure {
    Failure::new(
        "bad-location",
        format!("a store cannot be kept at {}: {why}", place.display()),
    )
}

/// Resolves the part of a folder that exists, and keeps the rest as it is written.
fn existing(folder: &Path) -> PathBuf {
    match (folder.canonicalize(), folder.parent(), folder.file_name()) {
        (Ok(folder), _, _) => folder,
        (_, Some(parent), Some(name)) => existing(parent).join(name),
        _ => folder.to_path_buf(),
    }
}

/// The kind of the drive that holds a path, when others may use it too.
fn shared(mounts: &str, path: &Path) -> Option<String> {
    kind_of(mounts, path).filter(|kind| SHARED.contains(&kind.as_str()))
}

/// The kind of the file system that holds a path: the longest mount point above it, and the last one mounted there.
fn kind_of(mounts: &str, path: &Path) -> Option<String> {
    let mut nearest = None;
    for line in mounts.lines() {
        let Some((before, after)) = line.split_once(" - ") else {
            continue;
        };
        let Some(point) = before.split(' ').nth(4) else {
            continue;
        };
        let point = point
            .replace("\\040", " ")
            .replace("\\011", "\t")
            .replace("\\134", "\\");
        let depth = Path::new(&point).components().count();
        if path.starts_with(&point) && nearest.is_none_or(|(deepest, _)| depth >= deepest) {
            nearest = Some((depth, after.split(' ').next()?));
        }
    }
    nearest.map(|(_, kind)| kind.into())
}

/// The file that a service opened, to notice when another one takes its place.
pub struct Kept {
    place: PathBuf,
    file: Option<(u64, u64)>,
}

#[cfg(unix)]
fn which(place: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(place).ok().map(|file| (file.dev(), file.ino()))
}

/// Windows does not let a file go that a process has open.
#[cfg(not(unix))]
fn which(_: &Path) -> Option<(u64, u64)> {
    Some((0, 0))
}

impl Kept {
    pub fn of(place: &Path) -> Self {
        Kept {
            place: place.into(),
            file: which(place),
        }
    }

    /// `None` when no file is there.
    pub fn is_still_there(&self) -> Option<bool> {
        which(&self.place).map(|now| Some(now) == self.file)
    }

    pub fn gone(&self) -> Failure {
        Failure::new(
            "store-gone",
            format!("the file of the store at {} is gone", self.place.display()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_mount_decides() {
        let mounts = "1 0 8:1 / / rw - ext4 /dev/sda rw\n\
                      2 1 0:5 / /mnt/c rw,noatime - 9p C:\\134 rw\n\
                      3 1 0:6 / /home/me/my\\040share rw shared:1 - nfs4 host:/x rw";
        let kind = |path| kind_of(mounts, Path::new(path)).unwrap();
        assert_eq!(kind("/home/me/store.dna"), "ext4");
        assert_eq!(kind("/mnt/c/Users/store.dna"), "9p");
        assert_eq!(kind("/mnt/cd/store.dna"), "ext4");
        assert_eq!(kind("/home/me/my share/store.dna"), "nfs4");
        let is_shared = |path| shared(mounts, Path::new(path)).is_some();
        assert!(
            is_shared("/mnt/c/store.dna") && is_shared("/home/me/my share/a.dna"),
            "R7"
        );
        assert!(!is_shared("/home/me/store.dna"), "R7");
    }
}
