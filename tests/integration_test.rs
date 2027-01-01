// SPDX-License-Identifier: GPL-3.0-or-later
use std::process::Command;

#[test]
fn cli_layout_version_and_commands_behave_deterministically() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-btrfs");

    // Act
    let ver = Command::new(bin)
        .arg("--version")
        .output()
        .expect("version");
    let layout = Command::new(bin)
        .args(["layout", "--json"])
        .output()
        .expect("layout");
    let scrub = Command::new(bin)
        .args(["scrub-cmd", "/", "--dry-run", "--json"])
        .output()
        .expect("scrub");
    let bal = Command::new(bin)
        .args(["balance-cmd", "/", "--dusage", "25", "--json"])
        .output()
        .expect("balance");
    let bad = Command::new(bin)
        .args(["fstab", "bad-uuid"])
        .output()
        .expect("bad uuid");

    // Assert
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("sigmaos-btrfs"));
    assert!(layout.status.success());
    assert!(String::from_utf8_lossy(&layout.stdout).contains("\"@snapshots\""));
    assert!(scrub.status.success());
    assert!(String::from_utf8_lossy(&scrub.stdout).contains("\"scrub\""));
    assert!(bal.status.success());
    assert!(String::from_utf8_lossy(&bal.stdout).contains("-dusage=25"));
    assert!(!bad.status.success());
}
