//! End to end checks for the compiled crc binary.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn fixture(name: &str, contents: &[u8]) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("crc-fixture-{}-{name}", std::process::id()));
    fs::write(&path, contents).expect("write fixture");
    path
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crc"))
        .args(args)
        .output()
        .expect("run crc")
}

#[test]
fn default_algorithm_is_crc32() {
    let path = fixture("digits.bin", b"123456789");
    let output = run(&[path.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("crc32"));
    assert!(stdout.contains("cbf43926"));
    fs::remove_file(path).ok();
}

#[test]
fn adler32_matches_reference_value() {
    let path = fixture("wiki.bin", b"Wikipedia");
    let output = run(&["--algo", "adler32", path.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("11e60398"));
    fs::remove_file(path).ok();
}

#[test]
fn inline_algorithm_flag_is_accepted() {
    let path = fixture("inline.bin", b"Wikipedia");
    let output = run(&[path.to_str().unwrap(), "--algo=adler32"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("11e60398"));
    fs::remove_file(path).ok();
}

#[test]
fn unknown_algorithm_exits_three() {
    let path = fixture("unknown.bin", b"data");
    let output = run(&["--algo", "md5", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(3));
    fs::remove_file(path).ok();
}

#[test]
fn missing_path_exits_four() {
    let output = run(&["--algo", "crc32"]);
    assert_eq!(output.status.code(), Some(4));
}
