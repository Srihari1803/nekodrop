// SPDX-License-Identifier: GPL-2.0-only
// Modified 2026-12-30: restrict unified engine dispatch to AirDrop and support services.
use std::path::Path;
use std::process::ExitCode;

const APPLETS: &[&str] = &[
    "airdrop",
    "service",
    "cli",
];

fn applet_from_argv0(argv0: Option<&str>) -> Option<&'static str> {
    let raw = argv0?;
    let stem = Path::new(raw).file_stem()?.to_str()?;
    match stem.to_ascii_lowercase().as_str() {
        "nekodrop-airdrop" => Some("airdrop"),
        "nekodrop-service" | "nekodrop-service-rs" => Some("service"),
        "nekodrop-cli" => Some("cli"),
        _ => None,
    }
}

fn dispatch(applet: &str, args: Vec<String>) -> Option<ExitCode> {
    match applet {
        "airdrop" => Some(nekodrop_airdrop::cli::run_from_args(args)),
        "service" | "service-rs" => Some(nekodrop_service::run_from_args(args)),
        "cli" => Some(nekodrop_cli::run_from_args(args)),
        _ => None,
    }
}

fn run_all_selftests() -> ExitCode {
    let checks: &[(&str, &[&str])] = &[
        ("airdrop", &["--selftest"]),
        ("service", &["--selftest"]),
        ("cli", &["selftest"]),
    ];
    for (applet, args) in checks {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        let code = dispatch(applet, owned).unwrap_or(ExitCode::FAILURE);
        if code != ExitCode::SUCCESS {
            eprintln!("nekodrop-engine selftest failed in applet: {applet}");
            return code;
        }
    }
    println!(
        "nekodrop-engine selftest: all {} applets passed",
        checks.len()
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let mut raw = std::env::args();
    let argv0 = raw.next();
    let rest: Vec<String> = raw.collect();

    if let Some(applet) = applet_from_argv0(argv0.as_deref()) {
        return dispatch(applet, rest).unwrap_or(ExitCode::FAILURE);
    }

    match rest.first().map(String::as_str) {
        Some("--list") => {
            for a in APPLETS {
                println!("{a}");
            }
            ExitCode::SUCCESS
        }
        Some("--selftest") => run_all_selftests(),
        Some("--help" | "-h") | None => {
            println!(
                "Usage: nekodrop-engine <{}> [args...]\n       nekodrop-engine --selftest | --list",
                APPLETS.join(" | ")
            );
            ExitCode::SUCCESS
        }
        Some(applet) => match dispatch(applet, rest[1..].to_vec()) {
            Some(code) => code,
            None => {
                eprintln!(
                    "nekodrop-engine: unknown applet '{applet}' (expected one of: {})",
                    APPLETS.join(", ")
                );
                ExitCode::from(2)
            }
        },
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_airdrop_and_support_applets() {
        assert_eq!(APPLETS, &["airdrop", "service", "cli"]);
        for name in ["localsend", "mta", "mtav1", "quickshare", "xiaomi", "huaweishare", "flclash-link"] {
            assert!(dispatch(name, vec![]).is_none());
            assert!(applet_from_argv0(Some(&format!("nekodrop-{name}.exe"))).is_none());
        }
        assert_eq!(applet_from_argv0(Some("nekodrop-airdrop.exe")), Some("airdrop"));
    }
}
