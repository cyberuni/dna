//! What a person is told about the name `dna` once it is installed. The settings of their shell are theirs to change.

use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

pub fn on_path(link: &Path) -> String {
    let path = env::var_os("PATH").unwrap_or_default();
    let shell = env::var_os("SHELL").unwrap_or_default();
    let shell = Path::new(&shell)
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or_default();
    told(link, found(&path).as_deref(), shell)
}

/// The program to which the name `dna` leads.
fn found(path: &OsStr) -> Option<PathBuf> {
    env::split_paths(path)
        .map(|folder| folder.join("dna"))
        .find(|file| is_program(file))
}

#[cfg(unix)]
fn is_program(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(file).is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_program(file: &Path) -> bool {
    fs::metadata(file).is_ok_and(|file| file.is_file())
}

fn told(link: &Path, found: Option<&Path>, shell: &str) -> String {
    let is_it = |found: &Path| found.canonicalize().ok() == link.canonicalize().ok();
    let begin = match found {
        Some(found) if is_it(found) => return "Use it as `dna`, such as `dna store show`.".into(),
        Some(other) => format!(
            "The name `dna` leads to another program, {}. To have this one come first",
            other.display()
        ),
        None => "The name `dna` is not found yet, because its folder is not on PATH. To put it there".into(),
    };
    let folder = link.parent().unwrap_or(link).display();
    let (line, file) = match shell {
        "fish" => (
            format!("fish_add_path --move \"{folder}\""),
            "~/.config/fish/config.fish",
        ),
        // A terminal of macOS starts it as for a login, which reads another file.
        "bash" if cfg!(target_os = "macos") => (format!("export PATH=\"{folder}:$PATH\""), "~/.bash_profile"),
        "bash" => (format!("export PATH=\"{folder}:$PATH\""), "~/.bashrc"),
        "zsh" => (format!("export PATH=\"{folder}:$PATH\""), "~/.zshrc"),
        _ => (
            format!("export PATH=\"{folder}:$PATH\""),
            "the file that your shell reads when it starts",
        ),
    };
    format!(
        "{begin}, add this line at the end of {file}, and open a new terminal:\n\n  {line}\n\nUntil then, use it as {}",
        link.display()
    )
}
