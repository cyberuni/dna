//! What the system tells of the processes of this machine: Linux in `/proc`, and macOS through `ps` and `lsof`.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// The files that a process has open. `None` when the system does not tell.
pub fn files_of(process: u32) -> Option<Vec<PathBuf>> {
    if !cfg!(target_os = "linux") {
        return files_by_lsof(process);
    }
    let files = fs::read_dir(format!("/proc/{process}/fd")).ok()?.flatten();
    Some(files.filter_map(|file| fs::read_link(file.path()).ok()).collect())
}

/// The way of macOS. It is public so that a test tries it on Linux too.
pub fn files_by_lsof(process: u32) -> Option<Vec<PathBuf>> {
    let told = said("lsof", &["-w", "-n", "-P", "-F", "n", "-p", &process.to_string()])?;
    let files = told.lines().filter_map(|line| line.strip_prefix('n'));
    Some(files.map(PathBuf::from).collect())
}

/// The processes that have a file open, as macOS tells it. It is public so that a test tries it on Linux too.
pub fn users_by_lsof(place: &Path) -> Vec<u32> {
    let told = said("lsof", &["-w", "-n", "-P", "-F", "p", "--", &place.to_string_lossy()]).unwrap_or_default();
    let users = told.lines().filter_map(|line| line.strip_prefix('p')?.parse().ok());
    users.collect()
}

/// The file of the program that a process runs, and not of a shell or another program around it.
pub fn runs(process: u32) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return runs_by_lsof(process);
    }
    fs::read_link(format!("/proc/{process}/exe")).ok()
}

/// The way of macOS. It is public so that a test tries it on Linux too.
pub fn runs_by_lsof(process: u32) -> Option<PathBuf> {
    let process = process.to_string();
    let told = said(
        "lsof",
        &["-w", "-n", "-P", "-a", "-d", "txt", "-F", "n", "-p", &process],
    )?;
    // The libraries come after it.
    told.lines().find_map(|line| line.strip_prefix('n')).map(PathBuf::from)
}

/// The processes that run this program and serve a store or are about to: each was started as DNA starts a service, or
/// by hand and has the lock open.
pub fn serving(store: &Path, lock: &Path, program: &Path) -> Vec<u32> {
    let program = program.canonicalize().unwrap_or_else(|_| program.into());
    let started = format!(" --store {} serve", store.display());
    let serves = |(process, typed): &(u32, String)| {
        let is_by_hand = || typed.split(' ').any(|word| word == "serve");
        let has_lock = || files_of(*process).is_some_and(|files| files.iter().any(|file| file == lock));
        (typed.ends_with(&started) || (is_by_hand() && has_lock()))
            && runs(*process).is_some_and(|file| file == program)
    };
    let found = all().into_iter().filter(serves);
    found.map(|(process, _)| process).collect()
}

/// The place that the service of a store was started with, when the process is one. It is empty when none was typed.
pub fn store_of(process: u32) -> Option<PathBuf> {
    // To look through every process takes long on a busy machine.
    let typed = match cfg!(target_os = "linux") {
        true => typed_for(&PathBuf::from(format!("/proc/{process}")))?,
        false => all().into_iter().find(|(number, _)| *number == process)?.1,
    };
    let before = typed
        .strip_suffix(" serve")
        .or_else(|| Some(typed.split_once(" serve ")?.0))?;
    Some(before.split_once(" --store ").map_or("", |(_, place)| place).into())
}

/// What was typed to start a process, on Linux.
fn typed_for(process: &Path) -> Option<String> {
    let typed = fs::read(process.join("cmdline")).ok()?;
    let typed = String::from_utf8_lossy(&typed).replace('\0', " ");
    Some(typed.trim_end().to_owned())
}

/// Each process, and what was typed to start it.
fn all() -> Vec<(u32, String)> {
    if !cfg!(target_os = "linux") {
        return all_by_ps();
    }
    let read = |process: fs::DirEntry| {
        let number = process.file_name().to_str()?.parse().ok()?;
        Some((number, typed_for(&process.path())?))
    };
    let processes = fs::read_dir("/proc").into_iter().flatten().flatten();
    processes.filter_map(read).collect()
}

/// The way of macOS. It is public so that a test tries it on Linux too.
pub fn all_by_ps() -> Vec<(u32, String)> {
    let told = said("ps", &["-A", "-w", "-w", "-o", "pid=", "-o", "args="]).unwrap_or_default();
    let read = |line: &str| {
        let (number, typed) = line.trim().split_once(' ')?;
        Some((number.parse().ok()?, typed.trim().to_owned()))
    };
    told.lines().filter_map(read).collect()
}

fn said(program: &str, typed: &[&str]) -> Option<String> {
    let mut asked = Command::new(program);
    // Otherwise a name that is not plain ASCII is written another way.
    asked.args(typed).env("LC_ALL", "en_US.UTF-8");
    let done = asked.stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).into())
}
