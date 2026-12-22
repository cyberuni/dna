//! Starts the browser of the person at this machine.

use std::{
    process::{Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

/// A program that is still running after this has opened the page itself.
const STARTED: Duration = Duration::from_secs(3);

/// The programs that open an address here, the best one first.
fn openers() -> Vec<Vec<String>> {
    let known: &[&[&str]] = if cfg!(windows) {
        &[&["rundll32", "url.dll,FileProtocolHandler"]]
    } else if cfg!(target_os = "macos") {
        &[&["open"]]
    } else {
        &[&["wslview"], &["xdg-open"]]
    };
    let own = std::env::var("BROWSER")
        .ok()
        .filter(|own| !own.is_empty())
        .map(|own| vec![own]);
    let known = known
        .iter()
        .map(|all| all.iter().map(|one| (*one).to_owned()).collect());
    own.into_iter().chain(known).collect()
}

/// Whether some program took the address.
pub fn open(address: &str) -> bool {
    openers().iter().any(|opener| starts(opener, address))
}

fn starts(opener: &[String], address: &str) -> bool {
    let mut command = Command::new(&opener[0]);
    command.args(&opener[1..]).arg(address);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let Ok(mut program) = command.spawn() else { return false };
    let since = Instant::now();
    while since.elapsed() < STARTED {
        match program.try_wait() {
            Ok(Some(ended)) => return ended.success(),
            Ok(None) => sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
    true
}
