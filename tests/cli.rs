// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_emits_layout_fstab_and_rejects_traversal() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-btrfs");
    let uuid = "12345678-1234-1234-1234-123456789abc";

    // Act
    let layout = Command::new(bin).arg("layout").output().expect("layout");
    let fstab = Command::new(bin)
        .args(["fstab", uuid])
        .output()
        .expect("fstab");
    let bad_uuid = Command::new(bin)
        .args(["fstab", "not-a-uuid"])
        .output()
        .expect("bad uuid");
    let snap = Command::new(bin)
        .args(["snapshot-cmd", "/", "/.snapshots/2026-12-19", "--readonly"])
        .output()
        .expect("snap");
    let bad_snap = Command::new(bin)
        .args(["snapshot-cmd", "/../etc", "/.snapshots/x"])
        .output()
        .expect("bad snap");

    // Assert
    assert!(String::from_utf8_lossy(&layout.stdout).contains("@snapshots"));
    assert!(String::from_utf8_lossy(&fstab.stdout).contains("compress=zstd:3"));
    assert!(!bad_uuid.status.success());
    assert_eq!(
        String::from_utf8_lossy(&snap.stdout).trim(),
        "btrfs subvolume snapshot -r / /.snapshots/2026-12-19"
    );
    assert!(!bad_snap.status.success());
}
