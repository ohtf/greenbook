// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every usual way of asking for the version prints it.

use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_greenbook"))
        .args(args)
        .output()
        .expect("run greenbook");
    assert!(
        output.status.success(),
        "greenbook {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("output is utf8")
}

#[test]
fn every_version_form_prints_the_version() {
    let expected = format!("greenbook {}\n", env!("CARGO_PKG_VERSION"));
    for args in [
        &["version"][..],
        &["version", "--format", "text"],
        &["--version"],
        &["-V"],
        &["-v"],
        &["-version"],
    ] {
        assert_eq!(run(args), expected, "greenbook {args:?}");
    }
}

#[test]
fn version_json_has_name_and_version() {
    let out = run(&["version", "--format", "json"]);
    let json: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
    assert_eq!(json["name"], "greenbook");
    assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
}
