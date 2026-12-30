//! Installing and updating DNA: `.agents/spec/store/install`. Each test has a home of its own, with its own stores, and
//! a site of its own in place of GitHub. A later version is this program with another version written in it.
//! DNA is offered for Linux and macOS (D108), so these run on both. A stand-in for `uname` shows here what the install
//! command does on the other one, up to the first run of a program that is made for it.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    os::unix::{
        fs::{symlink, MetadataExt, PermissionsExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

const THIS: &str = env!("CARGO_PKG_VERSION");
/// The programs that the install and an update may need, as each system has them. No Rust, no Node, no git, and nothing
/// for an administrator.
const TOOLS: &[&str] = &[
    "sh", "curl", "uname", "readlink", "mkdir", "mktemp", "chmod", "rm", "rmdir",
];
#[cfg(target_os = "linux")]
const OWN_TOOLS: &[&str] = &[SUM, "flock"];
#[cfg(target_os = "macos")]
const OWN_TOOLS: &[&str] = &[SUM, "perl", "sysctl", "ps", "lsof"];
/// What tells the SHA-256 of a file here.
const SUM: &str = if cfg!(target_os = "macos") {
    "shasum"
} else {
    "sha256sum"
};
const FILE: &str = match (cfg!(target_os = "macos"), cfg!(target_arch = "aarch64")) {
    (false, false) => "dna-linux-x64",
    (false, true) => "dna-linux-arm64",
    (true, false) => "dna-macos-x64",
    (true, true) => "dna-macos-arm64",
};

/// A later version than this one, as long as it, so that it fits in its place.
fn later(by: u8) -> String {
    format!("{}{}", 5 + by, &THIS[1..])
}

/// Something that a test does to a home, and what it is called.
type Doing = (&'static str, fn(&Home));

/// This program, or one that differs from it in its version only.
fn program(version: &str) -> PathBuf {
    static MADE: OnceLock<Mutex<HashMap<String, PathBuf>>> = OnceLock::new();
    let mut made = MADE.get_or_init(Mutex::default).lock().unwrap();
    let make = || {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("install");
        fs::create_dir_all(&folder).unwrap();
        let (place, new) = (
            folder.join(version),
            folder.join(format!("{version}.{}", std::process::id())),
        );
        // Without what only a debugger needs, it is copied much faster.
        let own = env!("CARGO_BIN_EXE_dna");
        let is_stripped = Command::new("strip").arg("-o").arg(&new).arg(own).status();
        if !is_stripped.is_ok_and(|status| status.success()) {
            fs::copy(own, &new).unwrap();
        }
        let mut bytes = fs::read(&new).unwrap();
        let said = |version: &str| format!("this is DNA {version}").into_bytes();
        let (from, to) = (said(THIS), said(version));
        let found: Vec<usize> = (0..bytes.len() - from.len())
            .filter(|at| bytes[*at..].starts_with(&from))
            .collect();
        assert!(!found.is_empty(), "the version is in the program");
        for at in found {
            bytes[at..at + to.len()].copy_from_slice(&to);
        }
        fs::write(&new, bytes).unwrap();
        // macOS runs no program that was changed after it was signed.
        if cfg!(target_os = "macos") {
            let mut sign = Command::new("codesign");
            let is_signed = sign.args(["--force", "--sign", "-"]).arg(&new).status().unwrap();
            assert!(is_signed.success());
        }
        fs::rename(&new, &place).unwrap();
        place
    };
    made.entry(version.into()).or_insert_with(make).clone()
}

/// Where a program of this machine is.
fn real(tool: &str) -> PathBuf {
    let path = std::env::var_os("PATH").unwrap();
    std::env::split_paths(&path)
        .map(|folder| folder.join(tool))
        .find(|file| file.exists())
        .unwrap_or_else(|| panic!("these tests need {tool}"))
}

/// Writes a script. Another process does it, because a file that this one has open to write could not be run yet.
fn script(place: &Path, text: &str) {
    fs::create_dir_all(place.parent().unwrap()).unwrap();
    let mut write = Command::new("sh")
        .args(["-c", "cat > \"$0.new\" && chmod 755 \"$0.new\" && mv \"$0.new\" \"$0\""])
        .arg(place)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    write
        .stdin
        .take()
        .unwrap()
        .write_all(format!("#!/bin/sh\n{text}\n").as_bytes())
        .unwrap();
    assert!(write.wait().unwrap().success());
}

/// What the site gives for an address.
#[derive(Clone)]
enum Gives {
    File(PathBuf),
    Text(String),
    /// Half of the file, and then the line ends.
    Half(PathBuf),
}

#[derive(Default)]
struct Offered {
    newest: Option<String>,
    files: HashMap<String, Gives>,
    asked: Vec<String>,
    /// While this is set, nobody gets an answer.
    is_held: bool,
    /// The first of the requests gets no answer.
    is_first_held: bool,
}

/// Stands in for the releases on GitHub, and for the site that serves the install script.
struct Site {
    address: String,
    offered: Arc<(Mutex<Offered>, Condvar)>,
}

impl Site {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let offered: Arc<(Mutex<Offered>, Condvar)> = Arc::default();
        let site = Site {
            address,
            offered: offered.clone(),
        };
        site.put("/install.sh", Gives::File(install_script()));
        thread::spawn(move || {
            for line in listener.incoming() {
                let offered = offered.clone();
                thread::spawn(move || answer(line.unwrap(), &offered));
            }
        });
        site
    }

    /// A site that offers this program under a version.
    fn with(version: &str) -> Self {
        let site = Site::new();
        site.offer(version, &program(version));
        site
    }

    fn change(&self, change: impl FnOnce(&mut Offered)) {
        change(&mut self.offered.0.lock().unwrap());
        self.offered.1.notify_all();
    }

    fn put(&self, address: &str, gives: Gives) {
        self.change(|offered| drop(offered.files.insert(address.into(), gives)));
    }

    fn offer(&self, version: &str, program: &Path) {
        self.offer_as(FILE, version, program);
    }

    fn offer_as(&self, file: &str, version: &str, program: &Path) {
        let output = Command::new(SUM)
            .args(if SUM == "shasum" { &["-a", "256"][..] } else { &[] })
            .arg(program)
            .output()
            .unwrap();
        let sum = String::from_utf8(output.stdout).unwrap();
        let sum = sum.split(' ').next().unwrap();
        // The file for the other processor cannot run here, and its checksum is not that of this one.
        let sums = format!("{}  dna-linux-other\n{sum}  {file}\n", "0".repeat(64));
        self.put(&address(version, "SHA256SUMS"), Gives::Text(sums));
        self.put(&address(version, file), Gives::File(program.into()));
        self.change(|offered| offered.newest = Some(version.into()));
    }

    fn asked(&self) -> Vec<String> {
        self.offered.0.lock().unwrap().asked.clone()
    }

    fn forget_asked(&self) {
        self.change(|offered| offered.asked.clear());
    }

    fn hold(&self, is_held: bool) {
        self.change(|offered| offered.is_held = is_held);
    }

    fn wait_until_asked(&self, times: usize) {
        until("the site is asked", || self.asked().len() >= times);
    }
}

fn address(version: &str, file: &str) -> String {
    format!("/download/v{version}/{file}")
}

fn install_script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/web/public/install.sh")
}

fn answer(mut line: TcpStream, offered: &(Mutex<Offered>, Condvar)) {
    let mut rows = BufReader::new(line.try_clone().unwrap()).lines().map_while(Result::ok);
    let Some(first) = rows.next() else { return };
    while rows.next().is_some_and(|row| !row.is_empty()) {}
    let mut parts = first.split(' ');
    let (is_head, address) = (parts.next() == Some("HEAD"), parts.next().unwrap());
    let mut known = offered.0.lock().unwrap();
    known.asked.push(address.into());
    let is_first = known.asked.len() == 1;
    let is_held = |known: &mut Offered| known.is_held || (is_first && known.is_first_held);
    let known = offered.1.wait_while(known, is_held).unwrap();
    let (newest, gives) = (known.newest.clone(), known.files.get(address).cloned());
    drop(known);
    let mut say = |status: &str, length: usize, more: &str, body: &[u8]| {
        let head = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n{more}Connection: close\r\n\r\n");
        let _ = line.write_all(head.as_bytes());
        if !is_head {
            let _ = line.write_all(body);
        }
    };
    match (address, newest, gives) {
        // As GitHub does: to the newest release, or to the list when there is none.
        ("/latest", Some(newest), _) => say("302 Found", 0, &format!("Location: /tag/v{newest}\r\n"), b""),
        ("/latest", None, _) => say("302 Found", 0, "Location: /\r\n", b""),
        ("/", ..) => say("200 OK", 0, "", b""),
        (tag, ..) if tag.starts_with("/tag/") => say("200 OK", 0, "", b""),
        (_, _, Some(Gives::Text(text))) => say("200 OK", text.len(), "", text.as_bytes()),
        (_, _, Some(Gives::File(file))) => {
            let bytes = fs::read(file).unwrap();
            say("200 OK", bytes.len(), "", &bytes);
        }
        (_, _, Some(Gives::Half(file))) => {
            let bytes = fs::read(file).unwrap();
            say("200 OK", bytes.len(), "", &bytes[..bytes.len() / 2]);
        }
        _ => say("404 Not Found", 0, "", b""),
    }
}

fn until(what: &str, is_so: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(30);
    while !is_so() {
        assert!(Instant::now() < end, "never: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

/// The home of a person, the programs they can use, and their stores.
/// Whether a command needs a view and names none.
fn needs_a_view(typed: &[&str]) -> bool {
    let of_view = ["datum", "fact", "alias", "set", "thread", "inbox"];
    typed.first().is_some_and(|first| of_view.contains(first))
        && !typed.iter().any(|one| ["--view", "--all"].contains(one))
}
struct Home(tempfile::TempDir);

impl Home {
    fn new() -> Self {
        let home = Home(tempfile::tempdir().unwrap());
        for folder in ["tools", "stores"] {
            fs::create_dir(home.at(folder)).unwrap();
        }
        for tool in TOOLS.iter().chain(OWN_TOOLS) {
            home.also(tool);
        }
        home
    }

    /// Lets the person use a program of this machine.
    fn also(&self, tool: &str) {
        let place = self.at("tools").join(tool);
        if ["perl", "shasum"].contains(&tool) {
            // On macOS these look at the name that they were started by.
            script(&place, &format!("exec '{}' \"$@\"", real(tool).display()));
        } else {
            symlink(real(tool), place).unwrap();
        }
    }

    fn without(&self, tool: &str) {
        fs::remove_file(self.at("tools").join(tool)).unwrap();
    }

    /// With this version installed, by the install command.
    fn with(site: &Site) -> Self {
        let home = Home::new();
        let output = home.install(site);
        assert!(output.status.success(), "{output:?}");
        site.forget_asked();
        home
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(name)
    }

    fn link(&self) -> PathBuf {
        self.at(".local/bin/dna")
    }

    fn version(&self, version: &str) -> PathBuf {
        self.at(".local/share/dna/versions").join(version).join("dna")
    }

    fn versions(&self) -> BTreeSet<String> {
        let all = fs::read_dir(self.at(".local/share/dna/versions")).unwrap();
        let names = all.map(|one| one.unwrap().file_name().into_string().unwrap());
        names.filter(|name| name != ".lock").collect()
    }

    /// Puts a script before a tool of the same name. `real` in it stands for that tool.
    fn replace(&self, tool: &str, does: &str) {
        script(
            &self.at("before").join(tool),
            &format!("real={}\n{does}", real(tool).display()),
        );
    }

    fn replace_no_more(&self) {
        let _ = fs::remove_dir_all(self.at("before"));
    }

    fn command(&self, program: impl AsRef<Path>, site: &Site) -> Command {
        let mut command = Command::new(program.as_ref());
        command
            .env_clear()
            .env("HOME", self.at(""))
            .env(
                "PATH",
                format!("{}:{}", self.at("before").display(), self.at("tools").display()),
            )
            .env("DNA_RELEASES", &site.address)
            .current_dir(self.at(""))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// The install command, as a person types it.
    fn install_command(&self, site: &Site) -> Command {
        let mut command = self.command(self.at("tools/sh"), site);
        command.args(["-c", "curl -fsSL \"$DNA_RELEASES/install.sh\" | sh"]);
        command
    }

    fn install(&self, site: &Site) -> Output {
        self.install_command(site).output().unwrap()
    }

    fn update_command(&self, site: &Site) -> Command {
        let mut command = self.command(self.link(), site);
        command.args(["--format", "json", "update"]);
        command
    }

    fn update(&self, site: &Site) -> Output {
        self.update_command(site).output().unwrap()
    }

    /// An update that says that it did everything. Gives what it told.
    fn updated(&self, site: &Site) -> Value {
        let output = self.update(site);
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn store(&self, name: &str) -> PathBuf {
        self.at("stores").join(name)
    }

    /// Asks the installed DNA something of a store.
    fn ask(&self, store: &Path, typed: &[&str]) -> Result<Value, Value> {
        let mut command = Command::new(self.link());
        command
            .env("HOME", self.at(""))
            .env_remove("XDG_DATA_HOME")
            .env_remove("DNA_FORMAT");
        command.args(["--format", "json", "--store"]).arg(store).args(typed);
        if needs_a_view(typed) {
            command.env("DNA_VIEW", "chat");
        }
        let output = command.output().unwrap();
        let read = |bytes: &[u8]| serde_json::from_slice(bytes).unwrap_or_else(|_| panic!("{output:?}"));
        match output.status.success() {
            true => Ok(read(&output.stdout)),
            false => Err(read(&output.stderr)),
        }
    }

    /// A store with a service that runs. Gives its file and the process.
    fn serve(&self, name: &str) -> (PathBuf, u64) {
        let store = self.store(name);
        fs::create_dir_all(store.parent().unwrap()).unwrap();
        self.ask(&store, &["store", "show"]).unwrap();
        let process = process(&store);
        (store, process)
    }

    /// Everything in the home but the stores, in enough detail that a change shows.
    fn seen(&self) -> BTreeMap<PathBuf, String> {
        let mut seen = BTreeMap::new();
        look(&self.at(""), &mut seen);
        seen.retain(|file, _| {
            ["stores", "tools", "before", ".local/share/dna/services"]
                .iter()
                .all(|one| !file.starts_with(self.at(one)))
        });
        seen
    }

    /// What is at the place for DNA, and the versions, as `seen` gives it. `versions` names also what was made ready.
    fn installed(&self) -> BTreeMap<PathBuf, String> {
        let (mut seen, versions) = (self.seen(), self.at(".local/share/dna/versions"));
        let is_version = |rest: &Path| {
            !["", ".lock"].contains(&&*rest.to_string_lossy()) && !rest.to_string_lossy().starts_with(".incoming.")
        };
        seen.retain(|file, _| file.strip_prefix(&versions).is_ok_and(is_version) || *file == self.link());
        seen
    }

    fn runs(&self) -> Option<String> {
        let output = Command::new(self.link()).arg("--version").output().ok()?;
        let told = String::from_utf8(output.stdout).unwrap();
        output
            .status
            .success()
            .then(|| told.trim().trim_start_matches("dna ").into())
    }
}

fn look(folder: &Path, seen: &mut BTreeMap<PathBuf, String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let file = entry.unwrap().path();
        let about = fs::symlink_metadata(&file).unwrap();
        let what = if about.is_symlink() {
            format!("leads to {}", fs::read_link(&file).unwrap().display())
        } else if about.is_dir() {
            look(&file, seen);
            "a folder".into()
        } else {
            let mode = about.permissions().mode();
            format!(
                "{} {} {}.{} {mode:o}",
                about.ino(),
                about.len(),
                about.mtime(),
                about.mtime_nsec()
            )
        };
        seen.insert(file, what);
    }
}

/// What the system tells of every process, in these columns.
fn processes(columns: &[&str]) -> String {
    let mut ps = Command::new("ps");
    ps.args(["-A", "-w", "-w"]);
    for column in columns {
        ps.args(["-o", &format!("{column}=")]);
    }
    String::from_utf8_lossy(&ps.output().unwrap().stdout).into()
}

/// Ends the services that a test started: every process that was started with something in its home.
impl Drop for Home {
    fn drop(&mut self) {
        let home = self.at("").to_string_lossy().trim_end_matches('/').to_owned();
        for process in processes(&["pid", "args"]).lines().filter(|one| one.contains(&home)) {
            kill(process.split_whitespace().next().unwrap());
        }
    }
}

/// A group is given as its number with a minus. Without the `--`, the `kill` of Ubuntu 24.04 takes `-123` for `-1`, which
/// is every process of the user.
fn kill(process: &str) {
    let mut kill = Command::new("kill");
    let _ = kill.args(["-9", "--", process]).stderr(Stdio::null()).status();
}

fn beside(store: &Path, ending: &str) -> PathBuf {
    format!("{}{ending}", store.display()).into()
}

fn door(store: &Path) -> Value {
    serde_json::from_slice(&fs::read(beside(store, ".door")).unwrap()).unwrap()
}

fn process(store: &Path) -> u64 {
    door(store)["process"].as_u64().unwrap()
}

fn served_by(store: &Path) -> String {
    door(store)["version"].as_str().unwrap().into()
}

/// Has a service tell another version of itself, as one of another DNA would.
fn tell_version(store: &Path, version: &str) {
    let mut door = door(store);
    door["version"] = version.into();
    fs::write(beside(store, ".door"), door.to_string()).unwrap();
}

fn is_running(process: u64) -> bool {
    let told = Command::new("ps")
        .args(["-o", "stat=", "-p", &process.to_string()])
        .output()
        .unwrap();
    let state = String::from_utf8(told.stdout).unwrap();
    // One that ended and that nobody asked about is not running.
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr)
}

/// The last line that an update wrote for programs, which says what went wrong.
fn trouble(output: &Output) -> Value {
    assert!(!output.status.success(), "{output:?}");
    let said = String::from_utf8_lossy(&output.stderr);
    serde_json::from_str(said.lines().last().unwrap()).unwrap_or_else(|_| panic!("{said}"))
}

fn told(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"))
}

/// Runs a command in a group of its own, so that a script in it can end all of it with `kill -9 0`.
fn in_group(mut command: Command) -> Output {
    command.process_group(0).output().unwrap()
}

fn paths(stores: &[&PathBuf]) -> Value {
    let mut all: Vec<_> = stores.iter().map(|store| store.to_str().unwrap()).collect();
    all.sort_unstable();
    json!(all)
}

#[test]
fn one_command_installs_dna_and_says_how_to_use_it() {
    let (site, home) = (Site::with(&later(1)), Home::new());
    let settings = [".bashrc", ".profile", ".zshrc", ".bash_profile"].map(|name| home.at(name));
    for file in &settings {
        fs::write(file, "mine\n").unwrap();
    }
    let before = home.seen();
    // The folder of DNA is not on PATH.
    let output = home.install_command(&site).env("SHELL", "/bin/zsh").output().unwrap();
    assert!(output.status.success(), "R839: {output:?}");
    let told = said(&output);
    let folder = home.at(".local/bin").display().to_string();
    assert!(told.contains(&later(1)), "R839: the newest: {told}");
    assert!(
        told.contains(&format!("export PATH=\"{folder}:$PATH\"")) && told.contains("~/.zshrc"),
        "R848: {told}"
    );
    assert_eq!(home.runs(), Some(later(1)), "R839");
    let store = home.store("a.dna");
    assert!(
        home.ask(&store, &["store", "show"]).unwrap()["store"].is_string(),
        "R839"
    );
    // The advice works.
    let line = told.lines().find(|line| line.contains("export PATH")).unwrap().trim();
    let mut advised = home.command(home.at("tools/sh"), &site);
    let output = advised
        .args(["-c", &format!("{line}\ndna --version")])
        .output()
        .unwrap();
    assert_eq!(said(&output), format!("dna {}\n", later(1)), "R848");

    // Nothing but what belongs to DNA is there after it.
    let mut after = home.seen();
    after.retain(|file, _| !file.starts_with(home.at(".local")));
    assert_eq!(after, before, "R871");
    for file in &settings {
        assert_eq!(fs::read_to_string(file).unwrap(), "mine\n", "R871");
    }
    assert!(!home.at(".local/bin/.dna.new").exists());
    assert_eq!(home.versions(), [later(1)].into(), "R847");
}

#[test]
fn the_advice_depends_on_where_the_name_leads() {
    let site = Site::with(&later(1));
    let path = |home: &Home, folders: &[&str]| {
        let all: Vec<_> = folders.iter().map(|one| home.at(one).display().to_string()).collect();
        all.join(":")
    };
    let home = Home::new();
    let mut install = home.install_command(&site);
    install.env("PATH", path(&home, &[".local/bin", "tools"]));
    let told = said(&install.output().unwrap());
    assert!(
        told.contains("Use it as `dna`") && !told.contains("PATH"),
        "R870: {told}"
    );
    assert_eq!(home.runs(), Some(later(1)));

    // Another one comes first, and one that comes later does not matter.
    for (folders, is_first) in [
        (["other", ".local/bin", "tools"], true),
        ([".local/bin", "other", "tools"], false),
    ] {
        let home = Home::new();
        script(&home.at("other/dna"), "echo another");
        let mut install = home.install_command(&site);
        let told = said(&install.env("PATH", path(&home, &folders)).output().unwrap());
        assert_eq!(home.runs(), Some(later(1)), "R849: {told}");
        assert_eq!(
            told.contains(home.at("other/dna").to_str().unwrap()),
            is_first,
            "R849: {told}"
        );
        assert_eq!(told.contains("export PATH="), is_first, "R849: {told}");
        assert_eq!(told.contains("Use it as `dna`"), !is_first, "R870: {told}");
        if is_first {
            let line = told.lines().find(|line| line.contains("export PATH")).unwrap().trim();
            let mut advised = home.command(home.at("tools/sh"), &site);
            advised.env("PATH", path(&home, &folders));
            let output = advised
                .args(["-c", &format!("{line}\ndna --version")])
                .output()
                .unwrap();
            assert_eq!(said(&output), format!("dna {}\n", later(1)), "R849: the advice works");
        }
    }
}

#[test]
fn a_system_that_is_not_supported_is_refused() {
    let site = Site::with(&later(1));
    let system = |home: &Home, name: &str, processor: &str, kernel: &str| {
        let does = format!("case $1 in -s) echo {name} ;; -m) echo {processor} ;; -r) echo {kernel} ;; esac");
        home.replace("uname", &does);
    };
    for (name, processor, kernel) in [
        ("Darwin", "i386", "10.8.0"),
        ("Darwin", "arm64", "23.6.0"),
        ("Darwin", "x86_64", "9.8.0"),
        ("Linux", "armv7l", "6.1.0"),
        ("Linux", "riscv64", "6.1.0"),
        ("FreeBSD", "x86_64", "14.0"),
        ("Linux", "x86_64", "4.4.0-19041-Microsoft"),
    ] {
        let home = Home::new();
        system(&home, name, processor, kernel);
        script(&home.at("before/sw_vers"), "echo 14.6.1");
        let before = home.seen();
        let output = home.install(&site);
        let told = said(&output);
        assert!(!output.status.success(), "R841: {name} {processor}");
        for named in ["Linux", "macOS 15", "x64", "arm64", "WSL2"] {
            assert!(told.contains(named), "R841: {told}");
        }
        assert_eq!(told.contains("macOS 14.6.1"), name == "Darwin", "R841: {told}");
        assert_eq!(home.seen(), before, "R841: {name} {processor}");
    }
    assert!(site.asked().iter().all(|asked| asked == "/install.sh"), "R841");
    // One file for each processor, whatever else the system has, such as its C library (R840).
    let wsl = "6.6.87.2-microsoft-standard-WSL2";
    for (name, processor, kernel, is_apple, file) in [
        ("Linux", "x86_64", wsl, "", "dna-linux-x64"),
        ("Linux", "aarch64", "6.1.0", "", "dna-linux-arm64"),
        ("Darwin", "arm64", "25.0.0", "1", "dna-macos-arm64"),
        ("Darwin", "x86_64", "24.0.0", "0", "dna-macos-x64"),
        // An Intel Mac may not know the question at all.
        ("Darwin", "x86_64", "24.6.0", "", "dna-macos-x64"),
        // A shell for the other processor on an Apple one.
        ("Darwin", "x86_64", "25.0.0", "1", "dna-macos-arm64"),
    ] {
        let home = Home::new();
        system(&home, name, processor, kernel);
        let answers = format!("[ \"$*\" = '-n hw.optional.arm64' ] && [ -n '{is_apple}' ] && echo '{is_apple}'");
        script(&home.at("before/sysctl"), &answers);
        // The program for that system cannot run here, so this one stands in for it.
        site.offer_as(file, &later(1), &program(&later(1)));
        site.forget_asked();
        let output = home.install(&site);
        assert!(output.status.success(), "R839: {name} {processor}: {output:?}");
        assert!(
            site.asked().contains(&address(&later(1), file)),
            "R839, R840: {name} {processor} {is_apple}"
        );
        assert_eq!(home.runs(), Some(later(1)), "R839");
    }
}

#[test]
fn a_dna_that_came_another_way_is_not_replaced() {
    let site = Site::with(&later(1));
    let put: [Doing; 4] = [
        ("a program", |home| fs::write(home.link(), "mine").unwrap()),
        ("a link", |home| symlink("/somewhere/else/dna", home.link()).unwrap()),
        ("a folder", |home| fs::create_dir(home.link()).unwrap()),
        ("a program that runs", |home| script(&home.link(), "echo 'dna 0.1.0'")),
    ];
    for (what, put) in put {
        let home = Home::new();
        fs::create_dir_all(home.at(".local/bin")).unwrap();
        put(&home);
        let before = home.seen();
        let output = home.install(&site);
        let told = said(&output);
        assert!(!output.status.success(), "R842: {what}");
        assert!(told.contains(home.link().to_str().unwrap()), "R842: {what}: {told}");
        assert_eq!(home.seen(), before, "R842: {what}");
    }
}

#[test]
fn an_installed_dna_that_works_is_left_as_it_is() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let (store, service) = home.serve("a.dna");
    site.offer(&later(1), &program(&later(1)));
    let before = home.seen();
    let check = |output: &Output, update: &str| {
        let told = said(output);
        assert!(output.status.success(), "R843: {told}");
        assert!(
            told.contains(THIS) && told.contains(&format!(": {update}\n")),
            "R843: {told}"
        );
        assert_eq!(home.seen(), before, "R843");
        assert_eq!(process(&store), service, "R843");
    };
    let full = format!("{} update", home.link().display());
    check(&home.install(&site), &full);
    let path = format!("{}:{}", home.at(".local/bin").display(), home.at("tools").display());
    check(
        &home.install_command(&site).env("PATH", path).output().unwrap(),
        "dna update",
    );
    assert!(site.asked().iter().all(|asked| asked == "/install.sh"), "R843");
}

#[test]
fn an_installed_dna_that_does_not_work_is_put_right() {
    let breaks: [Doing; 3] = [
        ("its file is gone", |home| fs::remove_file(home.version(THIS)).unwrap()),
        ("all versions are gone", |home| {
            fs::remove_dir_all(home.at(".local/share/dna/versions")).unwrap();
        }),
        ("its file is damaged", |home| {
            fs::remove_file(home.version(THIS)).unwrap();
            fs::write(home.version(THIS), "x").unwrap();
        }),
    ];
    for (how, breaks) in breaks {
        // The newest is the version that is broken, or a later one.
        for version in [THIS.to_owned(), later(1)] {
            let site = Site::with(THIS);
            let home = Home::with(&site);
            let (store, service) = home.serve("a.dna");
            site.offer(&version, &program(&version));
            breaks(&home);
            assert_eq!(home.runs(), None);
            let output = home.install(&site);
            assert!(output.status.success(), "R844: {how}: {output:?}");
            assert_eq!(home.runs(), Some(version), "R844: {how}");
            assert_eq!(process(&store), service, "R844: {how}: no service is restarted");
            assert!(is_running(service), "R844: {how}");
        }
    }
}

/// A site that offers a version in a way that cannot be used, what a person is told of it, and what has to be changed
/// in the home. `ran` is made when the program runs.
type Fault = (&'static str, &'static [&'static str], fn(&Site, &Home, &Path));

fn spoil(site: &Site, ran: &Path) {
    // It has the right checksum nowhere, and tells on whoever runs it.
    let bad = ran.with_file_name("bad");
    script(&bad, &format!(": > '{}'", ran.display()));
    site.put(&address(&later(1), FILE), Gives::File(bad));
}

const FAULTS: &[Fault] = &[
    ("no version is offered", &["o version"], |site, _, _| {
        site.change(|offered| offered.newest = None);
    }),
    ("an address that is no version", &["o version"], |site, _, _| {
        site.change(|offered| offered.newest = Some("next".into()));
    }),
    ("the program is missing", &["404"], |site, _, _| {
        site.change(|offered| drop(offered.files.remove(&address(&later(1), FILE))));
    }),
    ("the checksums are missing", &["404"], |site, _, _| {
        site.change(|offered| drop(offered.files.remove(&address(&later(1), "SHA256SUMS"))));
    }),
    ("no checksum for this system", &["checksum"], |site, _, ran| {
        spoil(site, ran);
        site.put(
            &address(&later(1), "SHA256SUMS"),
            Gives::Text("00  dna-linux-other\n".into()),
        );
    }),
    ("half of it comes", &["cannot be got"], |site, _, _| {
        site.put(&address(&later(1), FILE), Gives::Half(program(&later(1))));
    }),
    ("another program", &["does not match the checksum"], |site, _, ran| {
        spoil(site, ran)
    }),
    ("nothing to check it with", &["sha256sum"], |site, home, ran| {
        spoil(site, ran);
        home.without(SUM);
    }),
    ("the check fails", &["cannot be checked"], |site, home, ran| {
        spoil(site, ran);
        home.replace(SUM, "exit 1");
    }),
    ("it does not run here", &["does not run"], |site, home, _| {
        fs::write(home.at("stores/alien"), b"\x7fELF for another machine").unwrap();
        site.offer(&later(1), &home.at("stores/alien"));
    }),
    ("it ends at once", &["does not run"], |site, home, _| {
        script(&home.at("stores/broken"), "exit 1");
        site.offer(&later(1), &home.at("stores/broken"));
    }),
    ("it is another version", &["says that it is"], |site, _, _| {
        site.offer(&later(1), &program(&later(2)));
    }),
];

#[test]
fn a_version_that_cannot_be_used_is_not_installed() {
    thread::scope(|scope| {
        for (what, named, spoils) in FAULTS {
            scope.spawn(move || {
                let site = Site::with(&later(1));
                let home = Home::new();
                let ran = home.at("stores/ran");
                spoils(&site, &home, &ran);
                let output = home.install(&site);
                let told = said(&output);
                assert!(!output.status.success(), "R846: {what}: {told}");
                assert!(named.iter().all(|named| told.contains(named)), "R846: {what}: {told}");
                assert_eq!(home.installed(), BTreeMap::new(), "R845, R846: {what}");
                assert!(!ran.exists(), "R845: {what}: it was run");
            });
        }
    });
    // What was there and does not work stays too.
    let site = Site::with(THIS);
    let home = Home::with(&site);
    fs::remove_file(home.version(THIS)).unwrap();
    let before = home.installed();
    site.change(|offered| offered.newest = None);
    assert!(!home.install(&site).status.success());
    assert_eq!(home.installed(), before, "R846");

    // Without a network.
    let mut gone = Site::with(&later(1));
    "http://127.0.0.1:1".clone_into(&mut gone.address);
    let home = Home::new();
    let mut install = home.command(home.at("tools/sh"), &gone);
    let output = install.arg(install_script()).output().unwrap();
    assert!(
        !output.status.success() && said(&output).contains("onnect"),
        "R846: {output:?}"
    );
    assert_eq!(home.installed(), BTreeMap::new(), "R846");

    // Where it cannot be written.
    for closed in [".local/share/dna", ".local/bin"] {
        let (site, home) = (Site::with(&later(1)), Home::new());
        fs::create_dir_all(home.at(closed)).unwrap();
        fs::set_permissions(home.at(closed), fs::Permissions::from_mode(0o555)).unwrap();
        let output = home.install(&site);
        assert!(!output.status.success(), "R846: {closed}");
        assert!(
            said(&output).contains(home.at(closed).to_str().unwrap()),
            "R846: {output:?}"
        );
        assert!(fs::symlink_metadata(home.link()).is_err(), "R846: {closed}");
    }
}

/// Where to end an install or an update: at which tool, and at which call of it.
const STEPS: &[(&str, usize)] = &[("curl", 1), ("curl", 2), ("curl", 3), (SUM, 1)];

impl Home {
    /// Has a tool end everything in its group, at the given call.
    fn stop_at(&self, tool: &str, call: usize) {
        let calls = self.at("before/calls");
        let does = format!(
            "echo >> '{0}'\nn=0\nwhile read -r _; do n=$((n + 1)); done < '{0}'\n\
             [ $n -ne {call} ] || {{ \"$real\" \"$@\"; kill -9 0; }}\nexec \"$real\" \"$@\"",
            calls.display()
        );
        self.replace(tool, &does);
    }

    /// A program that is this one, and ends everything in its group when it is asked for this.
    fn stops_when_asked(&self, typed: &str, version: &str) -> PathBuf {
        let place = self.at("stores/stops");
        let real = program(version).display().to_string();
        script(
            &place,
            &format!("[ \"$1\" != {typed} ] || kill -9 0\nexec '{real}' \"$@\""),
        );
        place
    }
}

#[test]
fn an_install_that_is_stopped_at_any_step_can_be_run_again() {
    let names = |home: &Home| -> BTreeSet<PathBuf> {
        let base = home.at("");
        home.seen()
            .into_keys()
            .map(|file| file.strip_prefix(&base).unwrap().into())
            .collect()
    };
    let whole = names(&Home::with(&Site::with(&later(1))));
    let again = |home: &Home, site: &Site, how: &str| {
        home.replace_no_more();
        let output = home.install(site);
        assert!(output.status.success(), "R847, R850: {how}: {output:?}");
        assert_eq!(home.runs(), Some(later(1)), "R847: {how}");
        assert_eq!(names(home), whole, "R847: {how}: as if it had not been stopped");
    };
    thread::scope(|scope| {
        for (tool, call) in STEPS {
            scope.spawn(move || {
                let (site, home) = (Site::with(&later(1)), Home::new());
                let mut install = home.command(home.at("tools/sh"), &site);
                install.arg(install_script());
                home.stop_at(tool, *call);
                assert!(!in_group(install).status.success());
                assert_eq!(home.installed(), BTreeMap::new(), "R847: {tool} {call}");
                again(&home, &site, tool);
            });
        }
        for typed in ["speaks", "install-this"] {
            scope.spawn(move || {
                let (site, home) = (Site::new(), Home::new());
                site.offer(&later(1), &home.stops_when_asked(typed, &later(1)));
                assert!(!in_group(home.install_command(&site)).status.success());
                assert_eq!(home.installed(), BTreeMap::new(), "R847: {typed}");
                site.offer(&later(1), &program(&later(1)));
                again(&home, &site, typed);
            });
        }
    });
    // And at moments that nobody chose.
    let took = {
        let (site, home, since) = (Site::with(&later(1)), Home::new(), Instant::now());
        home.install(&site);
        since.elapsed()
    };
    let (site, home) = (Site::with(&later(1)), Home::new());
    for at in 0..40 {
        let mut install = home.install_command(&site);
        let mut install = install
            .process_group(0)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        thread::sleep(took * at / 40);
        let group = install.id().to_string();
        kill(&format!("-{group}"));
        install.wait().unwrap();
        // The others in it end a moment later.
        until("all of it ended", || {
            let all = processes(&["pgid", "stat"]);
            !all.lines().any(|one| {
                let mut words = one.split_whitespace();
                words.next() == Some(&group) && words.next().is_some_and(|state| !state.starts_with('Z'))
            })
        });
        if fs::symlink_metadata(home.link()).is_ok() {
            assert_eq!(home.runs(), Some(later(1)), "R847: a whole one or none");
            fs::remove_file(home.link()).unwrap();
        }
    }
    again(&home, &site, "at any moment");
}

#[test]
fn a_script_that_was_cut_short_does_nothing() {
    let text = fs::read_to_string(install_script()).unwrap();
    let call = text.rfind("main \"$@\"").unwrap();
    let site = Site::with(&later(1));
    let ends: Vec<usize> = (0..call)
        .filter(|at| at % 53 == 0 || call - at < 30)
        .chain(call..call + 4)
        .collect();
    thread::scope(|scope| {
        for ends in ends.chunks(ends.len() / 8 + 1) {
            let (site, text) = (&site, &text);
            scope.spawn(move || {
                let home = Home::new();
                let before = home.seen();
                for end in ends.iter().filter(|end| text.is_char_boundary(**end)) {
                    let mut sh = home
                        .command(home.at("tools/sh"), site)
                        .stdin(Stdio::piped())
                        .spawn()
                        .unwrap();
                    let _ = sh.stdin.take().unwrap().write_all(&text.as_bytes()[..*end]);
                    sh.wait().unwrap();
                    assert_eq!(home.seen(), before, "R847: cut at {end}");
                }
            });
        }
    });
    assert!(site.asked().is_empty(), "R847");
}

/// Runs commands at the same moment, and lets the one that is first go on once every other one ended.
fn all_at_once(site: &Site, commands: Vec<Command>) -> Vec<Output> {
    let many = commands.len();
    site.hold(true);
    let mut running: Vec<Child> = commands.into_iter().map(|mut one| one.spawn().unwrap()).collect();
    let ended = |running: &mut Vec<Child>| running.iter_mut().filter_map(|one| one.try_wait().unwrap()).count();
    let end = Instant::now() + Duration::from_secs(30);
    while ended(&mut running) < many - 1 && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(ended(&mut running), many - 1, "R850: every other one ends at once");
    site.hold(false);
    running.into_iter().map(|one| one.wait_with_output().unwrap()).collect()
}

fn one_did_it(outputs: &[Output]) {
    let (done, refused): (Vec<_>, Vec<_>) = outputs.iter().partition(|output| output.status.success());
    assert_eq!(done.len(), 1, "R850: {outputs:?}");
    for output in refused {
        assert!(
            said(output).contains("is running. Nothing was changed"),
            "R850: {output:?}"
        );
    }
}

#[test]
fn of_installs_and_updates_at_once_one_goes_on() {
    let site = Site::with(THIS);
    let home = Home::new();
    let from_file = || {
        let mut install = home.command(home.at("tools/sh"), &site);
        install.arg(install_script());
        install
    };
    one_did_it(&all_at_once(&site, (0..6).map(|_| from_file()).collect()));
    assert_eq!(home.runs(), Some(THIS.into()), "R850");

    let (store, _) = home.serve("a.dna");
    site.offer(&later(1), &program(&later(1)));
    one_did_it(&all_at_once(
        &site,
        (0..4).map(|_| home.update_command(&site)).collect(),
    ));
    assert_eq!((home.runs(), served_by(&store)), (Some(later(1)), later(1)), "R850");

    // An install that comes while an update runs is told so too, though DNA works.
    site.offer(&later(2), &program(&later(2)));
    site.forget_asked();
    site.hold(true);
    let first = home.update_command(&site).spawn().unwrap();
    // It asks only once it holds the lock.
    site.wait_until_asked(1);
    let before = home.seen();
    for mut other in [home.update_command(&site), from_file()] {
        let output = other.output().unwrap();
        assert!(!output.status.success(), "R850: {output:?}");
        assert!(
            said(&output).contains("is running. Nothing was changed"),
            "R850: {output:?}"
        );
        assert_eq!(home.seen(), before, "R850");
    }
    site.hold(false);
    assert!(first.wait_with_output().unwrap().status.success(), "R850");
    assert_eq!((home.runs(), served_by(&store)), (Some(later(2)), later(2)), "R850");
}

#[test]
fn one_that_was_killed_holds_back_no_later_one() {
    // Only the install or the update itself is killed, and the curl that it started goes on.
    let site = Site::with(THIS);
    let home = Home::new();
    let mut install = home.command(home.at("tools/sh"), &site);
    install.arg(install_script());
    let kill_when_asked = |mut command: Command| {
        site.forget_asked();
        site.change(|offered| offered.is_first_held = true);
        let mut running = command.spawn().unwrap();
        site.wait_until_asked(1);
        running.kill().unwrap();
        running.wait().unwrap();
    };
    kill_when_asked(install);
    let output = home.command(home.at("tools/sh"), &site).arg(install_script()).output();
    let output = output.unwrap();
    assert!(output.status.success(), "R850: {output:?}");
    assert_eq!(home.runs(), Some(THIS.into()), "R850");
    site.change(|offered| offered.is_first_held = false);

    site.offer(&later(1), &program(&later(1)));
    kill_when_asked(home.update_command(&site));
    assert_eq!(home.updated(&site)["version"], later(1).as_str(), "R850");
    site.change(|offered| offered.is_first_held = false);
}

/// Linux has flock, and macOS has perl. Where both are missing, the program takes the lock itself, once it is here.
#[test]
fn an_install_holds_the_lock_with_what_the_system_has() {
    let site = Site::with(&later(1));
    for tool in ["perl", "flock"] {
        if tool == "flock" && cfg!(target_os = "macos") {
            continue;
        }
        let home = Home::new();
        home.without(if cfg!(target_os = "macos") { "perl" } else { "flock" });
        home.also(tool);
        let from_file = || {
            let mut install = home.command(home.at("tools/sh"), &site);
            install.arg(install_script());
            install
        };
        one_did_it(&all_at_once(&site, (0..4).map(|_| from_file()).collect()));
        assert_eq!(home.runs(), Some(later(1)), "R850: {tool}");
    }
    let home = Home::new();
    home.without(if cfg!(target_os = "macos") { "perl" } else { "flock" });
    assert!(home.install(&site).status.success(), "R839");
    assert_eq!(home.runs(), Some(later(1)));
    fs::remove_file(home.link()).unwrap();
    let held = fs::File::open(home.at(".local/share/dna/versions/.lock")).unwrap();
    held.lock().unwrap();
    let output = home.install(&site);
    assert!(
        said(&output).contains("is running. Nothing was changed"),
        "R850: {output:?}"
    );
    assert_eq!(home.runs(), None, "R850");
}

/// Beside the usual store, a person can give a store any name.
#[test]
fn no_store_keeps_an_install_or_an_update_away() {
    let (site, home) = (Site::with(THIS), Home::new());
    assert!(home.install(&site).status.success());
    let stores = ["install", "update", "versions.dna"].map(|name| home.at(".local/share/dna").join(name));
    for store in &stores {
        home.ask(store, &["store", "show"]).unwrap();
    }
    fs::remove_file(home.link()).unwrap();
    let output = home.install(&site);
    assert!(output.status.success(), "R839, R850: {output:?}");
    site.offer(&later(1), &program(&later(1)));
    let told = home.updated(&site);
    assert_eq!(told["restarted"], paths(&stores.each_ref()), "R850, R851");
}

/// A copy can be put at the place of a store at any time, and it can have gone on by itself before.
#[test]
fn an_update_mixes_no_earlier_store_into_a_copy() {
    let (site, home, [a, b]) = installed_with_services(["a.dna", "b.dna"]);
    let me = home.ask(&a, &["view", "add", "chat", "--by", "me"]).unwrap()["by"].clone();
    let me = me.as_str().unwrap();
    let copies = ["used", "new"].map(|name| {
        let copy = home.store(name);
        home.ask(&a, &["store", "copy", copy.to_str().unwrap(), "--by", me])
            .unwrap();
        copy
    });
    let new_view = home.ask(&b, &["view", "add", "chat", "--by", "earlier"]).unwrap();
    for at in 0..20 {
        let text = format!("{at} {}", "x".repeat(2000));
        home.ask(&copies[0], &["datum", "add", &text, "--by", me]).unwrap();
        home.ask(&a, &["datum", "add", &text, "--by", me]).unwrap();
        home.ask(&b, &["datum", "add", &text, "--by", new_view["by"].as_str().unwrap()])
            .unwrap();
    }
    let held = home.ask(&copies[0], &["request", r#"{"do":"changes"}"#]).unwrap();
    home.ask(&copies[0], &["service", "stop"]).unwrap();
    for (copy, store) in copies.iter().zip([&a, &b]) {
        assert!(fs::metadata(beside(store, "-wal")).unwrap().len() > 0);
        fs::rename(copy, store).unwrap();
    }
    site.offer(&later(1), &program(&later(1)));
    let told = home.updated(&site);
    assert_eq!(told["restarted"], paths(&[&a, &b]), "R851");
    assert_eq!(
        home.ask(&a, &["request", r#"{"do":"changes"}"#]).unwrap(),
        held,
        "R851, copy#R724"
    );
    let other = home.ask(&b, &["request", r#"{"do":"changes"}"#]).unwrap().to_string();
    assert!(other.contains("chat") && !other.contains("earlier"), "R851, copy#R722");
}

/// What macOS has in place of sha256sum also finds a program that is not the one that was published.
#[test]
fn a_program_is_checked_with_what_the_system_has() {
    let site = Site::with(THIS);
    let home = Home::new();
    if SUM != "shasum" {
        home.without(SUM);
        home.also("shasum");
    }
    let output = home.install(&site);
    assert!(output.status.success(), "R839: {output:?}");
    site.offer(&later(1), &program(&later(1)));
    let whole = Gives::File(program(&later(1)));
    site.put(&address(&later(1), FILE), Gives::File(program(&later(2))));
    let why = trouble(&home.update(&site));
    assert!(why["message"].to_string().contains("does not match"), "R845: {why}");
    assert_eq!(home.runs(), Some(THIS.into()), "R845");
    let other = Home::new();
    if SUM != "shasum" {
        other.without(SUM);
        other.also("shasum");
    }
    let output = other.install(&site);
    assert!(said(&output).contains("does not match"), "R845: {output:?}");
    assert_eq!(other.installed(), BTreeMap::new(), "R845");
    site.put(&address(&later(1), FILE), whole);
    assert_eq!(home.updated(&site)["version"], later(1).as_str());
}

#[test]
fn an_update_restarts_every_older_service_from_the_new_version() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let stores = ["a.dna", "deep/er/b.dna", "ü c.dna"].map(|name| home.serve(name));
    site.offer(&later(1), &program(&later(1)));
    let output = home.update(&site);
    assert!(output.status.success(), "R851: {output:?}");
    let told = told(&output);
    assert_eq!(
        (&told["before"], &told["version"], &told["went_back"]),
        (&json!(THIS), &json!(later(1)), &json!(false)),
        "R851"
    );
    let [a, b, c] = stores.each_ref().map(|(store, _)| store);
    let mut restarted = told["restarted"].as_array().unwrap().clone();
    restarted.sort_unstable_by_key(ToString::to_string);
    let mut expected = paths(&[a, b, c]).as_array().unwrap().clone();
    expected.sort_unstable_by_key(ToString::to_string);
    assert_eq!(restarted, expected, "R851");
    assert_eq!(told["not_restarted"], json!([]), "R851");
    assert_eq!(home.runs(), Some(later(1)), "R851");
    for (store, before) in &stores {
        assert!(!is_running(*before), "R851");
        assert_eq!(served_by(store), later(1), "R851");
        #[cfg(target_os = "linux")]
        {
            let runs = fs::read_link(format!("/proc/{}/exe", process(store))).unwrap();
            assert_eq!(runs, home.version(&later(1)), "R851");
        }
        home.ask(store, &["store", "show"]).expect("R851");
    }
    assert_eq!(home.versions(), [THIS.to_owned(), later(1)].into(), "R861");
    for by in [2, 3] {
        site.offer(&later(by), &program(&later(by)));
        home.updated(&site);
        assert_eq!(home.versions(), [later(by - 1), later(by)].into(), "R861");
    }
    assert!(
        Command::new(home.version(&later(2)))
            .arg("--version")
            .status()
            .unwrap()
            .success(),
        "R861"
    );
}

#[test]
fn nobody_notices_an_update() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let (store, _) = home.serve("a.dna");
    let new_view = home.ask(&store, &["view", "add", "chat", "--by", "me"]).unwrap();
    let me = new_view["by"].as_str().unwrap();
    let is_done = AtomicBool::new(false);
    let confirmed: Vec<String> = thread::scope(|scope| {
        let writers: Vec<_> = (0..3)
            .map(|writer| {
                let (home, store, is_done) = (&home, &store, &is_done);
                scope.spawn(move || {
                    let mut confirmed = vec![];
                    while !is_done.load(Ordering::Relaxed) {
                        let text = format!("w{writer}.{}", confirmed.len());
                        home.ask(store, &["datum", "add", &text, "--by", me])
                            .expect("reach#R500");
                        confirmed.push(text);
                    }
                    confirmed
                })
            })
            .collect();
        let starter = scope.spawn(|| {
            let mut seen = BTreeSet::new();
            while !is_done.load(Ordering::Relaxed) {
                seen.insert(home.runs().expect("R854: a whole program at any moment"));
            }
            seen
        });
        for by in [1, 2] {
            site.offer(&later(by), &program(&later(by)));
            let output = home.update(&site);
            is_done.store(by == 2 || !output.status.success(), Ordering::Relaxed);
            assert!(output.status.success(), "{output:?}");
        }
        assert_eq!(
            starter.join().unwrap(),
            [THIS.to_owned(), later(1), later(2)].into(),
            "R854"
        );
        writers.into_iter().flat_map(|writer| writer.join().unwrap()).collect()
    });
    let changes = home.ask(&store, &["request", r#"{"do":"changes"}"#]).unwrap();
    let datums = changes["changes"].as_array().unwrap().iter();
    let held: Vec<_> = datums
        .flat_map(|one| one["datums"].as_array().unwrap())
        .map(|datum| &datum["content"])
        .collect();
    assert!(confirmed.len() > 5);
    for text in confirmed {
        assert_eq!(
            held.iter().filter(|one| **one == text.as_str()).count(),
            1,
            "reach#R500: {text}"
        );
    }
}

#[test]
fn an_update_that_fails_before_the_new_version_is_the_current_one_changes_nothing() {
    thread::scope(|scope| {
        for (what, named, spoils) in FAULTS {
            scope.spawn(move || {
                let site = Site::with(THIS);
                let home = Home::with(&site);
                let (store, service) = home.serve("a.dna");
                site.offer(&later(1), &program(&later(1)));
                let ran = home.at("stores/ran");
                spoils(&site, &home, &ran);
                let before = home.installed();
                let output = home.update(&site);
                let why = trouble(&output)["message"].as_str().unwrap().to_owned();
                assert!(named.iter().all(|named| why.contains(named)), "R852: {what}: {why}");
                assert_eq!(home.installed(), before, "R845, R852: {what}");
                assert!(!ran.exists(), "R845: {what}: it was run");
                assert_eq!(process(&store), service, "R852: {what}");
                assert!(is_running(service), "R852: {what}");
            });
        }
        scope.spawn(|| {
            let site = Site::with(THIS);
            let home = Home::with(&site);
            site.offer(&later(1), &program(&later(1)));
            let before = home.installed();
            // Where the versions are, and where the link is.
            for closed in [".local/share/dna/versions", ".local/bin"] {
                fs::set_permissions(home.at(closed), fs::Permissions::from_mode(0o555)).unwrap();
                let why = trouble(&home.update(&site))["message"].to_string();
                assert!(why.contains(home.at(closed).to_str().unwrap()), "R852: {why}");
                fs::set_permissions(home.at(closed), fs::Permissions::from_mode(0o755)).unwrap();
                let mut after = home.installed();
                after.retain(|file, _| !file.starts_with(home.at(".local/share/dna/versions").join(later(1))));
                assert_eq!(after, before, "R852: {closed}");
            }
            home.updated(&site);
            assert_eq!(home.runs(), Some(later(1)));
        });
    });
}

#[test]
fn an_update_that_is_stopped_before_the_new_version_is_the_current_one_changes_nothing() {
    let incoming = |home: &Home| home.versions().iter().any(|name| name.starts_with(".incoming"));
    let check = |site: &Site, home: &Home, is_newer_there: bool, how: &str| {
        // A previous version is there too, and an older service runs.
        let (store, service) = home.serve("a.dna");
        let before = home.installed();
        assert_eq!(home.versions().len(), 2);
        assert!(!in_group(home.update_command(site)).status.success());
        assert_eq!(home.installed(), before, "R852: {how}");
        assert_eq!((process(&store), is_running(service)), (service, true), "R852: {how}");
        // What it left is gone after the next one, whether that one finds a newer version or none.
        home.replace_no_more();
        if !is_newer_there {
            // It was stopped later still, with the new version whole and in its folder.
            fs::create_dir_all(home.version(&later(2)).parent().unwrap()).unwrap();
            fs::copy(program(&later(2)), home.version(&later(2))).unwrap();
            symlink(home.version(&later(2)), home.at(".local/bin/.dna.new")).unwrap();
        }
        let newest = if is_newer_there { later(2) } else { later(1) };
        site.offer(&newest, &program(&newest));
        let told = home.updated(site);
        assert_eq!(told["version"], newest.as_str(), "R853: {how}");
        assert_eq!(home.runs(), Some(newest.clone()), "R853: {how}");
        assert!(!incoming(home), "R853: {how}");
        assert!(
            fs::symlink_metadata(home.at(".local/bin/.dna.new")).is_err(),
            "R853: {how}"
        );
        let kept = if is_newer_there { later(1) } else { THIS.into() };
        assert_eq!(home.versions(), [kept, newest].into(), "R853, R861: {how}");
    };
    let ready = || {
        let site = Site::with(THIS);
        let home = Home::with(&site);
        site.offer(&later(1), &program(&later(1)));
        home.updated(&site);
        site.offer(&later(2), &program(&later(2)));
        (site, home)
    };
    thread::scope(|scope| {
        for is_newer_there in [true, false] {
            for (tool, call) in STEPS {
                scope.spawn(move || {
                    let (site, home) = ready();
                    home.stop_at(tool, *call);
                    check(&site, &home, is_newer_there, tool);
                });
            }
            scope.spawn(move || {
                let (site, home) = ready();
                site.offer(&later(2), &home.stops_when_asked("speaks", &later(2)));
                check(&site, &home, is_newer_there, "its first run");
            });
        }
    });
}

#[test]
fn an_update_that_is_stopped_later_is_finished_by_the_next() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let stores = ["a.dna", "b.dna"].map(|name| home.serve(name));
    site.offer(&later(1), &program(&later(1)));
    let mut update = home.update_command(&site).process_group(0).spawn().unwrap();
    until("the new version is the current one", || {
        fs::read_link(home.link()).unwrap() == home.version(&later(1))
    });
    kill(&format!("-{}", update.id()));
    update.wait().unwrap();
    assert_eq!(home.runs(), Some(later(1)), "R855");
    let [(first, _), (second, service)] = &stores;
    assert_eq!(served_by(second), THIS, "this test needs a service that is still older");
    // One had ended and was not started again.
    kill(&process(first).to_string());
    home.ask(first, &["store", "show"]).expect("R855");
    assert_eq!(served_by(first), later(1), "R855");
    let started = process(first);
    assert_eq!(process(second), *service);
    let told = home.updated(&site);
    assert_eq!(told["restarted"], paths(&[second]), "R855, R856");
    assert_eq!(served_by(second), later(1), "R855");
    assert_eq!(process(first), started, "R857");

    // At moments that nobody chose, a whole program is there and the next update ends well.
    for at in 0..12 {
        let by = 2 + at % 2;
        // It begins again from the version before.
        for (store, _) in &stores {
            tell_version(store, THIS);
        }
        site.offer(&later(by), &program(&later(by)));
        let mut update = home.update_command(&site).process_group(0).spawn().unwrap();
        thread::sleep(Duration::from_millis(60 * u64::from(at)));
        kill(&format!("-{}", update.id()));
        update.wait().unwrap();
        assert!(home.runs().is_some(), "R854, R855");
        for (store, _) in &stores {
            home.ask(store, &["store", "show"]).expect("R855");
        }
    }
    site.offer(&later(4), &program(&later(4)));
    home.updated(&site);
    for (store, _) in &stores {
        assert_eq!(served_by(store), later(4), "R855");
    }
}

#[test]
fn without_a_newer_version_only_older_services_are_restarted() {
    let site = Site::with(&later(1));
    let home = Home::with(&site);
    let [older, same, newer] = ["older.dna", "same.dna", "newer.dna"].map(|name| home.serve(name));
    for (offered, note) in [(later(1), "the same"), (THIS.to_owned(), "an older one")] {
        tell_version(&older.0, "0.0.1");
        tell_version(&newer.0, "99.0.0");
        site.offer(&offered, &program(&offered));
        let (before, service) = (home.installed(), process(&older.0));
        let output = home.update(&site);
        assert!(output.status.success(), "R856: {output:?}");
        assert!(said(&output).contains("The newest that is offered is"), "R856: {note}");
        let told = told(&output);
        assert_eq!(
            (&told["before"], &told["version"]),
            (&json!(later(1)), &json!(later(1))),
            "R856"
        );
        assert_eq!(told["newest"], offered.as_str(), "R856");
        assert_eq!(told["restarted"], paths(&[&older.0]), "R856: {note}");
        assert_eq!(home.installed(), before, "R856: {note}");
        assert!(!is_running(service), "R856: {note}");
        assert_eq!(served_by(&older.0), later(1), "R856");
        assert_eq!((process(&same.0), process(&newer.0)), (same.1, newer.1), "R857: {note}");
        assert!(is_running(same.1) && is_running(newer.1), "R857: {note}");
    }
    // Also when a version is installed.
    tell_version(&newer.0, "99.0.0");
    site.offer(&later(2), &program(&later(2)));
    home.updated(&site);
    assert_eq!((process(&newer.0), is_running(newer.1)), (newer.1, true), "R857");
}

#[test]
fn a_dna_that_was_not_installed_is_not_updated() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let (store, service) = home.serve("a.dna");
    site.offer(&later(1), &program(&later(1)));
    let before = home.installed();
    let update_from = |place: &str| {
        let place = home.at(place);
        fs::create_dir_all(place.parent().unwrap()).unwrap();
        assert!(Command::new("cp")
            .arg(program(THIS))
            .arg(&place)
            .status()
            .unwrap()
            .success());
        let output = home
            .command(&place, &site)
            .args(["--format", "json", "update"])
            .output()
            .unwrap();
        let why = trouble(&output)["message"].as_str().unwrap().to_owned();
        assert!(why.contains(place.to_str().unwrap()), "R858: {why}");
        assert_eq!(home.installed(), before, "R858");
        assert_eq!((process(&store), is_running(service)), (service, true), "R858");
        why
    };
    let why = update_from("stores/build/dna");
    assert!(why.contains("the way it came") && !why.contains("cargo"), "R858: {why}");
    fs::create_dir_all(home.at("stores/cargo")).unwrap();
    fs::write(home.at("stores/cargo/.crates.toml"), "").unwrap();
    let why = update_from("stores/cargo/bin/dna");
    assert!(why.contains("cargo install"), "R858: {why}");
    assert!(site.asked().is_empty(), "R858: it does not look for a version");
}

#[test]
fn without_a_network_nothing_is_changed() {
    let mut site = Site::with(THIS);
    let home = Home::with(&site);
    let (store, service) = home.serve("a.dna");
    tell_version(&store, "0.0.1");
    let before = home.installed();
    let check = |site: &Site| {
        let why = trouble(&home.update(site));
        assert_eq!(why["cause"], "newest-not-known", "R859: {why}");
        assert!(why["message"].to_string().contains("cannot be learned"), "R859: {why}");
        assert_eq!(home.installed(), before, "R859");
        assert_eq!((process(&store), is_running(service)), (service, true), "R859");
    };
    "http://127.0.0.1:1".clone_into(&mut site.address);
    check(&site);
    "http://no-such-machine.invalid".clone_into(&mut site.address);
    check(&site);
    home.without("curl");
    check(&site);
}

#[test]
fn dna_looks_for_a_version_only_when_it_is_asked_to() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    site.offer(&later(1), &program(&later(1)));
    // Whatever would go out goes through curl, and this one tells on it.
    let used = home.at("stores/used");
    home.replace("curl", &format!(": > '{}'\nexec \"$real\" \"$@\"", used.display()));
    let store = home.store("a.dna").display().to_string();
    let run = |typed: &[&str]| {
        let mut command = home.command(home.link(), &site);
        command.args(["--store", &store]).args(typed).output().unwrap()
    };
    for typed in [
        &["store", "show"][..],
        &["view", "add", "chat", "--by", "me"],
        &["request", r#"{"do":"changes"}"#],
        &["store", "check"],
        &["service"],
        &["service", "start"],
        &["gui", "--no-browser"],
        &["mcp"],
        &["speaks"],
        &["--version"],
        &["service", "stop"],
    ] {
        assert!(run(typed).status.success(), "{typed:?}");
    }
    assert!(!used.exists() && site.asked().is_empty(), "R860");
    home.updated(&site);
    assert!(used.exists() && !site.asked().is_empty(), "R860");
}

impl Home {
    /// Enough that a copy takes a moment.
    fn fill(&self, store: &Path, me: &str) {
        let datums: Vec<Value> = (0..20_000)
            .map(|at| json!({ "content": format!("{at} {}", "x".repeat(2000)) }))
            .collect();
        let request = json!({ "do": "capture", "by": me, "view": "chat", "datums": datums }).to_string();
        fs::write(self.store("request"), request).unwrap();
        let mut command = Command::new(self.link());
        command
            .env("HOME", self.at(""))
            .arg("--store")
            .arg(store)
            .args(["request", "-"]);
        command
            .stdin(fs::File::open(self.store("request")).unwrap())
            .stdout(Stdio::null());
        assert!(command.status().unwrap().success());
    }

    fn copy(&self, store: &Path, to: &Path, me: &str) -> Child {
        let mut command = Command::new(self.link());
        command
            .env("HOME", self.at(""))
            .arg("--store")
            .arg(store)
            .args(["store", "copy"])
            .arg(to)
            .args(["--by", me]);
        command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    }
}

#[test]
fn an_update_waits_for_a_copy() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let (store, _) = home.serve("a.dna");
    let me = home.ask(&store, &["view", "add", "chat", "--by", "me"]).unwrap()["by"]
        .as_str()
        .unwrap()
        .to_owned();
    home.fill(&store, &me);
    let (mut waited, mut ended) = (0, 0);
    // A copy can be done before the update or the person gets to it. So it goes on until enough were met, up to a limit.
    for at in 0..60 {
        if at >= 12 && waited > 2 && ended > 0 {
            break;
        }
        tell_version(&store, "0.0.1");
        let service = process(&store);
        let place = home.store(&format!("copy{at}.dna"));
        let copy = home.copy(&store, &place, &me);
        let is_begun = || {
            let name = format!("copy{at}.dna.copying-");
            let all = fs::read_dir(home.at("stores")).unwrap().flatten();
            place.exists()
                || all
                    .into_iter()
                    .any(|one| one.file_name().to_string_lossy().starts_with(&name))
        };
        until("the copy begins", is_begun);
        let mut update = home.update_command(&site).spawn().unwrap();
        let mut lines = BufReader::new(update.stderr.take().unwrap())
            .lines()
            .map_while(Result::ok);
        let is_waiting = lines
            .by_ref()
            .any(|line| line.contains("is making a copy") && line.contains(store.to_str().unwrap()));
        if is_waiting {
            home.ask(&store, &["store", "show"])
                .expect("R862: it goes on answering");
            if at % 3 == 2 {
                // A person who does not want to wait still ends the copy.
                let told = home.ask(&store, &["service", "stop", "--now"]).unwrap();
                ended += told["copies_ended"].as_array().unwrap().len();
            }
        }
        let output = update.wait_with_output().unwrap();
        assert!(output.status.success(), "R862: {output:?}");
        let copied = copy.wait_with_output().unwrap();
        if at % 3 != 2 {
            assert!(
                copied.status.success() && place.exists(),
                "R862: the copy is finished: {copied:?}"
            );
            waited += usize::from(is_waiting);
        }
        assert_ne!(process(&store), service, "R862: it is restarted then");
        assert_eq!(served_by(&store), THIS, "R862");
        let _ = fs::remove_file(place);
    }
    assert!(waited > 2, "R862: too few copies were waited for, {waited}");
    assert!(ended > 0, "R862: no copy was ended by a person");
}

/// A service of an older version that the test answers for.
struct StandIn {
    store: PathBuf,
    listener: TcpListener,
    lock: fs::File,
}

impl StandIn {
    fn new(home: &Home, name: &str) -> Self {
        let store = home.store(name);
        fs::write(&store, "").unwrap();
        let lock = fs::File::create(beside(&store, ".lock")).unwrap();
        lock.try_lock().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let door = json!({
            "port": listener.local_addr().unwrap().port(), "key": "k", "process": 999_999_999,
            "version": "0.0.1", "speaks": 1, "oldest_service": 1, "oldest_program": 1, "form": 3,
        });
        fs::write(beside(&store, ".door"), door.to_string()).unwrap();
        list(home, &store);
        StandIn { store, listener, lock }
    }

    /// Ends as a service does.
    fn end(self) {
        fs::remove_file(beside(&self.store, ".door")).unwrap();
    }

    /// Answers one request with this, and gives its address.
    fn answer(&self, status: &str) -> String {
        self.answer_after(status, || ())
    }

    /// Does something once a request came, and then answers it.
    fn answer_after(&self, status: &str, first: impl FnOnce()) -> String {
        self.listener.set_nonblocking(true).unwrap();
        let line = std::cell::OnceCell::new();
        until("a request comes", || {
            self.listener.accept().is_ok_and(|(taken, _)| line.set(taken).is_ok())
        });
        let line = line.into_inner().unwrap();
        line.set_nonblocking(false).unwrap();
        let mut back = BufReader::new(line);
        let (mut address, mut length) = (String::new(), 0);
        back.read_line(&mut address).unwrap();
        loop {
            let mut row = String::new();
            back.read_line(&mut row).unwrap();
            if let Some(value) = row.strip_prefix("Content-Length: ") {
                length = value.trim().parse().unwrap();
            }
            if row.trim().is_empty() {
                break;
            }
        }
        back.get_mut().write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
        back.read_exact(&mut vec![0; length]).unwrap();
        first();
        write!(back.get_mut(), "HTTP/1.1 {status}\r\nContent-Length: 2\r\n\r\n{{}}").unwrap();
        address.split(' ').nth(1).unwrap().into()
    }
}

/// Puts a store into the list of services, as a service that was killed leaves it there.
fn list(home: &Home, store: &Path) {
    let services = home.at(".local/share/dna/services");
    fs::create_dir_all(&services).unwrap();
    let name = store.file_name().unwrap().to_str().unwrap();
    fs::write(services.join(name), json!(store.as_os_str()).to_string()).unwrap();
}

/// A person restarts the service while an update waits for its copy. The update leaves the new one alone.
#[test]
fn an_update_restarts_no_service_that_a_person_restarted_meanwhile() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let service = StandIn::new(&home, "a.dna");
    let update = home.update_command(&site).spawn().unwrap();
    assert_eq!(service.answer("200 OK"), "/open");
    for _ in 0..5 {
        assert_eq!(service.answer("409 Conflict"), "/leave?after_copies=true", "R862");
    }
    fs::remove_file(beside(&service.store, ".door")).unwrap();
    drop(service.lock);
    home.ask(&service.store, &["service", "start"]).unwrap();
    let started = process(&service.store);
    let output = update.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        (process(&service.store), is_running(started)),
        (started, true),
        "R857, R862"
    );
}

impl Home {
    /// Offers a later version whose service does this. In it, `$2` is the store, and `real` this program as that
    /// version.
    fn offer_that(&self, site: &Site, serves: &str) {
        let version = later(1);
        let place = self.at("stores/later");
        let real = program(&version).display().to_string();
        let text =
            format!("real='{real}'\ncase \"$*\" in\n*' serve')\n{serves}\n;;\n*) exec \"$real\" \"$@\" ;;\nesac");
        script(&place, &text);
        site.offer(&version, &place);
    }
}

const FAILS: &str = "echo '{\"cause\":\"trouble\",\"message\":\"no way\"}' >&2; exit 1";

fn installed_with_services<const N: usize>(names: [&str; N]) -> (Site, Home, [PathBuf; N]) {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let stores = names.map(|name| home.serve(name).0);
    (site, home, stores)
}

fn is_back(home: &Home, output: &Output, stores: &[&PathBuf], id: &str) {
    let why = trouble(output);
    assert_eq!(why["cause"], "went-back", "{id}: {why}");
    assert_eq!(told(output)["went_back"], true, "{id}");
    assert_eq!(told(output)["version"], THIS, "{id}");
    assert_eq!(home.runs(), Some(THIS.into()), "{id}");
    assert_eq!(home.versions(), [THIS.to_owned()].into(), "R853, {id}");
    for store in stores {
        assert!(
            why["message"].as_str().unwrap().contains(store.to_str().unwrap()),
            "{id}: {why}"
        );
    }
}

#[test]
fn an_update_goes_back_when_no_service_starts_on_the_new_version() {
    let (site, home, [a, b]) = installed_with_services(["a.dna", "b.dna"]);
    home.offer_that(&site, FAILS);
    let output = home.update(&site);
    is_back(&home, &output, &[&a, &b], "R864");
    assert!(
        trouble(&output)["message"].as_str().unwrap().contains("no way"),
        "R864: the cause"
    );
    for store in [&a, &b] {
        assert_eq!(served_by(store), THIS, "R864");
        assert!(is_running(process(store)), "R864");
        home.ask(store, &["store", "show"]).expect("R864");
    }
    // Another version may work, and then the update goes on as any other.
    site.offer(&later(2), &program(&later(2)));
    home.updated(&site);
    assert_eq!(served_by(&a), later(2));
}

/// Something that has a command to serve the store at the end of what was typed, as `strace` around a service has.
fn around(store: &Path) -> Child {
    let mut shell = Command::new("sh");
    // The shell stays, because more comes after it.
    shell
        .args(["-c", "sleep 100; :", "dna", "--store"])
        .arg(store)
        .arg("serve");
    shell.process_group(0).spawn().unwrap()
}

fn end_around(mut shell: Child) {
    kill(&format!("-{}", shell.id()));
    shell.wait().unwrap();
}

#[test]
fn a_service_that_hangs_is_ended_when_dna_goes_back() {
    let (site, home, [a, b]) = installed_with_services(["a.dna", "b.dna"]);
    site.offer(&later(1), &program(&later(1)));
    let around = around(&a);
    // While a store is held here, a new service cannot open it, and is stopped there: one at once, and one after it took
    // the store.
    let hangs = |store: &PathBuf, after: u64| {
        let file = rusqlite::Connection::open(store).unwrap();
        file.execute_batch("begin immediate").unwrap();
        let (store, new) = (store.clone(), home.version(&later(1)));
        thread::spawn(move || {
            let found = || dna::service::processes::serving(&store, &beside(&store, ".lock"), &new);
            let end = Instant::now() + Duration::from_secs(60);
            while found().is_empty() {
                assert!(Instant::now() < end, "no new service was started");
                thread::sleep(Duration::from_millis(2));
            }
            thread::sleep(Duration::from_millis(after));
            let hung = found()[0];
            let mut stop = Command::new("kill");
            assert!(stop.args(["-STOP", &hung.to_string()]).status().unwrap().success());
            drop(file);
            hung
        })
    };
    let hung = [hangs(&a, 1000), hangs(&b, 0)];
    let since = Instant::now();
    let output = home.update(&site);
    assert!(since.elapsed() >= Duration::from_secs(39), "R864: each has 20 seconds");
    is_back(&home, &output, &[&a, &b], "R864");
    for store in [&a, &b] {
        assert_eq!(served_by(store), THIS, "R864");
        home.ask(store, &["store", "show"]).expect("R864");
    }
    for hung in hung {
        assert!(!is_running(hung.join().unwrap().into()), "R864: it is ended");
    }
    assert!(is_running(around.id().into()), "R864: it is no DNA");
    end_around(around);
}

/// Both ways are tried where the machine has both, because the one of macOS is used nowhere else.
#[test]
fn only_a_process_that_runs_this_dna_serves_a_store_for_it() {
    use dna::service::processes;
    let folder = tempfile::tempdir().unwrap();
    let folder = folder.path().canonicalize().unwrap();
    let [new, old] = ["new/dna", "old/dna"].map(|name| {
        let place = folder.join(name);
        fs::create_dir(place.parent().unwrap()).unwrap();
        // Another process writes it, because a file that this one has open to write could not be run yet.
        let mut copy = Command::new("cp");
        assert!(copy.arg(program(THIS)).arg(&place).status().unwrap().success());
        place
    });
    let [store, by_hand, other] = ["a b.dna", "by hand.dna", "other.dna"].map(|name| folder.join(name));
    let start = |program: &Path, typed: &[&str]| {
        let mut service = Command::new(program);
        service.args(typed).env("HOME", &folder).spawn().unwrap()
    };
    let name = |store: &Path| store.to_str().unwrap().to_owned();
    let mut running = [
        start(&new, &["--store", &name(&store), "serve"]),
        start(&new, &["serve", "--store", &name(&by_hand)]),
        start(&old, &["--store", &name(&other), "serve"]),
    ];
    let around = around(&store);
    for store in [&store, &by_hand, &other] {
        until("it serves", || beside(store, ".door").exists());
    }
    let serving = |store: &Path| processes::serving(store, &beside(store, ".lock"), &new);
    let found = [&store, &by_hand, &other].map(|store| serving(store));
    let first = running[0].id();
    let users = processes::users_by_lsof(&store);
    let (listed, files, runs) = (
        processes::all_by_ps(),
        processes::files_by_lsof(first),
        processes::runs_by_lsof(first),
    );
    end_around(around);
    let wanted = [vec![first], vec![running[1].id()], vec![]];
    for one in &mut running {
        one.kill().unwrap();
        one.wait().unwrap();
    }
    assert_eq!(
        found, wanted,
        "R864: neither what is around it, nor one of another version"
    );
    assert!(files.is_none() || users == [first], "reach#R1107: {users:?}");
    let is_told = |(process, typed): &(u32, String)| {
        *process == first && typed.ends_with(&format!(" --store {} serve", name(&store)))
    };
    assert!(listed.iter().any(is_told), "R864");
    if let Some(files) = files {
        assert!(files.contains(&beside(&store, ".lock")), "{files:?}");
        assert_eq!(runs, Some(new), "R864");
    }
}

/// Another actor does something between two looks of an update that is about to go back. The stand-in runs the new
/// version, and says at first that it is ending.
#[test]
fn an_update_looks_again_before_it_goes_back() {
    let stays = |does: fn(&Path), last: &str| {
        let (site, home, [failed]) = installed_with_services(["a.dna"]);
        let other = home.unserved("other.dna");
        list(&home, &other);
        let service = StandIn::new(&home, "z.dna");
        tell_version(&service.store, &later(1));
        home.offer_that(&site, FAILS);
        let update = home.update_command(&site).spawn().unwrap();
        assert_eq!(service.answer("200 OK"), "/open");
        assert_eq!(service.answer("503 Service Unavailable"), "/open");
        service.answer_after(last, || does(&other));
        let output = update.wait_with_output().unwrap();
        let why = trouble(&output);
        assert_eq!(why["cause"], "not-restarted", "R864, R865: {why}");
        assert!(
            why["message"].as_str().unwrap().contains(failed.to_str().unwrap()),
            "R865"
        );
        assert_eq!(home.runs(), Some(later(1)), "R864, R865");
    };
    thread::scope(|scope| {
        // A service of the new version answers after all.
        scope.spawn(|| stays(|_| (), "200 OK"));
        // A store is given a newer form after all.
        scope.spawn(|| stays(raise, "503 Service Unavailable"));
    });
}

#[test]
fn an_update_stays_when_some_service_answers_on_the_new_version() {
    let (site, home, [bad, good, last]) = installed_with_services(["bad.dna", "good.dna", "last.dna"]);
    home.offer_that(
        &site,
        &format!("case $2 in *bad*) {FAILS} ;; *) exec \"$real\" \"$@\" ;; esac"),
    );
    let output = home.update(&site);
    let (why, told) = (trouble(&output), told(&output));
    assert_eq!(why["cause"], "not-restarted", "R865: {why}");
    let message = why["message"].as_str().unwrap();
    assert!(
        message.contains(bad.to_str().unwrap()) && message.contains("no way"),
        "R865: {why}"
    );
    assert_eq!(
        (&told["version"], &told["went_back"]),
        (&json!(later(1)), &json!(false)),
        "R865"
    );
    assert_eq!(told["restarted"], paths(&[&good, &last]), "R865");
    assert_eq!(told["not_restarted"][0]["store"], bad.to_str().unwrap(), "R865");
    assert_eq!(home.runs(), Some(later(1)), "R865");
    assert_eq!((served_by(&good), served_by(&last)), (later(1), later(1)), "R865");

    // One that runs a newer version than the new one counts too, though the update did not start it.
    let (site, home, [bad, newer]) = installed_with_services(["bad.dna", "newer.dna"]);
    tell_version(&newer, "99.0.0");
    home.offer_that(&site, FAILS);
    let output = home.update(&site);
    assert_eq!(trouble(&output)["cause"], "not-restarted", "R864, R865");
    assert_eq!(home.runs(), Some(later(1)), "R864, R865");
    assert!(
        trouble(&output)["message"]
            .as_str()
            .unwrap()
            .contains(bad.to_str().unwrap()),
        "R865"
    );

    // This update did not install the version, so there is nothing to go back from.
    home.updated_or_not(&site);
    assert_eq!(
        home.runs(),
        Some(later(1)),
        "R864, R865: a version that an earlier update installed"
    );
}

impl Home {
    /// An update that finds no newer version, with a service that does not start.
    fn updated_or_not(&self, site: &Site) {
        let store = self.store("again.dna");
        let served = StandIn::new(self, "again.dna");
        // The version that is the current one here is a script, which cannot be the one that updates.
        let mut update = self.command(self.version(THIS), site);
        let update = update.args(["--format", "json", "update"]).spawn().unwrap();
        assert_eq!(served.answer("200 OK"), "/open");
        assert_eq!(served.answer("200 OK"), "/leave?after_copies=true");
        fs::remove_file(beside(&store, ".door")).unwrap();
        drop(served.lock);
        let output = update.wait_with_output().unwrap();
        assert_eq!(trouble(&output)["cause"], "not-restarted", "R865: {output:?}");
    }
}

/// Gives a store a later form than this DNA knows.
fn raise(store: &Path) {
    let file = rusqlite::Connection::open(store).unwrap();
    // Its service can take a moment to be gone.
    file.busy_timeout(Duration::from_secs(5)).unwrap();
    file.execute_batch("pragma journal_mode = delete; pragma user_version = 99")
        .unwrap();
}

impl Home {
    /// A store that no service runs for.
    fn unserved(&self, name: &str) -> PathBuf {
        let (store, _) = self.serve(name);
        self.ask(&store, &["service", "stop"]).unwrap();
        store
    }

    /// What a service does that gives a later form to the store that is named in quotes, and then fails.
    fn raises(&self, store: &str) -> String {
        let raised = self.unserved("raised.dna");
        raise(&raised);
        format!(
            "s={store}; rm -f \"$s-wal\" \"$s-shm\"; '{}' '{}' > \"$s\"\n{FAILS}",
            real("cat").display(),
            raised.display()
        )
    }
}

#[test]
fn an_update_stays_when_a_store_was_given_a_newer_form() {
    let (site, home, [a]) = installed_with_services(["a.dna"]);
    home.offer_that(&site, &home.raises("\"$2\""));
    let output = home.update(&site);
    assert_eq!(trouble(&output)["cause"], "not-restarted", "R864, R865");
    assert!(
        trouble(&output)["message"]
            .as_str()
            .unwrap()
            .contains(a.to_str().unwrap()),
        "R865"
    );
    assert_eq!(home.runs(), Some(later(1)), "R864: the version before cannot open it");

    // It was another store, whose service failed on it for somebody else.
    let (site, home, [_a]) = installed_with_services(["a.dna"]);
    let other = home.unserved("other.dna");
    list(&home, &other);
    home.offer_that(&site, &home.raises(&format!("'{}'", other.display())));
    assert_eq!(trouble(&home.update(&site))["cause"], "not-restarted", "R864, R865");
    assert_eq!(home.runs(), Some(later(1)), "R864");

    // Nobody could read its form before, so it is not known to have had it.
    let (site, home, [_a]) = installed_with_services(["a.dna"]);
    let other = home.unserved("other.dna");
    list(&home, &other);
    let raises = home.raises(&format!("'{}'", other.display()));
    home.offer_that(&site, &format!("chmod 600 '{}'\n{raises}", other.display()));
    fs::set_permissions(&other, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(trouble(&home.update(&site))["cause"], "not-restarted", "R864, R865");
    assert_eq!(home.runs(), Some(later(1)), "R864");

    // One that had it before does not count.
    let (site, home, [a]) = installed_with_services(["a.dna"]);
    let other = home.unserved("other.dna");
    list(&home, &other);
    raise(&other);
    home.offer_that(&site, FAILS);
    is_back(&home, &home.update(&site), &[&a], "R864");
}

/// So that an update sees only the stores that may have got a newer form (D115).
#[test]
fn a_store_that_was_given_no_newer_form_leaves_the_list() {
    let (_site, home, [a]) = installed_with_services(["a.dna"]);
    let listed = || fs::read_dir(home.at(".local/share/dna/services")).unwrap().count();
    home.ask(&a, &["service", "stop"]).unwrap();
    assert_eq!(listed(), 0);
    home.ask(&a, &["service", "start"]).unwrap();
    home.ask(&a, &["service", "stop"]).unwrap();
    assert_eq!(listed(), 0, "R864");
}

#[test]
fn a_service_that_does_not_end_holds_up_no_other() {
    let agrees = |service: &StandIn| {
        assert_eq!(service.answer("200 OK"), "/open");
        assert_eq!(service.answer("200 OK"), "/leave?after_copies=true", "R866");
        Instant::now()
    };
    thread::scope(|scope| {
        scope.spawn(|| {
            let (site, home, [other]) = installed_with_services(["z.dna"]);
            let stays = StandIn::new(&home, "a.dna");
            site.offer(&later(1), &program(&later(1)));
            let update = home.update_command(&site).spawn().unwrap();
            let asked = agrees(&stays);
            let output = update.wait_with_output().unwrap();
            assert!(asked.elapsed() >= Duration::from_secs(19), "R866");
            let why = trouble(&output)["message"].as_str().unwrap().to_owned();
            assert!(
                why.contains(stays.store.to_str().unwrap()) && why.contains("did not end"),
                "R866: {why}"
            );
            assert_eq!(told(&output)["restarted"], paths(&[&other]), "R866");
            assert_eq!(served_by(&other), later(1), "R866");
            assert_eq!(told(&output)["not_restarted"][0]["cause"], "not-ended", "R866");
            assert_eq!(home.runs(), Some(later(1)), "R866");
        });
        // It counts neither as one that answers nor as one that does not.
        scope.spawn(|| {
            let (site, home, [other]) = installed_with_services(["z.dna"]);
            let stays = StandIn::new(&home, "a.dna");
            home.offer_that(&site, FAILS);
            let update = home.update_command(&site).spawn().unwrap();
            agrees(&stays);
            let output = update.wait_with_output().unwrap();
            is_back(&home, &output, &[&other, &stays.store], "R864");
            assert_eq!(served_by(&other), THIS, "R864");
        });
        scope.spawn(|| {
            let (site, home, []) = installed_with_services([]);
            let stays = StandIn::new(&home, "a.dna");
            home.offer_that(&site, FAILS);
            let update = home.update_command(&site).spawn().unwrap();
            agrees(&stays);
            let output = update.wait_with_output().unwrap();
            assert_eq!(trouble(&output)["cause"], "not-restarted", "R864, R866");
            assert_eq!(home.runs(), Some(later(1)), "R864: it is not one that does not answer");
        });
    });
}

#[test]
fn a_store_that_no_version_can_serve_is_named() {
    let (site, home, [bad, good]) = installed_with_services(["bad.dna", "good.dna"]);
    home.offer_that(
        &site,
        &format!("case $2 in *bad*) rm -f \"$2-wal\" \"$2-shm\"; echo 'a letter' > \"$2\" ;; esac\n{FAILS}"),
    );
    let output = home.update(&site);
    is_back(&home, &output, &[&bad, &good], "R872");
    let why = trouble(&output)["message"].as_str().unwrap().to_owned();
    let (_, either) = why.split_once("either.").unwrap_or_else(|| panic!("R872: {why}"));
    assert!(
        either.contains(bad.to_str().unwrap()) && either.contains("not a store"),
        "R872: {why}"
    );
    assert!(!either.contains(good.to_str().unwrap()), "R872: {why}");
    assert_eq!(served_by(&good), THIS, "R864, R872");
    assert_eq!(told(&output)["restarted"], paths(&[&good]), "R872");
    assert_eq!(
        told(&output)["not_restarted"][0]["store"],
        bad.to_str().unwrap(),
        "R872"
    );
}

/// A new service would make an empty store where the person removed one.
#[test]
fn a_store_that_was_removed_is_not_made_again() {
    let (site, home, [gone, other]) = installed_with_services(["gone.dna", "other.dna"]);
    fs::remove_file(&gone).unwrap();
    site.offer(&later(1), &program(&later(1)));
    let output = home.update(&site);
    assert!(output.status.success(), "{output:?}");
    assert!(said(&output).contains(gone.to_str().unwrap()), "{output:?}");
    assert!(!gone.exists(), "R857");
    assert_eq!(told(&output)["restarted"], paths(&[&other]), "R851, R857");

    // It is removed after the update asked its service to end.
    let (site, home, []) = installed_with_services([]);
    let service = StandIn::new(&home, "a.dna");
    let gone = service.store.clone();
    site.offer(&later(1), &program(&later(1)));
    let update = home.update_command(&site).spawn().unwrap();
    service.answer("200 OK");
    service.answer("200 OK");
    fs::remove_file(&gone).unwrap();
    drop(service);
    let output = update.wait_with_output().unwrap();
    assert!(output.status.success(), "R857: {output:?}");
    assert!(!gone.exists(), "R857");
    assert_eq!(told(&output)["restarted"], paths(&[]), "R857");

    // It is removed while the update waits for a copy, and then its service is not asked to end any more.
    let (site, home, []) = installed_with_services([]);
    let service = StandIn::new(&home, "a.dna");
    site.offer(&later(1), &program(&later(1)));
    let update = home.update_command(&site).spawn().unwrap();
    service.answer("200 OK");
    service.answer_after("409 Conflict", || fs::remove_file(&service.store).unwrap());
    let output = update.wait_with_output().unwrap();
    assert!(output.status.success(), "R857: {output:?}");
    assert!(service.listener.accept().is_err(), "R857: it is left to end by itself");
    assert!(!service.store.exists(), "R857");

    // It is removed before DNA goes back.
    let (site, home, [gone, other]) = installed_with_services(["gone.dna", "other.dna"]);
    home.offer_that(&site, &format!("case $2 in *gone*) rm -f \"$2\" ;; esac\n{FAILS}"));
    let output = home.update(&site);
    is_back(&home, &output, &[&other], "R864");
    assert!(!gone.exists(), "R857");
    assert_eq!(told(&output)["restarted"], paths(&[&other]), "R857, R864");
}

/// macOS asks about a program that carries a mark of where it came from. Whether it starts one without a question shows
/// only there.
#[cfg(target_os = "macos")]
#[test]
fn macos_starts_dna_without_a_question() {
    let site = Site::with(THIS);
    let home = Home::with(&site);
    let starts = |version: &str| {
        assert_eq!(home.runs(), Some(version.into()), "R874");
        let marks = Command::new("xattr").arg(home.version(version)).output().unwrap();
        assert!(!said(&marks).contains("com.apple.quarantine"), "R874: {marks:?}");
    };
    starts(THIS);
    site.offer(&later(1), &program(&later(1)));
    home.updated(&site);
    starts(&later(1));
}

/// Stores of a person in the folder that DNA has for its versions too, where their usual store is.
#[test]
fn no_store_is_removed() {
    let names = [
        "incoming.dna",
        "incoming-mail.dna",
        "incoming",
        "incoming.x/deep.dna",
        "versions.dna",
        "versions/incoming.dna",
        "versions/.incoming.7/mine.dna",
        "versions/0.0.1/dna",
    ];
    let ways: [Doing; 3] = [
        ("a newer version", |home| {
            let site = Site::with(&later(1));
            home.updated(&site);
        }),
        ("no newer version", |home| {
            let site = Site::with(THIS);
            home.updated(&site);
        }),
        ("a broken one is put right", |home| {
            let site = Site::with(&later(1));
            fs::remove_file(home.version(THIS)).unwrap();
            assert!(home.install(&site).status.success());
        }),
    ];
    thread::scope(|scope| {
        for (how, does) in ways {
            for is_served in [true, false] {
                scope.spawn(move || {
                    let home = Home::with(&Site::with(THIS));
                    let stores = names.map(|name| home.at(".local/share/dna").join(name));
                    let kept = stores.map(|store| {
                        fs::create_dir_all(store.parent().unwrap()).unwrap();
                        let me = home.ask(&store, &["view", "add", "chat", "--by", "me"]).unwrap()["by"].clone();
                        home.ask(&store, &["datum", "add", "kept", "--by", me.as_str().unwrap()])
                            .unwrap();
                        if !is_served {
                            home.ask(&store, &["service", "stop"]).unwrap();
                        }
                        store
                    });
                    does(&home);
                    for store in kept {
                        assert!(store.exists(), "R879: {how}: {}", store.display());
                        let held = home
                            .ask(&store, &["request", r#"{"do":"changes"}"#])
                            .unwrap()
                            .to_string();
                        assert!(held.contains("\"kept\""), "R879: {how}: {}", store.display());
                    }
                });
            }
        }
    });
}

/// With `sudo` and the HOME of the person, everything would belong to root.
#[test]
fn an_install_into_the_home_of_somebody_else_is_refused() {
    let (site, home) = (Site::with(&later(1)), Home::new());
    let own = fs::metadata(home.at("")).unwrap().uid();
    // As root, there is no such folder to try it with.
    if fs::metadata("/").unwrap().uid() == own {
        return;
    }
    let output = home.install_command(&site).env("HOME", "/").output().unwrap();
    assert!(!output.status.success(), "R878: {output:?}");
    for way in ["without sudo", "set HOME to a folder of your own"] {
        assert!(said(&output).contains(way), "R878: {output:?}");
    }
    assert_eq!(site.asked(), ["/install.sh"], "R878: nothing was got");
}

/// Only root could make such a home, so what says whose it is has a stand-in here.
#[test]
fn an_update_in_the_home_of_somebody_else_is_refused() {
    let (site, home, [a]) = installed_with_services(["a.dna"]);
    site.offer(&later(1), &program(&later(1)));
    home.replace("sh", "case $2 in *-O*) exit 1 ;; esac\nexec \"$real\" \"$@\"");
    let (before, service) = (home.seen(), process(&a));
    let output = home.update(&site);
    let why = trouble(&output);
    assert_eq!(why["cause"], "not-your-home", "R878: {why}");
    for way in ["without sudo", "set HOME to a folder of your own"] {
        assert!(why["message"].as_str().unwrap().contains(way), "R878: {why}");
    }
    assert_eq!((home.seen(), process(&a)), (before, service), "R878");
    assert!(site.asked().is_empty(), "R878: nothing was got");
}

/// The home folder can have a second name, through a link.
#[test]
fn an_install_is_known_whatever_the_name_of_the_home() {
    let site = Site::with(THIS);
    for is_link_first in [true, false] {
        let home = Home::new();
        symlink(home.at(""), home.at("stores/home")).unwrap();
        let install = |by_link: bool| {
            let name = home.at(if by_link { "stores/home" } else { "" });
            let output = home.install_command(&site).env("HOME", name).output().unwrap();
            assert!(output.status.success(), "R843, R844: {output:?}");
            said(&output)
        };
        install(is_link_first);
        assert!(install(!is_link_first).contains("is installed already"), "R843");
        fs::remove_file(home.version(THIS)).unwrap();
        install(!is_link_first);
        assert_eq!(home.runs(), Some(THIS.into()), "R844");
        fs::remove_dir_all(home.at(".local/share/dna/versions")).unwrap();
        install(is_link_first);
        assert_eq!(home.runs(), Some(THIS.into()), "R844");
        let mut update = home.update_command(&site);
        let output = update.env("HOME", home.at("stores/home")).output().unwrap();
        assert!(output.status.success(), "R856: {output:?}");
    }
}

#[test]
fn a_list_of_checksums_needs_no_last_line_end() {
    let site = Site::with(THIS);
    let cut = |version: &str| {
        let place = address(version, "SHA256SUMS");
        site.change(|offered| {
            let Some(Gives::Text(sums)) = offered.files.get_mut(&place) else {
                panic!()
            };
            sums.truncate(sums.trim_end().len());
        });
    };
    cut(THIS);
    let home = Home::with(&site);
    site.offer(&later(1), &program(&later(1)));
    cut(&later(1));
    home.updated(&site);
}

/// The new version is the current one then, so its services are restarted.
#[test]
fn an_update_goes_on_when_the_folder_of_the_link_cannot_be_synced() {
    let (site, home, [a]) = installed_with_services(["a.dna"]);
    site.offer(&later(1), &program(&later(1)));
    // A name in it can be changed, and nobody can open the folder itself.
    fs::set_permissions(home.at(".local/bin"), fs::Permissions::from_mode(0o333)).unwrap();
    let output = home.update(&site);
    fs::set_permissions(home.at(".local/bin"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(output.status.success(), "R851: {output:?}");
    assert_eq!((home.runs(), served_by(&a)), (Some(later(1)), later(1)), "R851");
}

/// A person who reads the first line only, such as with `head`, does not stop the work.
#[test]
fn an_update_goes_on_when_nobody_reads_what_it_says() {
    let (site, home, [a]) = installed_with_services(["a.dna"]);
    site.offer(&later(1), &program(&later(1)));
    let mut update = home.update_command(&site).spawn().unwrap();
    let mut first = String::new();
    BufReader::new(update.stderr.take().unwrap())
        .read_line(&mut first)
        .unwrap();
    let output = update.wait_with_output().unwrap();
    assert!(output.status.success(), "R851: {output:?}");
    assert_eq!((home.runs(), served_by(&a)), (Some(later(1)), later(1)), "R851");

    let service = StandIn::new(&home, "b.dna");
    let store = service.store.clone();
    let mut stop = home.command(home.link(), &site);
    let mut stop = stop
        .arg("--store")
        .arg(&store)
        .args(["service", "stop"])
        .spawn()
        .unwrap();
    drop(stop.stderr.take());
    service.answer("409 Conflict");
    service.answer("200 OK");
    service.end();
    let output = stop.wait_with_output().unwrap();
    assert!(output.status.success(), "reach#R569: {output:?}");
}

/// The 20 seconds for a service to end begin when its copy ended.
#[test]
fn an_update_waits_for_a_long_copy() {
    let (site, home, []) = installed_with_services([]);
    let service = StandIn::new(&home, "a.dna");
    let store = service.store.clone();
    let update = home.update_command(&site).spawn().unwrap();
    assert_eq!(service.answer("200 OK"), "/open");
    let since = Instant::now();
    while since.elapsed() < Duration::from_secs(22) {
        assert_eq!(service.answer("409 Conflict"), "/leave?after_copies=true", "R862, R866");
    }
    service.answer("200 OK");
    // And it takes a while to end.
    thread::sleep(Duration::from_secs(1));
    service.end();
    let output = update.wait_with_output().unwrap();
    assert!(output.status.success(), "R862, R866: {output:?}");
    assert_eq!(told(&output)["restarted"], paths(&[&store]), "R862, R866");
}

/// So that an update sees every store that may get a newer form, also when its service fails on it or is killed.
#[test]
fn a_service_is_listed_before_it_opens_its_store() {
    let (_site, home, []) = installed_with_services([]);
    let store = home.unserved("a.dna");
    let listed = || fs::read_dir(home.at(".local/share/dna/services")).unwrap().count();
    assert_eq!(listed(), 0);
    // It cannot open the store for as long as this holds it.
    let held = rusqlite::Connection::open(&store).unwrap();
    held.execute_batch("begin immediate").unwrap();
    let mut service = Command::new(home.link());
    service.env("HOME", home.at("")).arg("--store").arg(&store).arg("serve");
    let mut service = service.stderr(Stdio::null()).spawn().unwrap();
    let end = Instant::now() + Duration::from_secs(4);
    while listed() == 0 && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    let (is_listed, is_open) = (listed() == 1, beside(&store, ".door").exists());
    service.kill().unwrap();
    service.wait().unwrap();
    assert!(is_listed && !is_open, "R864");
}
