// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-btrfs — Btrfs subvolume layout planner and maintenance CLI.

use std::env;
use std::process::ExitCode;

use sigmaos_btrfs::{balance_argv, render_fstab, scrub_argv, snapshot_argv, SUBVOLUMES};

const USAGE: &str = "usage: sigmaos-btrfs <command> [args] [--json] [--dry-run] [--version]\n\
commands:\n\
  layout                                   print canonical SigmaOS subvolume layout\n\
  fstab <uuid>                             render zstd-compressed fstab entries\n\
  snapshot-cmd <src> <dst> [--readonly]    print btrfs snapshot command\n\
  scrub-cmd <mount>                        print btrfs scrub start command\n\
  balance-cmd <mount> [--dusage <pct>]     print btrfs balance start command";

fn json_escape(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn print_cmd(argv: &[String], json: bool, dry_run: bool) {
    if json {
        let items: Vec<String> = argv.iter().map(|a| json_escape(a)).collect();
        println!("{{\"dry_run\":{},\"argv\":[{}]}}", dry_run, items.join(","));
    } else if dry_run {
        println!("[dry-run] {}", argv.join(" "));
    } else {
        println!("{}", argv.join(" "));
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if matches!(cmd, "-V" | "--version") {
        println!("sigmaos-btrfs {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if matches!(cmd, "-h" | "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let json = args.iter().any(|a| a == "--json");
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let pos: Vec<&str> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(String::as_str)
        .collect();

    match cmd {
        "layout" => {
            if json {
                let items: Vec<String> = SUBVOLUMES
                    .iter()
                    .map(|(sv, mp)| {
                        format!(
                            "{{\"subvolume\":{},\"mountpoint\":{}}}",
                            json_escape(sv),
                            json_escape(mp)
                        )
                    })
                    .collect();
                println!("{{\"subvolumes\":[{}]}}", items.join(","));
            } else {
                for (sv, mp) in SUBVOLUMES {
                    println!("{sv}\t{mp}");
                }
            }
            ExitCode::SUCCESS
        }
        "fstab" => {
            let Some(uuid) = pos.first() else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            match render_fstab(uuid) {
                Ok(lines) => {
                    if json {
                        let items: Vec<String> = lines.iter().map(|l| json_escape(l)).collect();
                        println!("{{\"entries\":[{}]}}", items.join(","));
                    } else {
                        for l in lines {
                            println!("{l}");
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-btrfs: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "snapshot-cmd" => {
            if pos.len() < 2 {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            let ro = args.iter().any(|a| a == "--readonly" || a == "-r");
            match snapshot_argv(pos[0], pos[1], ro) {
                Ok(argv) => {
                    print_cmd(&argv, json, dry_run);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-btrfs: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "scrub-cmd" => {
            let Some(mount) = pos.first() else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            match scrub_argv(mount) {
                Ok(argv) => {
                    print_cmd(&argv, json, dry_run);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-btrfs: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "balance-cmd" => {
            let Some(mount) = pos.first() else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let dusage = args
                .windows(2)
                .find(|w| w[0] == "--dusage")
                .and_then(|w| w[1].parse::<u8>().ok())
                .unwrap_or(50);
            match balance_argv(mount, dusage) {
                Ok(argv) => {
                    print_cmd(&argv, json, dry_run);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-btrfs: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("sigmaos-btrfs: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
