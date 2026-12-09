//! The command line ends quietly when its reader closes the pipe early, as in `richview learn |
//! head`: no panic, no abort, no message, and the exit status the command would have had.
//!
//! Each case starts the real binary with a standard output or standard error whose reader is
//! already gone, or that is closed after reading a little, and checks how the process ended. The
//! pipes come from `std::io::pipe`, so the same cases run on Windows, where a closed pipe is
//! reported on write instead of as a signal.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

/// A report folder with `blocks` metric blocks, each with an unknown key: one warning each, so
/// `check` writes far more than a pipe holds in JSON and still exits 0.
fn warning_report(blocks: usize) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let mut source = String::from("---\ntitle: Many warnings\nslug: many\n---\n\n");
    for index in 0..blocks {
        source.push_str(&format!(
            "```metric\nvalue: 1\nlabel: M{index}\nbogus{index}: 2\n```\n\n"
        ));
    }
    let report = folder.path().join("report.rmd");
    std::fs::write(&report, source).unwrap();
    (folder, report)
}

/// A report whose chart is wrong, so `check` exits 1.
fn failing_report() -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let report = folder.path().join("report.rmd");
    std::fs::write(
        &report,
        "---\ntitle: T\nslug: t\n---\n\n```chart\ntype: nosuchtype\n```\n",
    )
    .unwrap();
    (folder, report)
}

fn richview(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_richview"));
    command
        .args(args)
        .env("RICHVIEW_NO_UPDATE_CHECK", "1")
        .env("RICHVIEW_NO_BROWSER", "1")
        .stdin(Stdio::null());
    command
}

/// What closes before the command starts.
#[derive(Clone, Copy, Debug)]
enum Closed {
    Stdout,
    Stderr,
    /// Both into one pipe, as in `richview check report.rmd 2>&1 | head`.
    Both,
}

/// Runs `command` with the chosen streams writing into a pipe nobody reads, so the first write to
/// one fails with a closed pipe whatever the timing; the stream left open is captured.
fn run_closed(mut command: Command, closed: Closed) -> Output {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    match closed {
        Closed::Stdout => command.stdout(writer),
        Closed::Stderr => command.stderr(writer),
        Closed::Both => command.stdout(writer.try_clone().unwrap()).stderr(writer),
    };
    command.output().unwrap()
}

/// Runs `command` to the end with every stream read, for the status and bytes to compare with.
fn run_whole(mut command: Command) -> Output {
    command.output().unwrap()
}

/// Reads `count` bytes of standard output, closes it and lets the command finish: the reader of
/// `richview ... | head -c 100`. Returns what was read and how the command ended.
fn read_a_little_then_close(mut command: Command, count: usize) -> (Vec<u8>, Output) {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Standard error is drained meanwhile, so it can never be what keeps the command waiting.
    let mut stderr = child.stderr.take().unwrap();
    let drain = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).unwrap();
        bytes
    });
    let mut stdout = child.stdout.take().unwrap();
    let mut head = vec![0; count];
    stdout.read_exact(&mut head).unwrap();
    drop(stdout);
    let status = wait(&mut child, Duration::from_secs(60));
    let stderr = drain.join().unwrap();
    (
        head,
        Output {
            status,
            stdout: Vec::new(),
            stderr,
        },
    )
}

/// Waits for `child` to end by itself and kills it, by its own handle, when it does not.
fn wait(child: &mut Child, limit: Duration) -> std::process::ExitStatus {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if started.elapsed() > limit {
            child.kill().unwrap();
            let status = child.wait().unwrap();
            panic!("the command did not end within {limit:?} (killed: {status:?})");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The process ended with `code` and no signal, and left nothing on the stream that stayed open
/// but what a command with a reader writes there.
#[track_caller]
fn assert_quiet_end(output: &Output, expected: &Output, what: &str, open: &[u8]) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        expected.status.code(),
        "{what}: ended as {:?}, not like the run with a reader ({:?}); standard error: {stderr}",
        output.status,
        expected.status
    );
    assert!(
        !stderr.contains("panicked") && !stderr.contains("failed printing"),
        "{what}: a panic message on standard error: {stderr}"
    );
    assert_eq!(
        output.stderr, open,
        "{what}: standard error is not what the run with a reader writes"
    );
}

#[test]
fn learn_ends_quietly_when_standard_output_is_closed() {
    for args in [&["learn"][..], &["learn", "grammar"], &["learn", "tables"]] {
        let whole = run_whole(richview(args));
        assert!(
            whole.status.success() && whole.stderr.is_empty(),
            "{args:?}"
        );
        let output = run_closed(richview(args), Closed::Stdout);
        assert_quiet_end(&output, &whole, &format!("{args:?}"), b"");
    }
}

#[test]
fn learn_ends_quietly_when_the_reader_stops_after_a_little() {
    // The whole guide is larger than a pipe holds, so the command is still writing when the
    // reader leaves.
    let whole = run_whole(richview(&["learn"]));
    assert!(whole.stdout.len() > 65_536, "the guide fits in a pipe");
    let (head, output) = read_a_little_then_close(richview(&["learn"]), 100);
    assert_eq!(head, whole.stdout[..100]);
    assert_quiet_end(&output, &whole, "learn | head -c 100", b"");
}

#[test]
fn help_ends_quietly_when_standard_output_is_closed() {
    for args in [&["--help"][..], &["learn", "--help"], &["check", "--help"]] {
        let whole = run_whole(richview(args));
        assert!(whole.status.success(), "{args:?}");
        let output = run_closed(richview(args), Closed::Stdout);
        assert_quiet_end(&output, &whole, &format!("{args:?}"), b"");
    }
}

#[test]
fn check_with_many_diagnostics_ends_quietly_in_every_stream_and_format() {
    let (_folder, report) = warning_report(600);
    let report = report.to_str().unwrap();
    for verb in ["check", "validate"] {
        // JSON on standard output.
        let args = [verb, report, "--format", "json"];
        let whole = run_whole(richview(&args));
        assert_eq!(whole.status.code(), Some(0), "{verb} json: {whole:?}");
        assert!(whole.stdout.len() > 100_000, "the JSON fits a pipe");
        let output = run_closed(richview(&args), Closed::Stdout);
        assert_quiet_end(&output, &whole, &format!("{verb} --format json"), b"");
        let (head, output) = read_a_little_then_close(richview(&args), 100);
        assert_eq!(head, whole.stdout[..100]);
        assert_quiet_end(&output, &whole, &format!("{verb} json | head"), b"");

        // Text: the findings go to standard error and the result line to standard output.
        let args = [verb, report];
        let whole = run_whole(richview(&args));
        assert_eq!(whole.status.code(), Some(0), "{verb}: {whole:?}");
        assert!(!whole.stderr.is_empty() && !whole.stdout.is_empty());
        let output = run_closed(richview(&args), Closed::Stdout);
        assert_quiet_end(
            &output,
            &whole,
            &format!("{verb} text, stdout"),
            &whole.stderr,
        );
        let output = run_closed(richview(&args), Closed::Stderr);
        assert_quiet_end(&output, &whole, &format!("{verb} text, stderr"), b"");
        assert_eq!(output.stdout, whole.stdout, "{verb}: the result line");
        let output = run_closed(richview(&args), Closed::Both);
        assert_quiet_end(&output, &whole, &format!("{verb} text, 2>&1"), b"");
    }
}

#[test]
fn a_failing_check_keeps_its_exit_status_when_the_reader_closes() {
    let (_folder, report) = failing_report();
    let report = report.to_str().unwrap();
    for args in [
        vec!["check", report],
        vec!["check", report, "--format", "json"],
    ] {
        let whole = run_whole(richview(&args));
        assert_eq!(whole.status.code(), Some(1), "{args:?}: {whole:?}");
        for closed in [Closed::Stdout, Closed::Stderr, Closed::Both] {
            let output = run_closed(richview(&args), closed);
            // Standard error keeps the findings unless it is the closed stream.
            let open: &[u8] = match closed {
                Closed::Stdout => &whole.stderr,
                _ => b"",
            };
            assert_quiet_end(&output, &whole, &format!("{args:?} {closed:?}"), open);
        }
    }
}

#[test]
fn generate_ends_quietly_when_its_result_has_no_reader() {
    // `generate` writes into Rendered/ and prints only its result. A build without the embedded
    // report runtime cannot render, and prints that failure as JSON on standard output instead.
    let (_folder, report) = warning_report(5);
    let args = ["generate", report.to_str().unwrap(), "--format", "json"];
    let whole = run_whole(richview(&args));
    assert!(!whole.stdout.is_empty(), "{whole:?}");
    let output = run_closed(richview(&args), Closed::Stdout);
    assert_quiet_end(&output, &whole, "generate --format json", b"");
}

#[test]
fn a_usage_error_ends_with_its_status_when_standard_error_is_closed() {
    let whole = run_whole(richview(&["no-such-command"]));
    assert_eq!(whole.status.code(), Some(2));
    let output = run_closed(richview(&["no-such-command"]), Closed::Stderr);
    assert_quiet_end(&output, &whole, "a usage error", b"");
}

#[test]
fn the_mcp_server_ends_quietly_when_its_client_goes_away() {
    // The client has closed the reading end of the server's standard output but keeps its
    // standard input open, so only the failed write can end the server.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut child = richview(&["mcp"])
        .stdin(Stdio::piped())
        .stdout(writer)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let status = wait(&mut child, Duration::from_secs(30));
    drop(stdin);
    let mut message = String::new();
    stderr.read_to_string(&mut message).unwrap();
    assert_eq!(status.code(), Some(0), "standard error: {message}");
    assert_eq!(message, "");
}

/// A closed log pipe must not end a server that is serving, as a closed client socket does not.
#[test]
fn serve_keeps_serving_when_standard_output_has_no_reader() {
    let (_folder, report) = warning_report(2);
    let port = {
        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        probe.local_addr().unwrap().port()
    };
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut child = richview(&[
        "serve",
        report.to_str().unwrap(),
        "--port",
        &port.to_string(),
    ])
    .stdout(writer)
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let started = Instant::now();
        let mut stream = loop {
            if let Some(status) = child.try_wait().unwrap() {
                panic!("the server ended with {status:?}");
            }
            match TcpStream::connect(("127.0.0.1", port)) {
                Ok(stream) => break stream,
                Err(_) if started.elapsed() < Duration::from_secs(30) => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                Err(error) => panic!("the server never listened: {error}"),
            }
        };
        // A client that asks and leaves before the answer, then one that reads it: the first must
        // not end the server.
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .unwrap();
        drop(stream);
        std::thread::sleep(Duration::from_millis(300));
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(child.try_wait().unwrap().is_none(), "the server ended");
    }));
    // The server runs until stopped; this test started it, so it stops it, by its own handle.
    let _ = child.kill();
    let _ = child.wait();
    if let Err(panic) = outcome {
        std::panic::resume_unwind(panic);
    }
}

/// A full disk is an error, not a closed pipe: it is reported and ends the command with status 1.
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_is_still_reported_as_an_error() {
    let full = std::path::Path::new("/dev/full");
    if !full.exists() {
        return;
    }
    let output = richview(&["learn"])
        .stdout(std::fs::OpenOptions::new().write(true).open(full).unwrap())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    let message = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{message}");
    assert!(
        message.starts_with("richview: cannot write to standard output:"),
        "{message}"
    );
}
