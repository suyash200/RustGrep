use assert_cmd::Command;
use predicates::prelude::*;
use std::io::Write;
use tempfile::NamedTempFile;

/// Helper to create a temporary file populated with arbitrary bytes
fn create_temp_file(content: &[u8]) -> NamedTempFile {
    let mut file = NamedTempFile::new().expect("failed to create temp file");
    file.write_all(content).expect("failed to write temp data");
    file.flush().expect("failed to flush temp file");
    file
}

#[test]
fn cli_match_found_exits_0_and_prints_lines() {
    let file = create_temp_file(b"apple pie\nbanana split\napple cider\n");

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(["apple", file.path().to_str().unwrap()])
        .assert()
        .code(0)
        .stdout(predicate::eq("1: apple pie\n3: apple cider\n"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn cli_no_matches_exits_1_with_empty_output() {
    let file = create_temp_file(b"apple pie\nbanana split\n");

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(["strawberry", file.path().to_str().unwrap()])
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::is_empty());
}

#[test]
fn cli_ignore_case_flag_works() {
    let file = create_temp_file(b"Error: disk full\nINFO: ok\nERROR: timeout\n");

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(["-i", "error", file.path().to_str().unwrap()])
        .assert()
        .code(0)
        .stdout(predicate::eq("1: Error: disk full\n3: ERROR: timeout\n"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn cli_binary_file_with_invalid_utf8_matches_cleanly() {
    let binary_data = b"\x89PNG\r\n\x1a\n\xff\xfeSECRET_KEY=12345\x00\n\x80\x81junk\n";
    let file = create_temp_file(binary_data);

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
       .args([r"SECRET_KEY=\d+", file.path().to_str().unwrap()])
        .assert()
        .code(0)
        .stdout(predicate::eq(
            b"3: \xff\xfeSECRET_KEY=12345\x00\n".as_slice(),
        ))
        .stderr(predicate::str::is_empty());
}

#[test]
fn cli_missing_file_exits_2_with_stderr_message() {
    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(["pattern", "non_existent_file_12345.txt"])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains(
            "Problem opening file 'non_existent_file_12345.txt'",
        ));
}

#[test]
fn cli_invalid_regex_exits_2_with_stderr_message() {
    let file = create_temp_file(b"some sample text\n");

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(["(unclosed_group", file.path().to_str().unwrap()])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains(
            "Invalid regex pattern '(unclosed_group'",
        ));
}

#[test]
fn cli_missing_required_arguments_prints_clap_usage_to_stderr() {
    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .assert()
        .failure()
        .stderr(predicate::str::contains("Usage:"));
}
