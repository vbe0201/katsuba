use std::process::Command;

use clap::ValueEnum;
use clap_complete::Shell;

#[test]
fn generates_completions_for_each_shell() {
    for shell in Shell::value_variants() {
        let output = Command::new(env!("CARGO_BIN_EXE_katsuba"))
            .env("SHELL", "/bin/unknown")
            .arg("completions")
            .arg(shell.to_string())
            .output()
            .unwrap();

        assert!(output.status.success(), "{shell}: {output:?}");
        let script = String::from_utf8(output.stdout).unwrap();
        assert!(script.contains("katsuba"));
        assert!(script.contains("unpack"));
    }
}

#[test]
fn detects_the_shell_from_the_environment() {
    let output = Command::new(env!("CARGO_BIN_EXE_katsuba"))
        .env("SHELL", "/bin/zsh")
        .arg("completions")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(output.stdout.starts_with(b"#compdef katsuba"));
}

#[test]
fn rejects_an_unknown_shell_without_writing_a_script() {
    let output = Command::new(env!("CARGO_BIN_EXE_katsuba"))
        .env("SHELL", "/bin/unknown")
        .arg("completions")
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("katsuba completions <SHELL>"));
}
