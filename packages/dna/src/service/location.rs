//! Refuses a place that several processes cannot share safely, before anything is written there (R7).

use crate::api::Failure;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    fs::File,
    mem::ManuallyDrop,
    path::{Path, PathBuf},
    process::Command,
};

/// File systems whose locks do not reach every machine, or that a machine shares with its host, as WSL does with
/// Windows. `macfuse` and `osxfuse` hold any kind, and macOS does not tell which, so they count as shared.
const SHARED: &[&str] = &[
    "9p",
    "afpfs",
    "afs",
    "applevirtiofs",
    "ceph",
    "cifs",
    "drvfs",
    "fuse.rclone",
    "fuse.sshfs",
    "glusterfs",
    "macfuse",
    "ncpfs",
    "nfs",
    "nfs4",
    "osxfuse",
    "prl_fs",
    "smb3",
    "smbfs",
    "vboxsf",
    "virtiofs",
    "vmhgfs",
    "fuse.vmhgfs-fuse",
    "webdav",
];

/// A file system, and the folder where it begins.
struct Mount {
    point: PathBuf,
    kind: String,
    /// The system says that it is not on this machine.
    is_remote: bool,
}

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
    let (mounts, held) = if cfg!(target_os = "macos") {
        let unknown = |why: &str| {
            refused(
                &full,
                &format!("it cannot be learned whether it is on a network drive: {why}"),
            )
        };
        let told = Command::new("/sbin/mount")
            .output()
            .map_err(|error| unknown(&error.to_string()))?;
        let mounts = of_macos(&String::from_utf8_lossy(&told.stdout));
        if mounts.is_empty() {
            return Err(unknown("macOS names no drive"));
        }
        (mounts, as_macos_compares(&full))
    } else {
        let told = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        (of_linux(&told), full.clone())
    };
    if let Some(kind) = shared(&mounts, &held) {
        return Err(refused(&full, &format!("it is on a shared or network drive ({kind})")));
    }
    Ok(full)
}

pub fn refused(place: &Path, why: &str) -> Failure {
    Failure::new(
        "bad-location",
        format!("a store cannot be kept at {}: {why}", place.display()),
    )
}

/// A path as a person types it in a command, whatever is in it.
pub fn typed(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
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
fn shared<'a>(mounts: &'a [Mount], path: &Path) -> Option<&'a str> {
    holding(mounts, path)
        .filter(|mount| mount.is_remote || SHARED.contains(&mount.kind.as_str()))
        .map(|mount| mount.kind.as_str())
}

/// The file system that holds a path: the longest mount point above it, and the last one mounted there.
fn holding<'a>(mounts: &'a [Mount], path: &Path) -> Option<&'a Mount> {
    mounts
        .iter()
        .filter(|mount| path.starts_with(&mount.point))
        .max_by_key(|mount| mount.point.components().count())
}

/// Reads `/proc/self/mountinfo`.
fn of_linux(told: &str) -> Vec<Mount> {
    let mount = |line: &str| {
        let (before, after) = line.split_once(" - ")?;
        let point = before.split(' ').nth(4)?;
        let point = point
            .replace("\\040", " ")
            .replace("\\011", "\t")
            .replace("\\134", "\\");
        Some(Mount {
            point: point.into(),
            kind: after.split(' ').next()?.into(),
            is_remote: false,
        })
    };
    told.lines().filter_map(mount).collect()
}

/// Reads what `mount` prints on macOS, such as `//me@host/a on /Volumes/a (smbfs, nodev, nosuid, mounted by me)`. It
/// says `local` of each file system that is on this machine.
fn of_macos(told: &str) -> Vec<Mount> {
    let mount = |line: &str| {
        let (place, about) = line.strip_suffix(')')?.rsplit_once(" (")?;
        let (_, point) = place.split_once(" on /")?;
        let mut about = about.split(", ");
        Some(Mount {
            point: as_macos_compares(Path::new(&format!("/{point}"))),
            kind: about.next()?.to_lowercase(),
            is_remote: !about.any(|word| word == "local"),
        })
    };
    told.lines().filter_map(mount).collect()
}

/// macOS shows the drive that holds the folders of people at `/` too, and most drives take `A` and `a` for the same.
fn as_macos_compares(path: &Path) -> PathBuf {
    let path = path.to_string_lossy().to_lowercase();
    let path = Path::new(&path);
    match path.strip_prefix("/system/volumes/data") {
        Ok(within) => Path::new("/").join(within),
        Err(_) => path.into(),
    }
}

/// The file that a service opened, to notice when another one takes its place.
pub struct Kept {
    place: PathBuf,
    file: Option<(u64, u64)>,
    /// It was seen away from its place, wherever it is now.
    was_moved: AtomicBool,
    /// It is never closed, because closing a file that SQLite has open would let go of its locks.
    open: ManuallyDrop<Option<File>>,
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

/// What changes when somebody writes into a file: its number, its size and its time.
pub fn written(place: &Path) -> Option<((u64, u64), u64, std::time::SystemTime)> {
    let file = std::fs::metadata(place).ok()?;
    Some((which(place)?, file.len(), file.modified().ok()?))
}

impl Kept {
    pub fn of(place: &Path) -> Self {
        Kept {
            place: place.into(),
            file: which(place),
            was_moved: AtomicBool::new(false),
            open: ManuallyDrop::new(File::open(place).ok()),
        }
    }

    /// Of the file that was opened, wherever it is now.
    pub fn metadata(&self) -> Option<std::fs::Metadata> {
        #[cfg(unix)]
        return self.open.as_ref()?.metadata().ok();
        #[cfg(not(unix))]
        std::fs::metadata(&self.place).ok()
    }

    /// How many names the file has now. None are left when it was deleted. Where the system does not tell, it is one.
    fn names(&self) -> u64 {
        #[cfg(unix)]
        return self
            .metadata()
            .map_or(1, |file| std::os::unix::fs::MetadataExt::nlink(&file));
        #[cfg(not(unix))]
        1
    }

    /// The file has another name now, and not the one it had. What is put into it is found there.
    pub fn is_moved(&self) -> bool {
        let is_moved = self.is_still_there() != Some(true) && self.names() > 0;
        self.was_moved.fetch_or(is_moved, Ordering::SeqCst);
        is_moved
    }

    /// Another process found the file under another name. One with two names was not moved.
    pub fn is_found_elsewhere(&self) {
        let is_moved = self.is_moved() || self.names() == 1;
        self.was_moved.fetch_or(is_moved, Ordering::SeqCst);
    }

    pub fn was_moved(&self) -> bool {
        self.is_moved() || self.was_moved.load(Ordering::SeqCst)
    }

    /// Whether no name leads to the file any more, so nobody else can ever open it. One that was moved, or that has
    /// another hard link, has a name.
    pub fn is_deleted(&self) -> bool {
        self.names() == 0
    }

    /// Whether no other process has the file open with another log than this one.
    pub fn is_alone(&self) -> bool {
        #[cfg(unix)]
        if let Some(file) = &*self.open {
            return super::elsewhere::is_alone(file, &self.place);
        }
        true
    }

    /// `None` when no file is there.
    pub fn is_still_there(&self) -> Option<bool> {
        which(&self.place).map(|now| Some(now) == self.file)
    }

    pub fn gone(&self) -> Failure {
        if self.is_moved() {
            let place = self.place.display();
            let message = format!(
                "the store that was at {place} was moved away while it was in use, and its service still makes a copy. Give \
                 its new place with --store or DNA_STORE"
            );
            return Failure::new("store-moved", message);
        }
        Failure::new(
            "store-gone",
            format!("the file of the store at {} is gone", self.place.display()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_file_is_deleted_only_when_no_name_leads_to_it() {
        let folder = tempfile::tempdir().unwrap();
        let [place, moved, link] = ["a.dna", "b.dna", "c.dna"].map(|name| folder.path().join(name));
        std::fs::write(&place, "a store").unwrap();
        let kept = Kept::of(&place);
        assert!(!kept.is_deleted(), "R503");
        std::fs::rename(&place, &moved).unwrap();
        assert!(kept.is_still_there().is_none() && !kept.is_deleted(), "R1101: moved");
        std::fs::write(&place, "another store").unwrap();
        assert!(kept.is_still_there() == Some(false) && !kept.is_deleted(), "R1101");
        std::fs::hard_link(&moved, &link).unwrap();
        std::fs::remove_file(&moved).unwrap();
        assert!(!kept.is_deleted(), "R1101: another link");
        std::fs::remove_file(&link).unwrap();
        assert!(kept.is_deleted(), "R1101");
    }

    #[test]
    fn the_nearest_mount_decides() {
        let mounts = "1 0 8:1 / / rw - ext4 /dev/sda rw\n\
                      2 1 0:5 / /mnt/c rw,noatime - 9p C:\\134 rw\n\
                      3 1 0:6 / /home/me/my\\040share rw shared:1 - nfs4 host:/x rw";
        let mounts = &of_linux(mounts);
        let kind = |path| holding(mounts, Path::new(path)).unwrap().kind.as_str();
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

    #[test]
    fn a_drive_that_macos_does_not_call_local_is_shared() {
        let mounts = "/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)\n\
                      devfs on /dev (devfs, local, nobrowse)\n\
                      /dev/disk3s5 on /System/Volumes/Data (apfs, local, journaled, nobrowse, protect)\n\
                      map auto_home on /System/Volumes/Data/home (autofs, automounted, nobrowse)\n\
                      /dev/disk4s2 on /Volumes/My (old) disk (hfs, local, nodev, nosuid, journaled, noowners)\n\
                      //me@host/team on /Volumes/team on call (smbfs, nodev, nosuid, mounted by me)\n\
                      host:/x on /System/Volumes/Data/Users/me/nas (nfs, nodev, nosuid, mounted by me)\n\
                      host:/y on /Users/me/other (nfs, nodev, nosuid, mounted by me)\n\
                      me@host: on /Users/me/far (macfuse, local, nodev, nosuid, synchronous, mounted by me)\n\
                      shared on /Volumes/My Shared Files (AppleVirtIOFS, local, automounted)";
        let mounts = &of_macos(mounts);
        assert_eq!(mounts.len(), 10);
        let kind = |path: &str| shared(mounts, &as_macos_compares(Path::new(path)));
        for own in [
            "/Users/me/store.dna",
            "/System/Volumes/Data/Users/me/store.dna",
            "/private/var/folders/a/store.dna",
            "/Users/me/nasty/store.dna",
            "/Volumes/My (old) disk/store.dna",
        ] {
            assert_eq!(kind(own), None, "R7: {own}");
        }
        for (other, its_kind) in [
            ("/Volumes/team on call/store.dna", "smbfs"),
            ("/volumes/Team on call/store.dna", "smbfs"),
            ("/Users/me/nas/store.dna", "nfs"),
            ("/System/Volumes/Data/Users/me/nas/store.dna", "nfs"),
            ("/Users/me/other/store.dna", "nfs"),
            ("/System/Volumes/Data/Users/me/other/store.dna", "nfs"),
            ("/home/me/store.dna", "autofs"),
            ("/Users/me/far/store.dna", "macfuse"),
            ("/Volumes/My Shared Files/store.dna", "applevirtiofs"),
        ] {
            assert_eq!(kind(other), Some(its_kind), "R7: {other}");
        }
    }
}
