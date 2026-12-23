//! `encrust serve` driven through a pipe, as a script drives it (ADR 0465).

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::support::*;

#[test]
fn a_run_asked_down_a_pipe_that_ends_is_answered_whole() {
    let model = write_box_stl("serve-piped", 20.0, 12, 0);
    let asked = json!({
        "id": 1,
        "args": ["estimate", model, "--standard-machine", "--hollow", "2"],
    });
    let mut serve = Command::new(env!("CARGO_BIN_EXE_encrust"))
        .arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the encrust binary runs");
    let mut input = serve.stdin.take().expect("a pipe to it");
    writeln!(input, "{asked}").expect("it reads its input");
    drop(input);

    let output = serve.wait_with_output().expect("it ends with its input");

    let answer: Value = serde_json::from_slice(&output.stdout).expect("one line of JSON");
    assert_eq!(answer["exit_code"], 0, "{answer}");
}
