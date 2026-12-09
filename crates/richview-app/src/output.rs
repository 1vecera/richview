//! Standard output and standard error for the command line, where a reader that closes the pipe
//! early ends the writing and not the program.
//!
//! `println!` panics when its write fails, and a release build aborts on a panic, so
//! `richview learn | head` ended in SIGABRT with a core dump. `outln!`, `out!`, `errln!` and `err!`
//! do what other command-line tools do about a closed pipe, without a message:
//!
//! - **The reader closed the pipe** (`BrokenPipe`, which Windows reports for a closed pipe too). The
//!   stream goes quiet and every later write to it is dropped. The command carries on with the
//!   status it would have had, a server keeps serving, and an MCP client that went away is the one
//!   place that ends the loop (`mcp.rs`).
//! - **Any other write error**, such as a full disk, is reported on standard error as
//!   `richview: cannot write to standard output: <error>` and ends the process with status 1, the
//!   status of any failed command.
//!
//! The default SIGPIPE action is not restored because it is one setting for the whole process: it
//! would also end the HTTP host when a client socket closes and any command whose child process
//! closes its pipe, and Windows has no SIGPIPE at all. Handling the error at the write is one
//! mechanism on every platform and keeps real write errors visible.
//!
//! Clippy refuses the `std` print macros in this crate (`clippy.toml`), so a new writer cannot
//! bring the abort back.

use std::fmt::Arguments;
use std::io::{self, ErrorKind, Write};
use std::sync::atomic::{AtomicBool, Ordering};

static STDOUT_CLOSED: AtomicBool = AtomicBool::new(false);
static STDERR_CLOSED: AtomicBool = AtomicBool::new(false);

/// Writes `text` to standard output, like `print!`.
macro_rules! out {
    ($($arg:tt)*) => { $crate::output::stdout(format_args!($($arg)*), false) };
}
/// Writes `text` and a newline to standard output, like `println!`.
macro_rules! outln {
    () => { $crate::output::stdout(format_args!(""), true) };
    ($($arg:tt)*) => { $crate::output::stdout(format_args!($($arg)*), true) };
}
/// Writes `text` to standard error, like `eprint!`.
macro_rules! err {
    ($($arg:tt)*) => { $crate::output::stderr(format_args!($($arg)*), false) };
}
/// Writes `text` and a newline to standard error, like `eprintln!`.
macro_rules! errln {
    () => { $crate::output::stderr(format_args!(""), true) };
    ($($arg:tt)*) => { $crate::output::stderr(format_args!($($arg)*), true) };
}
pub(crate) use {err, errln, out, outln};

/// Writes to standard output; behind `out!` and `outln!`.
pub(crate) fn stdout(text: Arguments<'_>, newline: bool) {
    // The lock is a temporary of this statement, so it is free again before `fail` ends the process.
    let result = deliver(&STDOUT_CLOSED, &mut io::stdout().lock(), text, newline);
    if let Err(error) = result {
        fail("standard output", &error);
    }
}

/// Writes to standard error; behind `err!` and `errln!`.
pub(crate) fn stderr(text: Arguments<'_>, newline: bool) {
    let result = deliver(&STDERR_CLOSED, &mut io::stderr().lock(), text, newline);
    if let Err(error) = result {
        fail("standard error", &error);
    }
}

/// Writes `text` through `writer` unless this stream's reader has already gone. A closed pipe marks
/// the stream closed and is not an error; any other error is returned.
fn deliver(
    closed: &AtomicBool,
    writer: &mut impl Write,
    text: Arguments<'_>,
    newline: bool,
) -> io::Result<()> {
    if closed.load(Ordering::Relaxed) {
        return Ok(());
    }
    // Flushing here makes a closed pipe show at this write, not at the buffer's flush at exit.
    let written = writer
        .write_fmt(text)
        .and_then(|()| {
            if newline {
                writer.write_all(b"\n")
            } else {
                Ok(())
            }
        })
        .and_then(|()| writer.flush());
    match written {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => {
            closed.store(true, Ordering::Relaxed);
            Ok(())
        }
        other => other,
    }
}

/// Reports a write error that is not a closed pipe and ends the process with status 1.
fn fail(stream: &str, error: &io::Error) -> ! {
    // When standard error is the stream that failed there is nobody left to tell, so the message's
    // own failure is ignored.
    let _ = writeln!(
        io::stderr().lock(),
        "richview: cannot write to {stream}: {error}"
    );
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer that fails every write with `kind`, counting the attempts.
    struct Failing {
        kind: ErrorKind,
        attempts: usize,
    }
    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            self.attempts += 1;
            Err(self.kind.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_closed_pipe_is_not_an_error_and_silences_the_stream() {
        let closed = AtomicBool::new(false);
        let mut writer = Failing {
            kind: ErrorKind::BrokenPipe,
            attempts: 0,
        };
        deliver(&closed, &mut writer, format_args!("first"), true).unwrap();
        assert!(closed.load(Ordering::Relaxed));
        assert_eq!(writer.attempts, 1);
        // Later writes are dropped without touching the writer again.
        deliver(&closed, &mut writer, format_args!("second"), true).unwrap();
        assert_eq!(writer.attempts, 1);
    }

    #[test]
    fn any_other_write_error_is_returned_and_the_stream_stays_open() {
        for kind in [ErrorKind::StorageFull, ErrorKind::PermissionDenied] {
            let closed = AtomicBool::new(false);
            let mut writer = Failing { kind, attempts: 0 };
            let error = deliver(&closed, &mut writer, format_args!("x"), false).unwrap_err();
            assert_eq!(error.kind(), kind);
            assert!(!closed.load(Ordering::Relaxed));
            // The next write is tried again, so a later failure is reported too.
            assert!(deliver(&closed, &mut writer, format_args!("y"), false).is_err());
            assert_eq!(writer.attempts, 2);
        }
    }

    #[test]
    fn the_bytes_are_those_of_print_and_println() {
        let closed = AtomicBool::new(false);
        let mut bytes = Vec::new();
        deliver(&closed, &mut bytes, format_args!("a{}", 1), false).unwrap();
        deliver(&closed, &mut bytes, format_args!("b"), true).unwrap();
        deliver(&closed, &mut bytes, format_args!(""), true).unwrap();
        assert_eq!(bytes, b"a1b\n\n");
    }

    /// A writer whose bytes are accepted but whose flush finds the pipe closed, as a line-buffered
    /// standard output does when the reader left after the write.
    #[test]
    fn a_closed_pipe_found_by_the_flush_counts_too() {
        struct FlushFails;
        impl Write for FlushFails {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Err(ErrorKind::BrokenPipe.into())
            }
        }
        let closed = AtomicBool::new(false);
        deliver(&closed, &mut FlushFails, format_args!("x"), true).unwrap();
        assert!(closed.load(Ordering::Relaxed));
    }
}
