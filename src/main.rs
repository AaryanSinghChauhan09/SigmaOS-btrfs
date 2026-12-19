// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-btrfs — Btrfs subvolume layout planner and mount-option validator.

use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-btrfs <command> [args]\n\
commands:\n\
  layout                                   print canonical SigmaOS subvolume layout\n\
  fstab <uuid>                             render zstd-compressed fstab entries\n\
  snapshot-cmd <src> <dst> [--readonly]    print btrfs snapshot command";

const SUBVOLUMES: &[(&str, &str)] = &[
    ("@", "/"),
    ("@home", "/home"),
    ("@log", "/var/log"),
    ("@pkg", "/var/cache/pkg"),
    ("@snapshots", "/.snapshots"),
];

fn valid_uuid(u: &str) -> bool {
    let parts: Vec<&str> = u.split('-').collect();
    let lens = [8, 4, 4, 4, 12];
    parts.len() == 5
        && parts
            .iter()
            .zip(lens.iter())
            .all(|(p, l)| p.len() == *l && p.chars().all(|c| c.is_ascii_hexdigit()))
}

fn valid_path(p: &str) -> bool {
    p.starts_with('/') && !p.contains("..") && !p.contains([' ', '\n', ';'])
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "layout" => {
            for (sv, mp) in SUBVOLUMES {
                println!("{sv}\t{mp}");
            }
            ExitCode::SUCCESS
        }
        "fstab" => {
            let Some(uuid) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            if !valid_uuid(uuid) {
                eprintln!("sigmaos-btrfs: invalid UUID '{uuid}'");
                return ExitCode::FAILURE;
            }
            for (sv, mp) in SUBVOLUMES {
                println!(
                    "UUID={uuid}\t{mp}\tbtrfs\trw,noatime,compress=zstd:3,ssd,subvol={sv}\t0 0"
                );
            }
            ExitCode::SUCCESS
        }
        "snapshot-cmd" => {
            if args.len() < 3 {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            if !valid_path(&args[1]) || !valid_path(&args[2]) {
                eprintln!("sigmaos-btrfs: paths must be absolute without '..'");
                return ExitCode::FAILURE;
            }
            let ro = if args.iter().any(|a| a == "--readonly" || a == "-r") {
                " -r"
            } else {
                ""
            };
            println!("btrfs subvolume snapshot{ro} {} {}", args[1], args[2]);
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-btrfs: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
