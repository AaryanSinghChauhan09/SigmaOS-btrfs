// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
#![warn(missing_docs)]
//! Core Btrfs subvolume layout, fstab rendering, and maintenance command builders.

/// Canonical SigmaOS Btrfs subvolume layout `(subvolume, mountpoint)`.
pub const SUBVOLUMES: &[(&str, &str)] = &[
    ("@", "/"),
    ("@home", "/home"),
    ("@log", "/var/log"),
    ("@pkg", "/var/cache/pkg"),
    ("@snapshots", "/.snapshots"),
];

/// Validate a canonical hyphenated UUID (`8-4-4-4-12` hex).
pub fn valid_uuid(u: &str) -> bool {
    let parts: Vec<&str> = u.split('-').collect();
    let lens = [8, 4, 4, 4, 12];
    parts.len() == 5
        && parts
            .iter()
            .zip(lens.iter())
            .all(|(p, l)| p.len() == *l && p.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Validate an absolute path with no `..` traversal or shell metacharacters.
pub fn valid_path(p: &str) -> bool {
    p.starts_with('/') && !p.contains("..") && !p.contains([' ', '\n', ';', '&', '|', '$', '`'])
}

/// Render zstd-compressed `fstab` entries for `uuid`.
pub fn render_fstab(uuid: &str) -> Result<Vec<String>, String> {
    if !valid_uuid(uuid) {
        return Err(format!("invalid UUID '{uuid}'"));
    }
    Ok(SUBVOLUMES
        .iter()
        .map(|(sv, mp)| {
            format!("UUID={uuid}\t{mp}\tbtrfs\trw,noatime,compress=zstd:3,ssd,subvol={sv}\t0 0")
        })
        .collect())
}

/// Build `btrfs subvolume snapshot` argv.
pub fn snapshot_argv(src: &str, dst: &str, readonly: bool) -> Result<Vec<String>, String> {
    if !valid_path(src) || !valid_path(dst) {
        return Err("paths must be absolute without '..'".to_string());
    }
    let mut argv = vec![
        "btrfs".to_string(),
        "subvolume".to_string(),
        "snapshot".to_string(),
    ];
    if readonly {
        argv.push("-r".to_string());
    }
    argv.push(src.to_string());
    argv.push(dst.to_string());
    Ok(argv)
}

/// Build `btrfs scrub start` argv for `mount`.
pub fn scrub_argv(mount: &str) -> Result<Vec<String>, String> {
    if !valid_path(mount) {
        return Err("mount path must be absolute without '..'".to_string());
    }
    Ok(vec![
        "btrfs".to_string(),
        "scrub".to_string(),
        "start".to_string(),
        mount.to_string(),
    ])
}

/// Build `btrfs balance start` argv for `mount` with `dusage` percentage filter (`0..=100`).
pub fn balance_argv(mount: &str, dusage: u8) -> Result<Vec<String>, String> {
    if !valid_path(mount) {
        return Err("mount path must be absolute without '..'".to_string());
    }
    if dusage > 100 {
        return Err(format!("dusage '{dusage}' must be 0..=100"));
    }
    Ok(vec![
        "btrfs".to_string(),
        "balance".to_string(),
        "start".to_string(),
        format!("-dusage={dusage}"),
        mount.to_string(),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fstab_rejects_bad_uuid_and_renders_subvolumes() {
        // Arrange
        let good = "12345678-1234-1234-1234-1234567890ab";
        // Act
        let lines = render_fstab(good).unwrap();
        let bad = render_fstab("not-a-uuid");
        // Assert
        assert_eq!(lines.len(), SUBVOLUMES.len());
        assert!(lines[0].contains("compress=zstd:3"));
        assert!(bad.is_err());
    }

    #[test]
    fn argv_builders_validate_paths_and_dusage() {
        // Arrange / Act / Assert
        assert!(snapshot_argv("/.snapshots", "/.snapshots/s1", true)
            .unwrap()
            .contains(&"-r".to_string()));
        assert!(snapshot_argv("/../etc", "/tmp/x", false).is_err());
        assert_eq!(
            scrub_argv("/").unwrap(),
            vec!["btrfs", "scrub", "start", "/"]
        );
        assert_eq!(
            balance_argv("/", 50).unwrap(),
            vec!["btrfs", "balance", "start", "-dusage=50", "/"]
        );
        assert!(balance_argv("/", 101).is_err());
    }
}
