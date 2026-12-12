// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Output to a pipe that the reader has closed, as in `greenbook ... | head`,
//! ends the process quietly rather than with a panic.

#[cfg(unix)]
#[test]
fn a_closed_pipe_ends_output_without_a_panic() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;

    let rules = concat!(env!("CARGO_MANIFEST_DIR"), "/../rules");
    let (reader, writer) = std::io::pipe().expect("create a pipe");
    // Close the reading end before the command starts, so its first write
    // meets a closed pipe whatever the timing.
    drop(reader);

    let output = Command::new(env!("CARGO_BIN_EXE_greenbook"))
        .args(["versions", rules])
        .stdout(writer)
        .output()
        .expect("run greenbook versions");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("panicked"), "greenbook panicked: {stderr}");
    assert_eq!(
        output.status.signal(),
        Some(13),
        "expected SIGPIPE, got {:?}",
        output.status
    );
}
