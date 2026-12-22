//! Asks the service of a store, and starts it when it is not running.

use super::{location, Door};
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const LONGEST_START: Duration = Duration::from_secs(20);

pub struct Client {
    store: PathBuf,
}

/// A refusal as the service told it: its cause and a message.
pub type Refused = Value;

fn refused(cause: &str, message: impl Into<String>) -> Refused {
    json!({ "cause": cause, "message": message.into() })
}

fn as_refused(failure: impl serde::Serialize) -> Refused {
    serde_json::to_value(failure).unwrap_or_default()
}

impl Client {
    pub fn of(store: &Path) -> Result<Client, Refused> {
        Ok(Client {
            store: location::checked(store).map_err(as_refused)?,
        })
    }

    /// Sends one request. With `wait`, a request for changes waits that long for the next one.
    pub fn ask(&self, request: &Value, wait: Duration) -> Result<Value, Refused> {
        let mut stale = None;
        loop {
            let (door, line) = self.connect(stale.as_ref())?;
            let (status, body) = send(&door, line, request, wait)?;
            match status {
                200 => return Ok(body),
                // The service of this store is gone, and another one got its port. It did nothing with the request.
                401 if stale.is_none() => stale = Some(door),
                _ => return Err(body),
            }
        }
    }

    /// The door of a service that answers, started now if there was none. A stale door is one that leads elsewhere.
    fn connect(&self, stale: Option<&Door>) -> Result<(Door, TcpStream), Refused> {
        let reach = || {
            let door = Door::find(&self.store).filter(|door| Some(door) != stale)?;
            let line = TcpStream::connect((Ipv4Addr::LOCALHOST, door.port)).ok()?;
            Some((door, line))
        };
        if let Some(reached) = reach() {
            return Ok(reached);
        }
        let mut service = self.start()?;
        let (started, mut running) = (Instant::now(), true);
        while started.elapsed() < LONGEST_START {
            if let Some(reached) = reach() {
                return Ok(reached);
            }
            if running {
                if let Ok(Some(status)) = service.try_wait() {
                    // It leaves without complaint when another process was first. Then that one's door is awaited.
                    running = false;
                    if !status.success() {
                        let mut said = String::new();
                        let _ = service.stderr.take().map(|mut errors| errors.read_to_string(&mut said));
                        let last = said.lines().last().unwrap_or_default();
                        return Err(serde_json::from_str(last).unwrap_or_else(|_| refused("trouble", said.trim())));
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(refused("trouble", "the service did not start in time"))
    }

    fn start(&self) -> Result<std::process::Child, Refused> {
        let trouble = |error: std::io::Error| refused("trouble", format!("the service cannot be started: {error}"));
        let mut service = Command::new(std::env::current_exe().map_err(trouble)?);
        service.arg("--store").arg(&self.store).arg("serve");
        service
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        // It outlives the process that needed it first, and does not hold its folder.
        if let Some(folder) = self.store.parent().filter(|folder| folder.exists()) {
            service.current_dir(folder);
        }
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut service, 0);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut service, 0x0000_0008 | 0x0000_0200);
        service.spawn().map_err(trouble)
    }
}

fn send(door: &Door, mut line: TcpStream, request: &Value, wait: Duration) -> Result<(u16, Value), Refused> {
    let body = request.to_string();
    let head = format!(
        "POST /do?wait={} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        wait.as_millis(),
        door.port,
        door.key,
        body.len()
    );
    let mut told = vec![];
    let sent = line
        .write_all(head.as_bytes())
        .and_then(|()| line.write_all(body.as_bytes()));
    // Once a request was sent, only an answer says whether it was done (R5).
    let lost = || refused("result-not-known", "DNA stopped before it answered");
    sent.and_then(|()| line.read_to_end(&mut told)).map_err(|_| lost())?;
    let (status, body) = parts(&told).ok_or_else(lost)?;
    Ok((status, serde_json::from_slice(body).map_err(|_| lost())?))
}

/// The status and the body of an HTTP answer. `None` when it was cut short.
fn parts(told: &[u8]) -> Option<(u16, &[u8])> {
    let end = told.windows(4).position(|four| four == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&told[..end]).ok()?;
    let status = head.split(' ').nth(1)?.parse().ok()?;
    let length = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    })?;
    Some((status, told.get(end + 4..end + 4 + length)?))
}
