//! Asks the service of a store, and starts it when it is not running.

use super::{elsewhere, location, place, refused, Door, Program, LARGEST};
use crate::api::{Failure, Request};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, ErrorKind, Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

/// How long to try before saying that the service cannot be reached. The actor hears it within 20 seconds (R549), also
/// when the machine is so busy that this process itself is held up.
const PATIENCE: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct Client {
    pub(super) store: PathBuf,
    /// The program that asks.
    program: Program,
    /// It only finds out what would be done, and changes nothing.
    trial: Option<Arc<Trial>>,
}

/// What is only tried, one after the other, until some moment.
pub struct Trial {
    until: Instant,
    reached: AtomicBool,
    lost: AtomicBool,
}

impl Trial {
    pub fn within(time: Duration) -> Arc<Trial> {
        Arc::new(Trial {
            until: Instant::now() + time,
            reached: AtomicBool::new(false),
            lost: AtomicBool::new(false),
        })
    }

    /// Whether the last one came to a request that would have changed the store, and would be done.
    pub fn take_reached(&self) -> bool {
        self.reached.swap(false, Ordering::Relaxed)
    }

    /// Whether the service did not answer in time. Then what was tried last tells nothing, and nothing more can be tried.
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}

/// A refusal as the service told it: its cause and a message.
pub type Refused = Value;

pub(super) fn as_refused(failure: &Failure) -> Refused {
    serde_json::to_value(failure).unwrap_or_default()
}

pub(super) enum Heard {
    Answer(u16, Value),
    /// The service did not take the request, so nothing was done, and it can be sent again.
    NotTaken,
}

impl Client {
    pub fn of(store: &Path) -> Result<Client, Refused> {
        let store = location::checked(store).map_err(|failure| as_refused(&failure))?;
        let program = Program::this();
        Ok(Client {
            store,
            program,
            trial: None,
        })
    }

    /// Asks for another program, such as the client for TypeScript.
    pub fn on_behalf_of(self, program: Program) -> Client {
        Client { program, ..self }
    }

    /// The same client, which records nothing. The first request that would change the store ends what is tried: it is told
    /// in `trial` when it would be done, as far as a look at the store can tell, and it is refused in either case.
    pub fn on_trial(self, trial: Arc<Trial>) -> Client {
        Client {
            trial: Some(trial),
            ..self
        }
    }

    /// Whether it only finds out what would be done.
    pub fn is_on_trial(&self) -> bool {
        self.trial.is_some()
    }

    fn try_out(&self, request: &Value, trial: &Trial) -> Result<(), Refused> {
        let read = Request::deserialize(request);
        if !read.is_ok_and(|read| read.changes_the_store()) {
            return Ok(());
        }
        // What the others capture was looked at by who asks.
        let can_tell = ["erase", "remove", "drop", "new-view", "change-view", "change-list"];
        if can_tell.iter().any(|one| request["do"] == *one) {
            let mut request = request.clone();
            request["only_tell"] = true.into();
            self.send("/do", &request)?;
        }
        trial.reached.store(true, Ordering::Relaxed);
        Err(refused("only-tried", "this was only tried, and changed nothing"))
    }

    /// Sends one request. With `wait`, a request for changes waits that long for the next one.
    pub fn ask(&self, request: &Value, wait: Duration) -> Result<Value, Refused> {
        if let Some(trial) = &self.trial {
            self.try_out(request, trial)?;
        }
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
        let until = Instant::now() + PATIENCE;
        let Some(trial) = &self.trial else {
            return self.send_until(path, request, until, None);
        };
        let told = self.send_until(path, request, until.min(trial.until), Some(trial.until));
        let is_lost = |refused: &Refused| {
            let causes = ["not-reached", "result-not-known", "trouble"];
            causes.iter().any(|cause| refused["cause"] == *cause)
        };
        if told.as_ref().is_err_and(is_lost) {
            trial.lost.store(true, Ordering::Relaxed);
        }
        told
    }

    /// With `answered`, the answer has to come by then too.
    fn send_until(
        &self,
        path: &str,
        request: &Value,
        until: Instant,
        answered: Option<Instant>,
    ) -> Result<Value, Refused> {
        let body = request.to_string();
        if body.len() > LARGEST {
            return Err(as_refused(&Failure::too_large(LARGEST)));
        }
        let mut left = None;
        while Instant::now() < until {
            let (door, line) = self.connect(left.as_ref(), until)?;
            if self.program.is_too_old_for(&door.program) {
                return Err(self.program_too_old());
            }
            if self.program.finds_too_old(&door.program) {
                left = self.replace(&door, line, until)?.then_some(door);
                continue;
            }
            match send(&door, line, path, &body, until, answered)? {
                Heard::Answer(200, told) => return Ok(told),
                // The service of this store is gone or going, or another store got its port. It did nothing.
                Heard::Answer(401 | 503, _) => left = Some(door),
                Heard::Answer(400, refusal) => return Err(lacking(request, &door, refusal, until)),
                // Its folder was renamed, and the service of an earlier DNA knows only the old name (D157).
                Heard::Answer(_, refusal)
                    if (refusal["cause"] == "store-gone" || refusal["cause"] == "store-moved")
                        && self.store.exists() =>
                {
                    left = elsewhere::leaves(&door, until).then_some(door);
                }
                Heard::Answer(_, refusal) => return Err(refusal),
                Heard::NotTaken => std::thread::sleep(Duration::from_millis(20)),
            }
        }
        Err(refused("not-reached", "the service does not take requests"))
    }

    /// Has a service that is too old make room for one of the current program. Tells whether it is gone or going.
    fn replace(&self, door: &Door, line: TcpStream, until: Instant) -> Result<bool, Refused> {
        let current = self.successor(Some(door), until)?;
        if self.program.finds_too_old(&current) {
            let (serves, version) = (&door.program.version, &current.version);
            let message = format!(
                "DNA is too old for the program that asks. DNA {serves} serves the store, and DNA {version} is the one \
                 on this machine. Update DNA with `dna update`"
            );
            return Err(refused("dna-too-old", message));
        }
        if self.program.is_too_old_for(&current) {
            return Err(self.program_too_old());
        }
        self.keeps_its_file()?;
        match send(door, line, "/leave", "{}", until, Some(until)) {
            Ok(Heard::Answer(200 | 401 | 503, _)) => Ok(true),
            Ok(Heard::Answer(_, refusal)) => Err(refusal),
            Ok(Heard::NotTaken) => {
                std::thread::sleep(Duration::from_millis(20));
                Ok(false)
            }
            // It stopped before it answered.
            Err(refusal) if refusal["cause"] == "result-not-known" => Ok(true),
            Err(refusal) => Err(refusal),
        }
    }

    /// Refused when the file of the store is gone. The service that has it open is then the last that holds the datums, and
    /// the next one would make an empty store.
    pub(super) fn keeps_its_file(&self) -> Result<(), Refused> {
        if self.store.try_exists().unwrap_or(true) {
            return Ok(());
        }
        let store = self.store.display();
        let message = format!("the file of the store at {store} is gone, so its service is not replaced");
        Err(refused("store-gone", message))
    }

    /// The current program, when it can serve the store in place of the service behind this door.
    pub(super) fn successor(&self, door: Option<&Door>, until: Instant) -> Result<Program, Refused> {
        let current = Program::current(until)?;
        // One from before the numbers does not tell which forms it reads.
        if door.is_some_and(|door| current.speaks != 0 && door.program.form > current.form) {
            let (store, version) = (self.store.display(), &current.version);
            let message = format!("a newer DNA wrote the store at {store}, and DNA {version} cannot read it");
            return Err(refused("newer-store", message));
        }
        Ok(current)
    }

    fn program_too_old(&self) -> Refused {
        let message = format!(
            "the program that asks is too old for the service of the store at {}. Start the program again, or update it",
            self.store.display()
        );
        refused("program-too-old", message)
    }

    /// The door of a service that answers, started now if there was none. `left` leads to one that is gone.
    pub(super) fn connect(&self, left: Option<&Door>, until: Instant) -> Result<(Door, TcpStream), Refused> {
        let mut seen = Seen::default();
        let reach = |seen: &mut Seen| {
            let door = Door::here(&self.store).filter(|door| Some(door) != left)?;
            match door.line(until) {
                Ok(line) => Some((door, line)),
                Err(error) => {
                    seen.silent = Some((door.process, error.to_string()));
                    None
                }
            }
        };
        let mut service: Option<Child> = None;
        let (mut next, mut pause) = (Instant::now(), Duration::from_millis(100));
        while Instant::now() < until {
            if let Some(reached) = reach(&mut seen) {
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
                    let started = self.start()?;
                    seen.started += 1;
                    seen.last = Some((started.id(), Instant::now()));
                    service = Some(started);
                    next = Instant::now() + pause;
                    pause = (pause * 2).min(Duration::from_secs(1));
                }
                None => {}
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let is_starting = service.is_some_and(|mut service| matches!(service.try_wait(), Ok(None)));
        let message = format!(
            "the service did not start in time: {}",
            seen.told(is_starting, elsewhere::owner_of(&self.store))
        );
        Err(refused("not-reached", message))
    }

    fn start(&self) -> Result<Child, Refused> {
        let trouble = |error: std::io::Error| refused("trouble", format!("the service cannot be started: {error}"));
        let mut service = Command::new(place()?);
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

/// What a client saw while it waited for a service, so that it can say what held it up.
#[derive(Default)]
struct Seen {
    /// How many it started. Each ends by itself when another process has the store.
    started: usize,
    /// The number of the last one, and when it was started.
    last: Option<(u32, Instant)>,
    /// The process whose door is there, and why it could not be reached.
    silent: Option<(u32, String)>,
}

impl Seen {
    /// `owner` is the process that has the store now, where the system tells it.
    fn told(&self, is_starting: bool, owner: Option<u32>) -> String {
        let mut told = vec![];
        match self.last {
            Some((process, since)) if is_starting => told.push(format!(
                "process {process}, which was started {:.1} seconds ago, is not ready",
                since.elapsed().as_secs_f32()
            )),
            Some(_) => told.push(format!(
                "each one started found the store taken (tries: {})",
                self.started
            )),
            None => told.push("none was started".into()),
        }
        let is_it = |owner: &u32| !is_starting || self.last.is_none_or(|(process, _)| process != *owner);
        if let Some(owner) = owner.filter(is_it) {
            told.push(format!("process {owner} has the store, and may be ending"));
        }
        if let Some((process, why)) = &self.silent {
            told.push(format!("process {process} took no request: {why}"));
        }
        told.join(". ")
    }
}

/// A refusal that names a part which the service did not understand. When this program does, the service lacks it.
fn lacking(request: &Value, door: &Door, refusal: Refused, until: Instant) -> Refused {
    if Request::deserialize(request).is_err() {
        return refusal;
    }
    let (version, why) = (&door.program.version, refusal["message"].as_str().unwrap_or_default());
    let mut message = format!("the service of this store, DNA {version}, does not have this: {why}");
    if Program::current(until).is_ok_and(|current| current.is_newer_than(&door.program)) {
        message += ". The DNA that is on the machine now is newer and may have it: after `dna service stop`, the next command \
                    starts it";
    }
    refused("not-understood", message)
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
/// With `answered`, the answer has to come by then too.
pub(super) fn send(
    door: &Door,
    mut line: TcpStream,
    path: &str,
    body: &str,
    until: Instant,
    answered: Option<Instant>,
) -> Result<Heard, Refused> {
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nExpect: 100-continue\r\nConnection: close\r\n\r\n",
        door.port,
        door.key,
        body.len()
    );
    let left = |until: Instant| {
        until
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(1))
    };
    let Ok(back) = line.try_clone() else {
        return Ok(Heard::NotTaken);
    };
    let mut back = BufReader::new(back);
    let ready = line
        .set_read_timeout(Some(left(until)))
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
            .set_read_timeout(answered.map(left))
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
