//! The versions that are offered, and how one is got. DNA asks for them only while a person runs an update (R860).
//! `apps/web/public/install.sh` gets the first version the same way, where no DNA is there to do it.

use super::at;
use crate::service::{refused, Refused};
use std::{
    fs::File,
    io::{Error, ErrorKind},
    path::Path,
    process::{Command, Output, Stdio},
};

const KNOWN: &str = "https://github.com/cyberuni/dna/releases";

/// The programs of a release, one for each supported system.
pub const PROGRAMS: [&str; 4] = ["dna-linux-x64", "dna-linux-arm64", "dna-macos-arm64", "dna-macos-x64"];

pub struct Releases {
    address: String,
}

impl Releases {
    /// Another address is for tests, or for a copy of the releases.
    pub fn known() -> Self {
        let other = std::env::var("DNA_RELEASES").ok().filter(|other| !other.is_empty());
        Releases {
            address: other.unwrap_or_else(|| KNOWN.into()),
        }
    }

    /// The newest version, told by where its address leads. Asking for that is not limited, as the API of GitHub is.
    pub fn newest(&self) -> Result<String, Refused> {
        let not_known = |why: &str| {
            let message = format!("it cannot be learned which version is the newest: {why}. Nothing was changed");
            refused("newest-not-known", message)
        };
        let address = format!("{}/latest", self.address);
        let asked = ["--head", "--output", "/dev/null", "--write-out", "%{url_effective}"];
        let led = self
            .get(&address, &asked, Stdio::piped())
            .map_err(|why| not_known(&why))?;
        let led = String::from_utf8_lossy(&led.stdout).into_owned();
        led.rsplit_once("/v")
            .map(|(_, version)| version)
            .filter(|version| is_version(version))
            .map(String::from)
            .ok_or_else(|| not_known("no version is offered"))
    }

    /// Gets the program of a version for this machine, and checks it before anyone can use it.
    pub fn fetch(&self, version: &str, to: &Path) -> Result<(), Refused> {
        let not_whole = |why: String| refused("not-whole", format!("DNA {version} cannot be got: {why}"));
        let name = name().ok_or_else(|| not_whole("no program is offered for this system".into()))?;
        let address = |file| format!("{}/download/v{version}/{file}", self.address);
        let sums = self
            .get(&address("SHA256SUMS"), &[], Stdio::piped())
            .map_err(not_whole)?;
        let sums = String::from_utf8_lossy(&sums.stdout).into_owned();
        let published = sums
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(_, of)| of.trim_start_matches([' ', '*']) == name)
            .map(|(sum, _)| sum)
            .ok_or_else(|| not_whole(format!("no checksum is published for {name}")))?;
        // It is opened here, and not by curl. When this process is killed, curl goes on for a moment, and must not write
        // into the file of the next update.
        let file = File::create(to).map_err(at(to))?;
        self.get(&address(name), &[], file.into()).map_err(not_whole)?;
        let found = sum(to)?;
        if !found.eq_ignore_ascii_case(published) {
            return Err(not_whole(format!(
                "{name} does not match the checksum published for it"
            )));
        }
        Ok(())
    }

    /// Runs curl, which brought DNA here, so DNA needs no part of its own for a safe line.
    fn get(&self, address: &str, asked: &[&str], to: Stdio) -> Result<Output, String> {
        let mut curl = Command::new("curl");
        curl.args(["--fail", "--silent", "--show-error", "--location"]);
        // It gives up on a line that is dead, and not on one that is slow.
        curl.args(["--connect-timeout", "20", "--speed-limit", "100", "--speed-time", "30"]);
        if self.address.starts_with("https:") {
            curl.args(["--proto", "=https"]);
        }
        curl.args(asked).arg(address);
        let done = curl.stdin(Stdio::null()).stdout(to).stderr(Stdio::piped()).output();
        let done = done.map_err(|error| not_run("curl", &error))?;
        if done.status.success() {
            return Ok(done);
        }
        let said = String::from_utf8_lossy(&done.stderr);
        Err(said.lines().last().unwrap_or("curl failed").trim().into())
    }
}

fn not_run(program: &str, error: &Error) -> String {
    match error.kind() {
        ErrorKind::NotFound => format!("the program {program} is not on this machine"),
        _ => format!("{program} does not run: {error}"),
    }
}

/// A version is part of an address and the name of a folder.
fn is_version(text: &str) -> bool {
    let is_known = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    text.starts_with(|c: char| c.is_ascii_digit()) && text.chars().all(is_known)
}

/// The file of a release that runs on this machine (D108).
fn name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("dna-linux-x64"),
        ("linux", "aarch64") => Some("dna-linux-arm64"),
        ("macos", "aarch64") => Some("dna-macos-arm64"),
        // An Apple processor runs a program for the other one too, only slower. It gets its own from now on.
        ("macos", "x86_64") if is_apple_processor() => Some("dna-macos-arm64"),
        ("macos", "x86_64") => Some("dna-macos-x64"),
        _ => None,
    }
}

fn is_apple_processor() -> bool {
    let asked = Command::new("sysctl").args(["-n", "hw.optional.arm64"]).output();
    asked.is_ok_and(|told| told.stdout.starts_with(b"1"))
}

/// The SHA-256 of a file. Linux has the first program, and macOS the second one.
fn sum(file: &Path) -> Result<String, Refused> {
    let cannot = |why: &str| refused("not-checked", format!("the new DNA cannot be checked: {why}"));
    for (program, typed) in [("sha256sum", &[][..]), ("shasum", &["-a", "256"])] {
        let given = File::open(file).map_err(at(file))?;
        let done = Command::new(program)
            .args(typed)
            .stdin(given)
            .stderr(Stdio::null())
            .output();
        let done = match done {
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            done => done.map_err(|error| cannot(&not_run(program, &error)))?,
        };
        let told = String::from_utf8_lossy(&done.stdout);
        let sum = told.split(' ').next().filter(|_| done.status.success());
        return sum
            .map(String::from)
            .ok_or_else(|| cannot(&format!("{program} failed")));
    }
    Err(cannot("neither sha256sum nor shasum is on this machine"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_version_is_used_as_one() {
        assert!(is_version("0.10.2") && is_version("1.0.0-rc.1"));
        for other in ["", "..", "../x", "1/../..", "latest", "1.0 0"] {
            assert!(!is_version(other), "{other}");
        }
    }
}
