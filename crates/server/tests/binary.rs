//! The `muninn` binary as a supervisor sees it: start, answer, stop.

use std::error::Error;
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};

use serde_json::Value;

#[cfg(test)]
pub mod support;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// What the server did between its start and its exit.
struct Run {
    response: String,
    exit: ExitStatus,
    last_logs: String,
}

fn muninn() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_muninn"));
    command
        .env_clear()
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

fn start(directory: &Path) -> io::Result<Child> {
    muninn()
        .env("MUNINN_LISTEN_ADDR", "127.0.0.1:0")
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .env("MUNINN_LOG_FORMAT", "json")
        .spawn()
}

fn get(address: &str, path: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(address)?;
    let request = format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes())?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    Ok(response)
}

/// `kill` is read from `PATH`; sending a signal from Rust needs `unsafe` or another dependency.
fn send_signal(child: &Child, signal: &str) -> io::Result<ExitStatus> {
    Command::new("kill")
        .args([signal, &child.id().to_string()])
        .status()
}

fn parsed(line: io::Result<String>) -> Outcome<Value> {
    Ok(serde_json::from_str(&line?)?)
}

fn names_address(line: &Outcome<Value>) -> bool {
    line.as_ref()
        .map_or(true, |line| line.pointer("/fields/address").is_some())
}

/// The log line naming the address; the key file and its warnings are logged before it.
fn listening_line(logs: &mut BufReader<ChildStdout>) -> Outcome<Value> {
    let mut lines = logs.by_ref().lines().map(parsed);
    lines
        .find(names_address)
        .ok_or("the server never listened")?
}

/// Starts the server, asks for its health, sends `signal` and waits for it to exit.
fn run_until(signal: &str) -> Outcome<Run> {
    let mut child = start(&support::directory()?)?;
    let output = child.stdout.take().ok_or("no standard output")?;
    let mut logs = BufReader::new(output);
    let listening = listening_line(&mut logs)?;
    let address = listening.pointer("/fields/address").and_then(Value::as_str);
    let response = get(address.ok_or("no address")?, "/api/v1/health/live")?;
    send_signal(&child, signal)?;
    let mut last_logs = String::new();
    logs.read_to_string(&mut last_logs)?;
    Ok(Run {
        response,
        exit: child.wait()?,
        last_logs,
    })
}

fn assert_clean_stop(run: &Run) {
    assert!(run.response.starts_with("HTTP/1.1 200"), "{}", run.response);
    assert!(run.response.ends_with(r#"{"status":"ok"}"#));
    assert!(run.exit.success(), "{}", run.exit);
    assert!(run.last_logs.contains("stopped"), "{}", run.last_logs);
}

#[test]
fn it_answers_health_and_stops_cleanly_on_sigterm() {
    assert_clean_stop(&run_until("-TERM").unwrap());
}

#[test]
fn it_stops_cleanly_on_sigint() {
    assert_clean_stop(&run_until("-INT").unwrap());
}

#[test]
fn an_invalid_configuration_fails_at_start_naming_each_variable() {
    let output = muninn()
        .env("MUNINN_PUBLIC_URL", "http://muninn.lan")
        .output()
        .unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(message.contains("MUNINN_DATABASE_PATH is required"));
    assert!(message.contains("MUNINN_MASTER_KEY_FILE is required"));
    assert!(message.contains("MUNINN_PUBLIC_URL must use https"));
}

/// Runs the binary on the database in `directory` until it exits, returning what it wrote.
fn refused_start(directory: &Path) -> Outcome<String> {
    let output = start(directory)?.wait_with_output()?;
    if output.status.success() {
        return Err("the server started".into());
    }
    Ok(String::from_utf8(output.stderr)?)
}

#[test]
fn a_wrong_master_key_stops_the_start() {
    let directory = support::directory().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let short = tokio::fs::write(directory.join("master.key"), [1; 31]);
    runtime.block_on(short).unwrap();
    let message = refused_start(&directory).unwrap();
    assert!(message.contains("MUNINN_MASTER_KEY_FILE"), "{message}");
    assert!(message.contains("exactly 32 bytes"), "{message}");
}

#[test]
fn an_unknown_migration_stops_the_start() {
    let (directory, store) = support::store().unwrap();
    drop(store);
    let raw = rusqlite::Connection::open(directory.join("muninn.db")).unwrap();
    let later = "INSERT INTO schema_migrations VALUES ('shared', 99, X'00', 0)";
    raw.execute(later, []).unwrap();
    let message = refused_start(&directory).unwrap();
    assert!(message.contains("unknown migration 99"), "{message}");
}

/// Runs `muninn read-models rebuild --all` on the database in `directory`.
fn rebuild_all(directory: &Path) -> io::Result<std::process::Output> {
    muninn()
        .args(["read-models", "rebuild", "--all"])
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .output()
}

#[test]
fn a_rebuild_exits_once_done_and_fails_without_a_database() {
    let (directory, store) = support::store().unwrap();
    drop(store);
    let done = rebuild_all(&directory).unwrap();
    assert!(done.status.success(), "{done:?}");
    assert!(String::from_utf8_lossy(&done.stdout).contains("rebuilt"));
    let missing = rebuild_all(&support::directory().unwrap()).unwrap();
    let message = String::from_utf8_lossy(&missing.stderr);
    assert!(!missing.status.success());
    assert!(message.contains("MUNINN_DATABASE_PATH"), "{message}");
}

/// Starts the server in `directory`, stops it, and returns its standard output and error.
fn printed_by_a_start(directory: &Path) -> Outcome<(String, String)> {
    let mut child = start(directory)?;
    let output = child.stdout.take().ok_or("no standard output")?;
    let mut logs = BufReader::new(output);
    listening_line(&mut logs)?;
    send_signal(&child, "-TERM")?;
    let mut rest = String::new();
    logs.read_to_string(&mut rest)?;
    let mut errors = String::new();
    let stderr = child.stderr.take().ok_or("no standard error")?;
    BufReader::new(stderr).read_to_string(&mut errors)?;
    child.wait()?;
    Ok((rest, errors))
}

#[test]
fn a_server_without_users_prints_a_fresh_setup_token_on_standard_error_only() {
    let directory = support::directory().unwrap();
    let token_of = || {
        let (logs, errors) = printed_by_a_start(&directory).unwrap();
        let line = errors.lines().find(|line| line.contains("setup token"));
        let token = line.and_then(|line| line.rsplit(' ').next()).unwrap();
        assert!(!logs.contains(token), "{logs}");
        token.to_owned()
    };
    let (first, second) = (token_of(), token_of());
    assert_eq!(first.len(), 64);
    assert_ne!(first, second);
}

#[test]
fn a_time_zone_that_does_not_exist_stops_the_start_and_says_why() {
    let directory = support::directory().unwrap();
    let mut command = muninn();
    command
        .env("MUNINN_LISTEN_ADDR", "127.0.0.1:0")
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .env("MUNINN_TIME_ZONE", "Mars/Olympus");
    let stopped = command.output().unwrap();
    assert!(!stopped.status.success());
    let said = [stopped.stdout, stopped.stderr].concat();
    let said = String::from_utf8_lossy(&said);
    assert!(said.contains("MUNINN_TIME_ZONE"), "{said}");
    assert!(said.contains("IANA"), "{said}");
}
