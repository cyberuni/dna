//! Asks the service of a store, and starts it when it is not running.

use super::{location, Door, LARGEST};
use crate::api::Failure;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, ErrorKind, Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// How long to try before saying that the service cannot be reached. The actor hears it within 20 seconds (R549), also
/// when the machine is so busy that this process itself is held up.
const PATIENCE: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct Client {
    store: PathBuf,
}

/// A refusal as the service told it: its cause and a message.
pub type Refused = Value;

fn refused(cause: &str, message: impl Into<String>) -> Refused {
    json!({ "cause": cause, "message": message.into() })
}

fn as_refused(failure: &Failure) -> Refused {
    serde_json::to_value(failure).unwrap_or_default()
}

enum Heard {
    Answer(u16, Value),
    /// The service did not take the request, so nothing was done, and it can be sent again.
    NotTaken,
}

impl Client {
    pub fn of(store: &Path) -> Result<Client, Refused> {
        let store = location::checked(store).map_err(|failure| as_refused(&failure))?;
        Ok(Client { store })
    }

    /// Sends one request. With `wait`, a request for changes waits that long for the next one.
    pub fn ask(&self, request: &Value, wait: Duration) -> Result<Value, Refused> {
        self.send(&format!("/do?wait={}", wait.as_millis()), request)
    }

    /// The door of the service, which is started when none runs. Programs in other languages come in through it.
    pub fn door(&self) -> Result<Door, Refused> {
        self.ask(&json!({ "do": "about" }), Duration::ZERO)?;
        Door::find(&self.store).ok_or_else(|| refused("not-reached", "the service stopped"))
    }

    /// An address that opens the dashboard once, within some minutes.
    pub fn address(&self) -> Result<String, Refused> {
        let told = self.send("/open", &json!({}))?;
        Ok(told["address"].as_str().unwrap_or_default().to_owned())
    }

    fn send(&self, path: &str, request: &Value) -> Result<Value, Refused> {
        let body = request.to_string();
        if body.len() > LARGEST {
            return Err(as_refused(&Failure::too_large(LARGEST)));
        }
        let until = Instant::now() + PATIENCE;
        let mut left = None;
        while Instant::now() < until {
            let (door, line) = self.connect(left.as_ref(), until)?;
            let is_older = door.is_older();
            let path = if is_older { "/leave" } else { path };
            let body = if is_older { "{}" } else { &body };
            match send(&door, line, path, body, until)? {
                Heard::Answer(200, told) if !is_older => return Ok(told),
                // The service of this store is gone or going, or another store got its port. It did nothing.
                Heard::Answer(200 | 401 | 503, _) => left = Some(door),
                Heard::Answer(_, refusal) => return Err(refusal),
                Heard::NotTaken => std::thread::sleep(Duration::from_millis(20)),
            }
        }
        Err(refused("not-reached", "the service does not take requests"))
    }

    /// The door of a service that answers, started now if there was none. `left` leads to one that is gone.
    fn connect(&self, left: Option<&Door>, until: Instant) -> Result<(Door, TcpStream), Refused> {
        let reach = || {
            let door = Door::find(&self.store).filter(|door| Some(door) != left)?;
            let line = TcpStream::connect((Ipv4Addr::LOCALHOST, door.port)).ok()?;
            Some((door, line))
        };
        let mut service: Option<Child> = None;
        let (mut next, mut pause) = (Instant::now(), Duration::from_millis(100));
        while Instant::now() < until {
            if let Some(reached) = reach() {
                return Ok(reached);
            }
            match service.as_mut().map(Child::try_wait) {
                Some(Ok(Some(status))) if status.success() => service = None,
                Some(Ok(Some(_))) => {
                    if let Some(why) = why_it_failed(service.take()) {
                        return Err(why);
                    }
                }
                Some(_) => {}
                // It leaves without complaint when another process still has the store. That one either puts up a
                // door, or is stopping, and then it is tried again.
                None if Instant::now() >= next => {
                    service = Some(self.start()?);
                    next = Instant::now() + pause;
                    pause = (pause * 2).min(Duration::from_secs(1));
                }
                None => {}
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(refused("not-reached", "the service did not start in time"))
    }

    fn start(&self) -> Result<Child, Refused> {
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

/// What a service said before it ended. One that was killed said nothing, and another can be started.
fn why_it_failed(service: Option<Child>) -> Option<Refused> {
    let mut said = String::new();
    if let Some(mut errors) = service.and_then(|service| service.stderr) {
        let _ = errors.read_to_string(&mut said);
    }
    let last = said.lines().last()?;
    Some(serde_json::from_str(last).unwrap_or_else(|_| refused("trouble", said.trim())))
}

/// Sends the head, and the body only once the service says that it takes the request. Until then, nothing was done.
fn send(door: &Door, mut line: TcpStream, path: &str, body: &str, until: Instant) -> Result<Heard, Refused> {
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nExpect: 100-continue\r\nConnection: close\r\n\r\n",
        door.port,
        door.key,
        body.len()
    );
    let patience = until
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(1));
    let Ok(back) = line.try_clone() else {
        return Ok(Heard::NotTaken);
    };
    let mut back = BufReader::new(back);
    let ready = line
        .set_read_timeout(Some(patience))
        .and_then(|()| line.write_all(head.as_bytes()));
    if ready.is_err() {
        return Ok(Heard::NotTaken);
    }
    let first = match head_of(&mut back) {
        Ok(Some(first)) => first,
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            return Err(refused("not-reached", "the service does not take requests"));
        }
        _ => return Ok(Heard::NotTaken),
    };
    // Once the body was sent, only an answer says whether the request was done (R5).
    let lost = || refused("result-not-known", "DNA stopped before it answered");
    let (status, length) = if first.0 == 100 {
        let sent = line
            .set_read_timeout(None)
            .and_then(|()| line.write_all(body.as_bytes()));
        sent.and_then(|()| head_of(&mut back))
            .map_err(|_| lost())?
            .ok_or_else(lost)?
    } else {
        first
    };
    let mut told = vec![0; length];
    back.read_exact(&mut told).map_err(|_| lost())?;
    Ok(Heard::Answer(
        status,
        serde_json::from_slice(&told).map_err(|_| lost())?,
    ))
}

/// The status and the length of the next HTTP answer. `None` when the line ended.
fn head_of(from: &mut impl BufRead) -> std::io::Result<Option<(u16, usize)>> {
    let (mut status, mut length) = (None, 0);
    loop {
        let mut row = String::new();
        if from.read_line(&mut row)? == 0 {
            return Ok(None);
        }
        let row = row.trim_end();
        if row.is_empty() {
            return Ok(status.map(|status| (status, length)));
        }
        if status.is_none() {
            status = row.split(' ').nth(1).and_then(|status| status.parse().ok());
        } else if let Some((name, value)) = row.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
    }
}
