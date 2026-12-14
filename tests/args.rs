//! Argument parsing edge cases exercised through the compiled binary.

use std::fs;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crc"))
        .args(args)
        .output()
        .expect("run crc")
}

#[test]
fn help_prints_usage_and_succeeds() {
    let output = run(&["--help"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("usage: crc"));
}

#[test]
fn algorithm_name_is_case_insensitive() {
    let mut path = std::env::temp_dir();
    path.push(format!("crc-case-{}.bin", std::process::id()));
    fs::write(&path, b"123456789").expect("write fixture");
    let output = run(&["--algo", "CRC32", path.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("cbf43926"));
    fs::remove_file(path).ok();
}
