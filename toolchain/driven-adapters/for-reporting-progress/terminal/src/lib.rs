//! Reports the jobs in a terminal: the job that runs, on one line that updates itself,
//! then one line for each job, the log of the tools of a job that failed, and a summary.
//! Colors and the line that updates itself need a terminal; a pipe gets plain lines.

use std::cell::RefCell;
use std::io::{IsTerminal, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use toolchain_driven_port_for_reporting_progress::{
    Finished, ForReportingProgress, Operation, Results,
};

// The report goes on even when a stream closes, such as standard output into `head`: println!
// would panic there. What fails to reach a closed stream is lost, as a reader that left expects.
macro_rules! out {
    ($($argument:tt)*) => {{
        let _ = writeln!(std::io::stdout(), $($argument)*);
    }};
}

macro_rules! err {
    ($($argument:tt)*) => {{
        let _ = writeln!(std::io::stderr(), $($argument)*);
    }};
}

/// Writes the text with one call, so that an interruption cannot split it.
fn err_inline(text: &str) {
    let mut stderr = std::io::stderr().lock();
    let _ = stderr.write_all(text.as_bytes());
    let _ = stderr.flush();
}

#[derive(Debug, Default)]
pub struct Terminal {
    state: RefCell<State>,
}

#[derive(Debug, Default)]
struct State {
    results: Option<Results>,
    jobs: usize,
    operation_start: Option<Instant>,
    job_start: Option<Instant>,
    failed: Vec<String>,
    passed: usize,
    ticker: Option<Ticker>,
}

/// The line that shows the job that runs, and its time so far.
#[derive(Debug)]
struct Ticker {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Ticker {
    fn start(description: String, color: bool) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let thread = std::thread::spawn(move || {
            // The frames of a spinner, as many terminals draw them.
            let frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
            let start = Instant::now();
            for frame in frames.iter().cycle() {
                if stopped.load(Ordering::Relaxed) {
                    break;
                }
                let elapsed = duration(start.elapsed());
                // Without wrapping, a line wider than the terminal is cut at its edge, rather
                // than wrap onto a line that the next frame no longer clears. Wrapping comes
                // back within the same write, so that an interruption never leaves it off.
                err_inline(&format!(
                    "\r{CLEAR_LINE}{NO_WRAP}{} {description} {}{WRAP}",
                    paint(color, CYAN, &frame.to_string()),
                    paint(color, DIM, &elapsed)
                ));
                std::thread::sleep(Duration::from_millis(100));
            }
            err_inline(&format!("\r{CLEAR_LINE}"));
        });
        Self { stop, thread }
    }

    fn stop(self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.thread.join();
    }
}

impl ForReportingProgress for Terminal {
    fn operation_started(&self, operation: Operation<'_>) {
        let mut state = self.state.borrow_mut();
        state.results = Some(operation.results);
        state.jobs = operation.jobs;
        state.operation_start = Some(Instant::now());
        if operation.jobs > 1 {
            let color = colors(&std::io::stderr());
            err!(
                "{}",
                paint(
                    color,
                    DIM,
                    &format!("{}: {} jobs", operation.verb, operation.jobs)
                )
            );
        }
    }

    fn job_started(&self, description: &str) {
        let mut state = self.state.borrow_mut();
        state.job_start = Some(Instant::now());
        let stderr = std::io::stderr();
        // A program prints to the terminal itself: nothing may draw over it.
        if state.results == Some(Results::Program) {
            err!(
                "{}",
                paint(colors(&stderr), DIM, &format!("▶ {description}"))
            );
        } else if stderr.is_terminal() {
            state.ticker = Some(Ticker::start(description.to_owned(), colors(&stderr)));
        }
    }

    fn job_finished(&self, job: Finished<'_>) {
        let mut state = self.state.borrow_mut();
        if let Some(ticker) = state.ticker.take() {
            ticker.stop();
        }
        let elapsed = state
            .job_start
            .map_or_default(|start| duration(start.elapsed()));
        if job.succeeded {
            state.passed += 1;
        } else {
            state.failed.push(job.description.to_owned());
        }
        let program = state.results == Some(Results::Program);
        // What a program prints is enough when it succeeds.
        if !(program && job.succeeded) {
            let line = |color: bool| status_line(color, job.succeeded, job.description, &elapsed);
            if state.results == Some(Results::Report) {
                out!("{}", line(colors(&std::io::stdout())));
            } else {
                err!("{}", line(colors(&std::io::stderr())));
            }
        }
        if !job.succeeded && !job.log.trim().is_empty() {
            let log = job.log.trim_end();
            // Some tools color their output even in a pipe.
            if colors(&std::io::stderr()) {
                err!("{log}");
            } else {
                err!("{}", plain(log));
            }
            err!();
        }
        for artifact in job.artifacts {
            out!("{artifact}");
        }
    }

    fn operation_finished(&self) {
        let state = self.state.borrow();
        if state.jobs < 2 {
            return;
        }
        let elapsed = state
            .operation_start
            .map_or_default(|start| duration(start.elapsed()));
        let report = state.results == Some(Results::Report);
        let color = if report {
            colors(&std::io::stdout())
        } else {
            colors(&std::io::stderr())
        };
        let mut summary = paint(color, GREEN, &format!("{} passed", state.passed));
        if !state.failed.is_empty() {
            summary.push_str(", ");
            summary.push_str(&paint(
                color,
                RED,
                &format!("{} failed", state.failed.len()),
            ));
        }
        summary.push_str(&paint(color, DIM, &format!(" in {elapsed}")));
        // The jobs that failed, again, as commands that run them alone.
        let mut lines = vec![String::new(), summary];
        lines.extend(
            state
                .failed
                .iter()
                .map(|description| format!("  {description}")),
        );
        for line in lines {
            if report {
                out!("{line}");
            } else {
                err!("{line}");
            }
        }
    }
}

/// One job: ok or FAILED, then the job as a command, then its time.
fn status_line(color: bool, succeeded: bool, description: &str, elapsed: &str) -> String {
    let status = if succeeded {
        paint(color, GREEN, "ok    ")
    } else {
        paint(color, RED, "FAILED")
    };
    format!("{status} {description} {}", paint(color, DIM, elapsed))
}

/// A time as a person reads it: 0.4s, 12.3s, 2m05s.
fn duration(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs_f64();
    if seconds < 60.0 {
        format!("{seconds:.1}s")
    } else {
        let whole = elapsed.as_secs();
        format!("{}m{:02}s", whole / 60, whole % 60)
    }
}

// The escape sequences of ECMA-48: https://ecma-international.org/publications-and-standards/standards/ecma-48/
const CLEAR_LINE: &str = "\x1b[2K";
// Autowrap mode, DECAWM, of the terminals that follow the VT100: https://vt100.net/docs/vt510-rm/DECAWM.html
const NO_WRAP: &str = "\x1b[?7l";
const WRAP: &str = "\x1b[?7h";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[1;31m";
const GREEN: &str = "\x1b[32m";
const CYAN: &str = "\x1b[36m";
const RESET: &str = "\x1b[0m";

/// Colors for a terminal, unless `NO_COLOR` asks for none: <https://no-color.org>
fn colors(stream: &impl IsTerminal) -> bool {
    stream.is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}

fn paint(color: bool, style: &str, text: &str) -> String {
    if color {
        format!("{style}{text}{RESET}")
    } else {
        text.to_owned()
    }
}

/// The text without its control sequences: ESC [, parameters, then a final byte from @ to ~.
fn plain(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\x1b' && characters.peek() == Some(&'[') {
            characters.next();
            for byte in characters.by_ref() {
                if ('@'..='~').contains(&byte) {
                    break;
                }
            }
        } else {
            plain.push(character);
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn plain_removes_the_control_sequences_only() {
        assert_eq!(
            plain("\x1b[38;5;246m[\x1b[0m bad.nix \x1b[2K│"),
            "[ bad.nix │"
        );
    }
}
