//! AAA integration tests for the sigmaos-script CLI.

use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_script"))
}

#[test]
fn records_typescript_with_header_footer() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    let ts = d.path().join("session.log");

    // Act
    let out = bin()
        .args(["-q", "-c", "echo sigmaos-test", ts.to_str().unwrap()])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();

    // Assert
    assert!(out.status.success());
    let content = std::fs::read_to_string(&ts).unwrap();
    assert!(content.contains("Script started on 20"));
    assert!(content.contains("[COMMAND=\"echo sigmaos-test\" <not executed on terminal>]"));
    assert!(content.contains("sigmaos-test\r\n")); // pty ONLCR translation
    assert!(content.contains("Script done on 20"));
    assert!(content.contains("[COMMAND_EXIT_CODE=\"0\"]"));
}

#[test]
fn return_flag_propagates_child_exit_code() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    let ts = d.path().join("rc.log");

    // Act
    let out = bin()
        .args(["-qec", "exit 7", ts.to_str().unwrap()])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();

    // Assert
    assert_eq!(out.status.code(), Some(7));
    let content = std::fs::read_to_string(&ts).unwrap();
    assert!(content.contains("COMMAND_EXIT_CODE=\"7\""));
}

#[test]
fn without_return_flag_exit_is_zero() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    let ts = d.path().join("rc2.log");

    // Act
    let out = bin()
        .args(["-q", "-c", "exit 7", ts.to_str().unwrap()])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();

    // Assert
    assert!(out.status.success());
}

#[test]
fn timing_file_records_chunks() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    let ts = d.path().join("t.log");
    let tim = d.path().join("timing.log");

    // Act
    let out = bin()
        .args([
            "-q",
            "-T",
            tim.to_str().unwrap(),
            "-c",
            "echo hi",
            ts.to_str().unwrap(),
        ])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();

    // Assert
    assert!(out.status.success());
    let t = std::fs::read_to_string(&tim).unwrap();
    let line = t.lines().next().unwrap();
    let mut it = line.split_whitespace();
    let delay: f64 = it.next().unwrap().parse().unwrap();
    let bytes: usize = it.next().unwrap().parse().unwrap();
    assert!(delay >= 0.0 && bytes > 0);
}

#[test]
fn log_io_and_log_in_files() {
    // Arrange
    let d = tempfile::tempdir().unwrap();
    let ts = d.path().join("s.log");
    let io_f = d.path().join("io.log");
    let inn = d.path().join("in.log");

    // Act: stdin carries a command for the interactive shell
    let mut child = bin()
        .args([
            "-q",
            "-B",
            io_f.to_str().unwrap(),
            "-I",
            inn.to_str().unwrap(),
            ts.to_str().unwrap(),
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    use std::io::Write;
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"echo io-test\nexit\n")
        .unwrap();
    let status = child.wait().unwrap();

    // Assert
    assert!(status.success());
    let io_content = std::fs::read_to_string(&io_f).unwrap();
    assert!(io_content.contains("Script started on 20"));
    assert!(io_content.contains("io-test"));
    let in_content = std::fs::read_to_string(&inn).unwrap();
    assert!(in_content.contains("echo io-test"));
}
