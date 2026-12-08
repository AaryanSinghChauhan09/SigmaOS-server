use server::*;
use std::process::Command;

fn sh(args: &[&str]) -> String {
    Command::new("systemctl")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn main() {
    let units = parse_units(&sh(&[
        "list-units",
        "--type=service",
        "--no-legend",
        "--no-pager",
        "--plain",
    ]));
    let files = parse_unit_files(&sh(&[
        "list-unit-files",
        "--type=service",
        "--no-legend",
        "--no-pager",
    ]));
    let (total, active, failed) = report(&units);
    println!(
        "services: {total} loaded, {active} active, {} failed",
        failed.len()
    );
    for f in &failed {
        println!("  FAILED: {f}");
    }
    let mut states: std::collections::BTreeMap<String, usize> = Default::default();
    for u in &units {
        *states.entry(format!("{:?}", u.active)).or_default() += 1;
    }
    for (s, n) in states {
        println!("  {s}: {n}");
    }
    let disabled: Vec<_> = files
        .iter()
        .filter(|(_, s)| s.contains("disabled"))
        .collect();
    println!(
        "unit-files: {} enabled-state entries, {} disabled",
        files.len(),
        disabled.len()
    );
}
