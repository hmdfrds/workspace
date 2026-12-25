//! Starts the git program and returns what it printed (D8).
//!
//! Proof: every test in `tests/`.

use std::{
    ffi::OsStr,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("git could not be started: {0}")]
    Start(#[source] std::io::Error),
    #[error("git {command} failed: {message}")]
    Failed { command: String, message: String },
    #[error("git {command} printed something unexpected: {detail}")]
    Unexpected { command: &'static str, detail: String },
}

pub type Result<T> = std::result::Result<T, Error>;

fn command(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(dir)
        // Paths are read as bytes with -z or from arguments, never in git's quoted form.
        .args(["-c", "core.quotepath=off", "-c", "color.ui=false"])
        // Reading must not take the lock an AI needs for its own commit (git docs, GIT_OPTIONAL_LOCKS).
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C");
    no_window(&mut command);
    command
}

/// On Windows a console program that is started by a program without a console opens a black window of its own.
pub fn no_window(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Runs git and returns its output as bytes.
pub(crate) fn bytes<S: AsRef<OsStr>>(dir: &Path, args: &[S]) -> Result<Vec<u8>> {
    let output = command(dir).args(args).stdin(Stdio::null()).output().map_err(Error::Start)?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let shown: Vec<_> = args.iter().map(|a| a.as_ref().to_string_lossy()).collect();
    Err(Error::Failed { command: shown.join(" "), message: String::from_utf8_lossy(&output.stderr).trim().to_owned() })
}

/// Runs git and returns its output as text. Bytes that are not UTF-8 are replaced, because file names and names of
/// people may come in any encoding and must not stop the whole list.
pub(crate) fn text<S: AsRef<OsStr>>(dir: &Path, args: &[S]) -> Result<String> {
    bytes(dir, args).map(|out| String::from_utf8_lossy(&out).into_owned())
}

/// Runs git with `input` on its standard input. The input is written from a second thread: git answers while it still
/// reads, and two full pipes would wait for each other forever.
pub(crate) fn with_input(dir: &Path, args: &[&str], input: Vec<u8>) -> Result<Vec<u8>> {
    let mut child = command(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(Error::Start)?;
    let stdin = child.stdin.take();
    let writer = std::thread::spawn(move || stdin.map_or(Ok(()), |mut pipe| pipe.write_all(&input)));
    let output = child.wait_with_output().map_err(Error::Start)?;
    let written = writer.join().unwrap_or(Ok(()));
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(Error::Failed { command: args.join(" "), message });
    }
    written.map_err(Error::Start)?;
    Ok(output.stdout)
}
