#![forbid(unsafe_code)]
//! script(1)-compatible terminal session recorder.
//!
//! Runs a command (or the user's shell) inside a real pseudo-terminal
//! and records everything the session emits — including the pty's own
//! `\n`→`\r\n` output translation and line-discipline echo — into a
//! *typescript* file, exactly like util-linux `script`:
//!
//! ```text
//! Script started on 2026-12-15 21:46:23+05:30 [COMMAND="echo hi" <not executed on terminal>]
//! hi\r
//! \r
//! Script done on 2026-12-15 21:46:24+05:30 [COMMAND_EXIT_CODE="0"]
//! ```
//!
//! Supported options mirror util-linux script(1):
//! `-c/--command`, `-q/--quiet`, `-e/--return`, `-f/--flush`,
//! `-I/--log-in`, `-O/--log-out`, `-B/--log-io`,
//! `-T/--log-timing`, `-t/--timing`, `-E/--echo`, positional typescript
//! file (default `typescript`).
//!
//! Timing records use the classic `script` v1 format:
//! `<delay-seconds> <bytes>\n` per output chunk.

use std::fs::{File, OpenOptions};
use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// Echo policy for `-E/--echo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Echo {
    /// Echo input (pty default; same as `always` for our purposes).
    Auto,
    Always,
    Never,
}

/// Parsed command line.
#[derive(Debug)]
pub struct Opts {
    /// `-c/--command` payload; `None` = interactive shell.
    pub command: Option<String>,
    /// Positional typescript file (default `typescript`).
    pub typescript: PathBuf,
    /// `-O/--log-out` target (overrides positional default).
    pub log_out: Option<PathBuf>,
    /// `-I/--log-in` target.
    pub log_in: Option<PathBuf>,
    /// `-B/--log-io` target.
    pub log_io: Option<PathBuf>,
    /// `-T/--log-timing` / `-t/--timing` target.
    pub timing: Option<PathBuf>,
    pub quiet: bool,
    pub return_code: bool,
    pub flush: bool,
    pub echo: Echo,
}

pub const USAGE: &str = "\
script — record a terminal session (typescript)

USAGE:
    script [OPTIONS] [FILE]

OPTIONS:
    -c, --command CMD    run CMD instead of an interactive shell
    -q, --quiet          suppress session echo on stdout
    -e, --return         return the child's exit code
    -f, --flush          flush output after every write
    -I, --log-in FILE    log stdin to FILE
    -O, --log-out FILE   log stdout to FILE (default: FILE arg)
    -B, --log-io FILE    log stdin and stdout to FILE
    -T, --log-timing F   log timing information to FILE
    -t[FILE], --timing[=FILE]  deprecated alias for -T
    -E, --echo WHEN      echo input: auto|always|never
    -h, --help           this help
";

/// Parse argv (excluding argv[0]). Returns `Err(usage_text)` on
/// `-h`/bad input so the caller can print it.
pub fn parse_args(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        command: None,
        typescript: PathBuf::from("typescript"),
        log_out: None,
        log_in: None,
        log_io: None,
        timing: None,
        quiet: false,
        return_code: false,
        flush: false,
        echo: Echo::Auto,
    };
    // Expand bundled short options ("-qec" -> "-q","-e","-c") the way
    // getopt(3) does; arg-taking opts consume the rest of the token.
    let mut flat: Vec<String> = Vec::new();
    for a in args {
        if a.starts_with('-') && !a.starts_with("--") && a.len() > 2 {
            let chars: Vec<char> = a[1..].chars().collect();
            let takes_arg = |c: char| matches!(c, 'c' | 'I' | 'O' | 'B' | 'T' | 'E');
            let mut j = 0;
            while j < chars.len() {
                let c = chars[j];
                if takes_arg(c) {
                    let rest: String = chars[j + 1..].iter().collect();
                    flat.push(format!("-{c}"));
                    if !rest.is_empty() {
                        flat.push(rest);
                    }
                    break;
                } else {
                    flat.push(format!("-{c}"));
                    j += 1;
                }
            }
        } else {
            flat.push(a.clone());
        }
    }
    let args: &[String] = &flat;
    let mut positional: Vec<String> = Vec::new();
    let mut i = 0;
    let need = |i: usize, args: &[String]| -> Result<String, String> {
        args.get(i)
            .cloned()
            .ok_or_else(|| format!("option requires an argument\n{USAGE}"))
    };
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-h" | "--help" => return Err(USAGE.to_string()),
            "-q" | "--quiet" => o.quiet = true,
            "-e" | "--return" => o.return_code = true,
            "-f" | "--flush" => o.flush = true,
            "-c" | "--command" => {
                i += 1;
                o.command = Some(need(i, args)?);
            }
            s if s.starts_with("--command=") => o.command = Some(s[10..].to_string()),
            "-I" | "--log-in" => {
                i += 1;
                o.log_in = Some(PathBuf::from(need(i, args)?));
            }
            s if s.starts_with("--log-in=") => o.log_in = Some(PathBuf::from(&s[9..])),
            "-O" | "--log-out" => {
                i += 1;
                o.log_out = Some(PathBuf::from(need(i, args)?));
            }
            s if s.starts_with("--log-out=") => o.log_out = Some(PathBuf::from(&s[10..])),
            "-B" | "--log-io" => {
                i += 1;
                o.log_io = Some(PathBuf::from(need(i, args)?));
            }
            s if s.starts_with("--log-io=") => o.log_io = Some(PathBuf::from(&s[9..])),
            "-T" | "--log-timing" => {
                i += 1;
                o.timing = Some(PathBuf::from(need(i, args)?));
            }
            s if s.starts_with("--log-timing=") => o.timing = Some(PathBuf::from(&s[13..])),
            "-t" => {
                // -t[FILE]: attached arg only; bare -t logs to stderr —
                // we treat bare -t as stderr target via /dev/stderr
                o.timing = Some(PathBuf::from("/dev/stderr"));
            }
            s if s.starts_with("-t") && s.len() > 2 => {
                o.timing = Some(PathBuf::from(&s[2..]));
            }
            s if s.starts_with("--timing=") => o.timing = Some(PathBuf::from(&s[9..])),
            "--timing" => o.timing = Some(PathBuf::from("/dev/stderr")),
            "-E" | "--echo" => {
                i += 1;
                o.echo = parse_echo(&need(i, args)?)?;
            }
            s if s.starts_with("--echo=") => o.echo = parse_echo(&s[7..])?,
            s if s.starts_with('-') && s.len() > 1 => {
                return Err(format!("invalid option -- '{s}'\n{USAGE}"));
            }
            _ => positional.push(a.to_string()),
        }
        i += 1;
    }
    if positional.len() > 1 {
        return Err(format!("unexpected number of arguments\n{USAGE}"));
    }
    if let Some(p) = positional.first() {
        o.typescript = PathBuf::from(p);
    }
    Ok(o)
}

fn parse_echo(s: &str) -> Result<Echo, String> {
    match s {
        "auto" => Ok(Echo::Auto),
        "always" => Ok(Echo::Always),
        "never" => Ok(Echo::Never),
        _ => Err(format!(
            "invalid echo policy '{s}' (auto, always or never)\n{USAGE}"
        )),
    }
}

/// `Script started on …` header line. `on_tty` mirrors the real
/// `<not executed on terminal>` marker (present when script's stdin
/// is not a terminal).
pub fn header_line(command: Option<&str>, on_tty: bool) -> String {
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%:z");
    let mut parts: Vec<String> = Vec::new();
    if let Some(cmd) = command {
        parts.push(format!("COMMAND=\"{cmd}\""));
    }
    if !on_tty {
        parts.push("<not executed on terminal>".to_string());
    }
    format!("Script started on {ts} [{}]\n", parts.join(" "))
}

/// `Script done on …` footer line, preceded by a blank line when
/// appended after session output.
pub fn footer_line(exit_code: u32) -> String {
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%:z");
    format!("\nScript done on {ts} [COMMAND_EXIT_CODE=\"{exit_code}\"]\n")
}

/// One timing record: `<delay-seconds> <bytes>`.
pub fn timing_record(delay: Duration, bytes: usize) -> String {
    format!("{:.6} {}\n", delay.as_secs_f64(), bytes)
}

/// Everything the session needs opened before spawning.
struct Session {
    out: File,
    log_io: Option<File>,
    timing: Option<File>,
    quiet: bool,
    flush: bool,
}

impl Session {
    /// Write one chunk of session output to all applicable sinks.
    fn emit(&mut self, chunk: &[u8], delay: Duration, stdout: &mut dyn Write) {
        let _ = self.out.write_all(chunk);
        if let Some(f) = self.log_io.as_mut() {
            let _ = f.write_all(chunk);
        }
        if let Some(f) = self.timing.as_mut() {
            let _ = f.write_all(timing_record(delay, chunk.len()).as_bytes());
        }
        if !self.quiet {
            let _ = stdout.write_all(chunk);
            let _ = stdout.flush();
        }
        if self.flush {
            let _ = self.out.flush();
            if let Some(f) = self.log_io.as_mut() {
                let _ = f.flush();
            }
            if let Some(f) = self.timing.as_mut() {
                let _ = f.flush();
            }
        }
    }
}

/// Run the recorded session. Returns the process exit code.
pub fn run(opts: &Opts) -> io::Result<u32> {
    use portable_pty::{native_pty_system, CommandBuilder, PtySize};

    let out_path = opts
        .log_out
        .clone()
        .unwrap_or_else(|| opts.typescript.clone());
    let mut session = Session {
        out: OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&out_path)?,
        log_io: match &opts.log_io {
            Some(p) => Some(
                OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(p)?,
            ),
            None => None,
        },
        timing: match &opts.timing {
            Some(p) => Some(
                OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(p)?,
            ),
            None => None,
        },
        quiet: opts.quiet,
        flush: opts.flush,
    };

    let stdin_is_tty = io::stdin().is_terminal();
    let header = header_line(opts.command.as_deref(), stdin_is_tty);
    session.out.write_all(header.as_bytes())?;
    session.out.flush()?;
    if let Some(f) = session.log_io.as_mut() {
        f.write_all(header.as_bytes())?;
        f.flush()?;
    }

    // Build the child argv.
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
    let mut argv: Vec<String> = match &opts.command {
        Some(cmd) => vec![shell.clone(), "-c".to_string(), cmd.clone()],
        None => vec![shell],
    };
    if opts.echo == Echo::Never {
        // Disable the pty's input echo for the whole session by
        // running `stty -echo` before exec'ing the real command.
        let mut wrapped = vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            "stty -echo 2>/dev/null; exec \"$@\"".to_string(),
            "script".to_string(),
        ];
        wrapped.append(&mut argv);
        argv = wrapped;
    }

    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(io::Error::other)?;
    let mut cmd = CommandBuilder::new(&argv[0]);
    cmd.args(&argv[1..]);
    if let Ok(cwd) = std::env::current_dir() {
        cmd.cwd(cwd);
    }
    let mut child = pair.slave.spawn_command(cmd).map_err(io::Error::other)?;
    drop(pair.slave);

    // stdin → pty master (also feeds -I/--log-in)
    let mut pty_in = pair.master.take_writer().map_err(io::Error::other)?;
    let log_in_path = opts.log_in.clone();
    let stdin_thread = thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        let mut buf = [0u8; 4096];
        let mut log_in =
            log_in_path.and_then(|p| OpenOptions::new().create(true).append(true).open(p).ok());
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let _ = pty_in.write_all(&buf[..n]);
                    let _ = pty_in.flush();
                    if let Some(f) = log_in.as_mut() {
                        let _ = f.write_all(&buf[..n]);
                        let _ = f.flush();
                    }
                }
            }
        }
        // Do NOT drop pty_in here: portable-pty's writer Drop impl
        // injects "\n" + VEOF into the pty, which the line discipline
        // echoes as a stray "\r\n" into the typescript and signals a
        // spurious EOF to the child. Real script leaves the pty input
        // open; leak the fd (closed with the process).
        std::mem::forget(pty_in);
    });

    // pty master → typescript/stdout/timing (-O/-B/-T)
    let mut reader = pair.master.try_clone_reader().map_err(io::Error::other)?;
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let reader_thread = thread::spawn(move || {
        let mut buf = [0u8; 8192];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
        let _ = tx.send(Vec::new()); // EOF sentinel
    });

    let started = Instant::now();
    let mut last = started;
    let mut stdout = io::stdout().lock();

    // Drain session output until child exit + quiet period.
    let status = child.wait()?;
    let code = status.exit_code();
    let deadline = Instant::now() + Duration::from_millis(500);
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(chunk) => {
                if chunk.is_empty() {
                    break; // EOF
                }
                let now = Instant::now();
                session.emit(&chunk, now.duration_since(last), &mut stdout);
                last = now;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if Instant::now() >= deadline {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(pair.master);
    let _ = stdin_thread.join();
    let _ = reader_thread.join();

    session.out.write_all(footer_line(code).as_bytes())?;
    session.out.flush()?;
    if let Some(f) = session.log_io.as_mut() {
        f.write_all(footer_line(code).as_bytes())?;
        f.flush()?;
    }

    if opts.return_code {
        Ok(code)
    } else {
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_formats_command_and_marker() {
        let h = header_line(Some("echo hi"), false);
        assert!(h.starts_with("Script started on 20"));
        assert!(h.contains("[COMMAND=\"echo hi\" <not executed on terminal>]\n"));
        let h2 = header_line(None, false);
        assert!(h2.contains("[<not executed on terminal>]"));
        assert!(!h2.contains("  <")); // single space join only
        let h3 = header_line(Some("ls"), true);
        assert!(h3.contains("[COMMAND=\"ls\"]"));
        assert!(!h3.contains("not executed"));
    }

    #[test]
    fn footer_has_exit_code() {
        let f = footer_line(3);
        assert!(f.starts_with('\n'));
        assert!(f.contains("Script done on 20"));
        assert!(f.contains("[COMMAND_EXIT_CODE=\"3\"]\n"));
    }

    #[test]
    fn timing_record_format() {
        assert_eq!(
            timing_record(Duration::from_micros(1500), 12),
            "0.001500 12\n"
        );
    }

    #[test]
    fn parse_basic_args() {
        let a: Vec<String> = ["-q", "-c", "echo hi", "out.log"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let o = parse_args(&a).unwrap();
        assert_eq!(o.command.as_deref(), Some("echo hi"));
        assert_eq!(o.typescript, PathBuf::from("out.log"));
        assert!(o.quiet && !o.return_code);
    }

    #[test]
    fn parse_bundled_shorts() {
        let a: Vec<String> = ["-qec", "exit 3"].iter().map(|s| s.to_string()).collect();
        let o = parse_args(&a).unwrap();
        assert!(o.quiet && o.return_code);
        assert_eq!(o.command.as_deref(), Some("exit 3"));
    }

    #[test]
    fn parse_long_equals_and_files() {
        let a: Vec<String> = [
            "--command=ls",
            "--log-in=/tmp/i",
            "--log-out=/tmp/o",
            "--log-io=/tmp/b",
            "--log-timing=/tmp/t",
            "--echo=never",
            "--return",
            "--flush",
            "pos.log",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let o = parse_args(&a).unwrap();
        assert_eq!(o.command.as_deref(), Some("ls"));
        assert_eq!(o.log_in, Some(PathBuf::from("/tmp/i")));
        assert_eq!(o.log_out, Some(PathBuf::from("/tmp/o")));
        assert_eq!(o.log_io, Some(PathBuf::from("/tmp/b")));
        assert_eq!(o.timing, Some(PathBuf::from("/tmp/t")));
        assert_eq!(o.echo, Echo::Never);
        assert!(o.return_code && o.flush);
        assert_eq!(o.typescript, PathBuf::from("pos.log"));
    }

    #[test]
    fn parse_errors() {
        assert!(parse_args(&["--bogus".to_string()]).is_err());
        assert!(parse_args(&["-c".to_string()]).is_err()); // missing arg
        assert!(parse_args(&["a".to_string(), "b".to_string()]).is_err()); // 2 positionals
        assert!(parse_args(&["--echo=bogus".to_string()]).is_err());
    }

    #[test]
    fn help_is_usage_error_channel() {
        let r = parse_args(&["--help".to_string()]);
        assert_eq!(r.unwrap_err(), USAGE);
    }
}
