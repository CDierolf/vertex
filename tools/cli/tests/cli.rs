//! Runs the built `vertex` binary as a user would.
//!
//! The statuses are those of `docs/specification/language-v0.1.md` section 6.3.

use std::process::{Command, Output, Stdio};

fn vertex(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vertex"))
        .args(args)
        .output()
        .expect("the vertex binary should start")
}

#[test]
fn no_arguments_is_a_usage_error_with_status_2() {
    let output = vertex(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        output.stdout.is_empty(),
        "nothing belongs on standard output"
    );
    let stderr = String::from_utf8(output.stderr).expect("usage text is UTF-8");
    assert!(
        stderr.contains("vertex build <source> -o <output>"),
        "{stderr}"
    );
    assert!(stderr.contains("vertex check <source>"), "{stderr}");
}

#[test]
fn a_command_reports_the_missing_pipeline_with_status_3() {
    let output = vertex(&["check", "does-not-matter.vtx"]);

    assert_eq!(output.status.code(), Some(3));
    assert!(
        output.stdout.is_empty(),
        "nothing belongs on standard output"
    );
    let stderr = String::from_utf8(output.stderr).expect("the message is UTF-8");
    assert!(stderr.starts_with("vertex: internal error:"), "{stderr}");
}

#[test]
fn a_reader_that_has_gone_does_not_change_the_status() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vertex"))
        .stderr(Stdio::piped())
        .spawn()
        .expect("the vertex binary should start");
    // Close the read end before the child writes its usage text, so that the
    // write fails. If the child wins the race the write succeeds instead;
    // the status must be 2 either way.
    drop(child.stderr.take());

    let status = child.wait().expect("the child should exit");

    assert_eq!(status.code(), Some(2));
}
