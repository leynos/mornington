//! Contracts for this repository's Dependabot update configuration.
//!
//! The configuration is parsed, so the assertions hold for any formatting.

use std::fmt;

use serde::{
    Deserialize,
    Deserializer,
    de::{MapAccess, Visitor},
};

/// The Dependabot configuration under contract.
const DEPENDABOT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/.github/dependabot.yml"
));
/// The root Rust manifest that the Cargo entry must cover.
const CARGO_MANIFEST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));

/// The parsed `dependabot.yml`.
#[derive(Deserialize)]
struct Config {
    /// One entry per owned ecosystem.
    updates: Vec<Update>,
}

/// One `updates` entry.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Update {
    /// The ecosystem this entry updates.
    package_ecosystem: String,
    /// The directory the entry covers.
    directory: String,
    /// The update cadence.
    schedule: Schedule,
    /// The labels applied to the entry's pull requests.
    labels: Vec<String>,
    /// The groups, in the order Dependabot applies them.
    groups: Groups,
}

/// The update cadence.
#[derive(Deserialize)]
struct Schedule {
    /// How often Dependabot runs.
    interval: String,
    /// The weekday, set for weekly schedules.
    day: Option<String>,
    /// The time of day, set for weekly schedules.
    time: Option<String>,
    /// The time zone of `time`.
    timezone: Option<String>,
}

/// One Dependabot group.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Group {
    /// The dependency name patterns the group matches.
    patterns: Vec<String>,
    /// The update types the group accepts; empty means all.
    #[serde(default)]
    update_types: Vec<String>,
}

/// Groups keyed by name, keeping the file's order because order is precedence.
struct Groups(Vec<(String, Group)>);

/// Collects mapping entries in document order.
struct Ordered;

impl<'de> Visitor<'de> for Ordered {
    type Value = Groups;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a mapping of group names to groups")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Groups, A::Error> {
        let mut groups = Vec::new();
        while let Some(entry) = map.next_entry::<String, Group>()? {
            groups.push(entry);
        }
        Ok(Groups(groups))
    }
}

impl<'de> Deserialize<'de> for Groups {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Ordered)
    }
}

/// Parses the Dependabot configuration.
fn config() -> Result<Config, String> {
    serde_saphyr::from_str(DEPENDABOT).map_err(|error| format!("dependabot.yml: {error}"))
}

/// The toolchain entry runs weekly on Thursday after the nightly is published;
/// every other entry runs daily.
fn check_schedule(schedule: &Schedule, ecosystem: &str) -> Result<(), String> {
    if ecosystem == "rust-toolchain" {
        let thursday = schedule.interval == "weekly"
            && schedule.day.as_deref() == Some("thursday")
            && schedule.timezone.as_deref() == Some("Etc/UTC");
        if !thursday {
            return Err(format!(
                "Dependabot {ecosystem} must run weekly on Thursday in Etc/UTC"
            ));
        }
        // The nightly is published by about 01:15 UTC, so an earlier run would
        // pick up Wednesday's. Start times are spread across repositories, so
        // the exact time is not pinned.
        if schedule.time.as_deref().is_none_or(|time| time < "02:00") {
            return Err(format!(
                "Dependabot {ecosystem} must start at 02:00 UTC or later"
            ));
        }
    } else if schedule.interval != "daily" {
        return Err(format!("Dependabot {ecosystem} must run daily"));
    }
    Ok(())
}

/// Checks one entry: rooted, scheduled, canonically labelled, catch-all last.
fn check_entry(configured: &Update, ecosystem: &str) -> Result<(), String> {
    if configured.directory != "/" {
        return Err(format!(
            "Dependabot {ecosystem} must cover the repository root"
        ));
    }
    check_schedule(&configured.schedule, ecosystem)?;
    if configured.labels != ["dependencies", ecosystem] {
        return Err(format!(
            "Dependabot {ecosystem} must retain its canonical labels"
        ));
    }
    check_catch_all(&configured.groups, ecosystem)
}

/// The last group is the minor-and-patch catch-all over every dependency.
fn check_catch_all(groups: &Groups, ecosystem: &str) -> Result<(), String> {
    let Some((name, catch_all)) = groups.0.last() else {
        return Err(format!("Dependabot {ecosystem} has no groups"));
    };
    if name != "minor-and-patch" {
        return Err(format!(
            "Dependabot {ecosystem} must end with the minor-and-patch catch-all"
        ));
    }
    if catch_all.patterns != ["*"] || catch_all.update_types != ["minor", "patch"] {
        return Err(format!(
            "Dependabot {ecosystem} must keep the catch-all on minor and patch updates"
        ));
    }
    Ok(())
}

/// Every owned ecosystem is daily, rooted, and ends with the permitted catch-all.
#[test]
fn dependabot_entries_cover_the_root_with_daily_minor_and_patch_updates() -> Result<(), String> {
    if !CARGO_MANIFEST.contains("[package]") {
        return Err("this contract applies only while Cargo.toml remains the Rust root".to_owned());
    }
    let config = config()?;
    for ecosystem in ["github-actions", "cargo", "rust-toolchain"] {
        let Some(configured) = config
            .updates
            .iter()
            .find(|update| update.package_ecosystem == ecosystem)
        else {
            return Err(format!("Dependabot has no {ecosystem} entry"));
        };
        check_entry(configured, ecosystem)?;
    }
    Ok(())
}

/// Builds a schedule from its parts.
fn schedule(interval: &str, day: Option<&str>, time: Option<&str>, zone: Option<&str>) -> Schedule {
    Schedule {
        interval: interval.to_owned(),
        day: day.map(str::to_owned),
        time: time.map(str::to_owned),
        timezone: zone.map(str::to_owned),
    }
}

#[test]
fn the_toolchain_schedule_accepts_only_weekly_thursday_from_two_utc() {
    for time in ["02:00", "07:10"] {
        let thursday = schedule("weekly", Some("thursday"), Some(time), Some("Etc/UTC"));
        assert!(
            check_schedule(&thursday, "rust-toolchain").is_ok(),
            "the Thursday {time} Etc/UTC schedule was rejected for rust-toolchain"
        );
    }

    let wrong = [
        schedule("daily", None, None, None),
        schedule("weekly", Some("friday"), Some("09:00"), Some("Etc/UTC")),
        schedule("weekly", Some("thursday"), Some("00:30"), Some("Etc/UTC")),
        schedule("weekly", Some("thursday"), None, Some("Etc/UTC")),
        schedule(
            "weekly",
            Some("thursday"),
            Some("09:00"),
            Some("Europe/London"),
        ),
        schedule("weekly", Some("thursday"), Some("09:00"), None),
        schedule("weekly", None, None, None),
    ];
    for candidate in &wrong {
        assert!(
            check_schedule(candidate, "rust-toolchain").is_err(),
            "accepted a schedule that is not Thursday from 02:00 Etc/UTC"
        );
    }
}

#[test]
fn the_other_ecosystems_stay_daily() {
    let daily = schedule("daily", None, None, None);
    let weekly = schedule("weekly", Some("thursday"), Some("09:00"), Some("Etc/UTC"));
    for ecosystem in ["github-actions", "cargo"] {
        assert!(
            check_schedule(&daily, ecosystem).is_ok(),
            "{ecosystem} was rejected for running daily"
        );
        assert!(
            check_schedule(&weekly, ecosystem).is_err(),
            "{ecosystem} was accepted on a weekly schedule"
        );
    }
}
