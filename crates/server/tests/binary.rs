//! The `muninn` binary as a supervisor sees it: start, answer, stop.

use std::error::Error;
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::process::{Child, Command, ExitStatus, Stdio};

use serde_json::Value;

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

fn start() -> io::Result<Child> {
    muninn()
        .env("MUNINN_LISTEN_ADDR", "127.0.0.1:0")
        .env("MUNINN_DATABASE_PATH", "muninn.db")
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

/// Starts the server, asks for its health, sends `signal` and waits for it to exit.
fn run_until(signal: &str) -> Outcome<Run> {
    let mut child = start()?;
    let output = child.stdout.take().ok_or("no standard output")?;
    let mut logs = BufReader::new(output);
    let mut first = String::new();
    logs.read_line(&mut first)?;
    let listening: Value = serde_json::from_str(&first)?;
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
    assert!(message.contains("MUNINN_PUBLIC_URL must use https"));
}
