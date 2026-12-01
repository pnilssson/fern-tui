use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::Error;

fn command(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .args(["-c", "core.quotepath=false", "-c", "color.ui=never"])
        .args(args)
        .stdin(Stdio::null());

    command
}

fn finish(mut command: Command) -> Result<Vec<u8>, Error> {
    let output = command.output().map_err(|error| match error.kind() {
        ErrorKind::NotFound => Error::Missing,
        _ => Error::Git(error.to_string()),
    })?;
    if !output.status.success() {
        return Err(failure(&output.stderr));
    }

    Ok(output.stdout)
}

pub fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, Error> {
    finish(command(dir, args))
}

pub fn remote(dir: &Path, args: &[&str]) -> Result<Vec<u8>, Error> {
    let mut command = command(dir, args);
    command.env("GIT_TERMINAL_PROMPT", "0");
    if std::env::var_os("GIT_SSH_COMMAND").is_none()
        && git(dir, &["config", "core.sshCommand"]).is_err()
    {
        command.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes");
    }

    finish(command)
}

fn failure(stderr: &[u8]) -> Error {
    let text = String::from_utf8_lossy(stderr);
    let lines = || text.lines().map(str::trim).filter(|line| !line.is_empty());
    let line = lines()
        .find(|line| line.starts_with("fatal: ") || line.starts_with("error: "))
        .or_else(|| lines().next())
        .unwrap_or("git failed");
    let line = line
        .strip_prefix("fatal: ")
        .or_else(|| line.strip_prefix("error: "))
        .unwrap_or(line);

    Error::Git(line.to_owned())
}
