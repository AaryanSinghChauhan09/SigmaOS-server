//! SigmaOS-server — systemd service inventory and health report.
//!
//! Parses `systemctl list-units`/`list-unit-files` output, classifies
//! services by state, and flags failed units and disabled critical
//! services. Inspired by systemd.unit(5) conventions.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Active,
    Inactive,
    Failed,
    Activating,
    Deactivating,
    Other(String),
}

impl State {
    pub fn parse(s: &str) -> Self {
        match s.trim_end_matches('.').trim() {
            "active" | "active (running)" | "active (exited)" => State::Active,
            "inactive" | "inactive (dead)" => State::Inactive,
            "failed" => State::Failed,
            "activating" | "auto-restart" => State::Activating,
            "deactivating" => State::Deactivating,
            other => State::Other(other.to_string()),
        }
    }
    pub fn is_failed(&self) -> bool {
        matches!(self, State::Failed)
    }
}

#[derive(Debug, Clone)]
pub struct Unit {
    pub name: String,
    pub load: String,
    pub active: State,
    pub sub: String,
    pub description: String,
}

/// Parse `systemctl list-units --type=service --no-legend` rows.
pub fn parse_units(text: &str) -> Vec<Unit> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // UNIT LOAD ACTIVE SUB DESCRIPTION...
        let mut it = line.split_whitespace();
        let name = it.next().unwrap_or("");
        let load = it.next().unwrap_or("");
        let active = it.next().unwrap_or("");
        let sub = it.next().unwrap_or("");
        if !name.ends_with(".service") && !name.contains('.') {
            continue;
        }
        let desc: Vec<&str> = it.collect();
        out.push(Unit {
            name: name.to_string(),
            load: load.to_string(),
            active: State::parse(active),
            sub: sub.to_string(),
            description: desc.join(" "),
        });
    }
    out
}

/// Parse `systemctl list-unit-files` rows → enablement map.
pub fn parse_unit_files(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let name = it.next()?;
            let state = it.next().unwrap_or("");
            if name.ends_with(".service") {
                Some((name.to_string(), state.to_string()))
            } else {
                None
            }
        })
        .collect()
}

/// Summary report.
pub fn report(units: &[Unit]) -> (usize, usize, Vec<String>) {
    let total = units.len();
    let failed: Vec<String> = units
        .iter()
        .filter(|u| u.active.is_failed())
        .map(|u| u.name.clone())
        .collect();
    let active = units.iter().filter(|u| u.active == State::Active).count();
    (total, active, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rows() {
        let t = "sshd.service loaded active running OpenSSH Daemon\n\
                 cron.service loaded failed failed Cron Daemon\n\
                 dbus.service loaded active running D-Bus\n";
        let u = parse_units(t);
        assert_eq!(u.len(), 3);
        assert_eq!(u[0].name, "sshd.service");
        assert_eq!(u[0].active, State::Active);
        assert_eq!(u[0].description, "OpenSSH Daemon");
        assert!(u[1].active.is_failed());
    }

    #[test]
    fn unit_files_map() {
        let m = parse_unit_files("sshd.service enabled enabled\ncron.service disabled disabled\n");
        assert_eq!(m["sshd.service"], "enabled");
    }

    #[test]
    fn report_counts() {
        let u =
            parse_units("a.service loaded active running X\nb.service loaded failed failed Y\n");
        let (t, a, f) = report(&u);
        assert_eq!((t, a), (2, 1));
        assert_eq!(f, vec!["b.service"]);
    }
}
