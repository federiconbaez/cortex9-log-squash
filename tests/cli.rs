//! Extremo a extremo sobre el binario: formatos, stdin, `--squash` y códigos de salida.
mod support;
use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_log-squash"))
}

fn write_tmp(name: &str, lines: &[String]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("log-squash-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, lines.join("\n")).unwrap();
    p
}

#[test]
fn json_and_exit_codes() {
    let s = &support::gen::scenarios()[0];
    let red = write_tmp("red.log", &s.lines);
    let green = write_tmp("green.log", &s.green);
    let out = bin()
        .arg(&red)
        .args(["--format", "json", "--baseline"])
        .arg(&green)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["input_lines"].as_u64().unwrap() as usize, s.lines.len());
    assert!(v["highlights"][0]["text"]
        .as_str()
        .unwrap()
        .contains(s.marker));
    assert!(v["highlights"][0]["novel"].as_bool().unwrap());

    let gate = bin()
        .arg(&red)
        .arg("--baseline")
        .arg(&green)
        .arg("--fail-if-new")
        .output()
        .unwrap();
    assert_eq!(gate.status.code(), Some(2));
    let same = bin()
        .arg(&green)
        .arg("--baseline")
        .arg(&green)
        .arg("--fail-if-new")
        .output()
        .unwrap();
    assert_eq!(same.status.code(), Some(0));
    let missing = bin().arg("/no/existe.log").output().unwrap();
    assert_eq!(missing.status.code(), Some(1));
    let bad = bin().arg(&red).args(["--threshold", "2"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(1));
}

#[test]
fn stdin_and_squash() {
    let mut input = String::new();
    for i in 0..300 {
        input.push_str(&format!("   Compiling crate{i} v0.{i}.0\n"));
    }
    input.push_str("error: linking with `cc` failed: exit status: 1\n");
    let mut child = bin()
        .args(["-", "--squash"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 3, "{text}");
    assert!(text.contains("⋮ ×299 similares"));
    assert!(text.contains("linking with"));
}
