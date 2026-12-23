// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The schedule loader is strict: a misspelt or retired key, an empty `accepts`
//! list, or a class listed twice is an error, never silently ignored.

use greenbook::{load_schedule, ScheduleError};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn write_temp(test_name: &str, body: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "greenbook-{test_name}-{}-{nanos}.toml",
        std::process::id()
    ));
    fs::write(&path, body).unwrap();
    path
}

/// A minimal valid schedule with one series, whose identifying lines are
/// replaced by `series_lines`.
fn schedule_with(series_lines: &str) -> String {
    format!(
        r#"
[jurisdiction]
country = "XX"
schedule_authority = "Test"
product_coding_system = "test"
language = "en-GB"

[schedule]
valid_from = "2020-01-01"
source_document = "Synthetic"
source_url = "https://example.test/"

[[series]]
id = "example"
display_name = "Example"
description = "Synthetic series."
{series_lines}
antigens = ["example"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "8 weeks"

[[antigen]]
id = "example"
display_name = "Example"
snomed_concept = "1"
"#
    )
}

#[test]
fn accepts_a_valid_series() {
    let path = write_temp(
        "valid",
        &schedule_with("programme = \"example\"\naccepts = [\"A\", \"B\"]"),
    );
    let schedule = load_schedule(&path).unwrap();
    assert_eq!(schedule.series[0].accepts, vec!["A", "B"]);
}

#[test]
fn rejects_the_retired_product_class_key() {
    let path = write_temp(
        "retired-key",
        &schedule_with("programme = \"example\"\naccepts = [\"A\"]\nproduct_class = \"A\""),
    );
    match load_schedule(&path).unwrap_err() {
        ScheduleError::Toml(e) => assert!(e.to_string().contains("product_class"), "{e}"),
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_an_empty_accepts_list() {
    let path = write_temp(
        "empty-accepts",
        &schedule_with("programme = \"example\"\naccepts = []"),
    );
    match load_schedule(&path).unwrap_err() {
        ScheduleError::InvalidSeries { series, reason } => {
            assert_eq!(series, "example");
            assert!(reason.contains("no product class"), "{reason}");
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_a_class_listed_twice() {
    let path = write_temp(
        "duplicate-accepts",
        &schedule_with("programme = \"example\"\naccepts = [\"A\", \"A\"]"),
    );
    match load_schedule(&path).unwrap_err() {
        ScheduleError::InvalidSeries { reason, .. } => {
            assert!(reason.contains("more than once"), "{reason}")
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_a_missing_programme() {
    let path = write_temp("missing-programme", &schedule_with("accepts = [\"A\"]"));
    match load_schedule(&path).unwrap_err() {
        ScheduleError::Toml(e) => assert!(e.to_string().contains("programme"), "{e}"),
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_an_empty_birth_cohort() {
    let body = schedule_with("programme = \"example\"\naccepts = [\"A\"]").replace(
        "population = \"all\"",
        "population = \"all\"\nborn_on_or_after = \"2024-07-01\"\nborn_before = \"2024-07-01\"",
    );
    let path = write_temp("empty-cohort", &body);
    match load_schedule(&path).unwrap_err() {
        ScheduleError::InvalidSeries { reason, .. } => {
            assert!(reason.contains("birth cohort is empty"), "{reason}")
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_an_unknown_key_on_a_dose_condition() {
    let body = schedule_with("programme = \"example\"\naccepts = [\"A\"]").replace(
        "target_age = \"8 weeks\"",
        "target_age = \"8 weeks\"\n\n[series.dose.eligibility]\nborn_after = \"2024-07-01\"",
    );
    let path = write_temp("dose-condition-key", &body);
    match load_schedule(&path).unwrap_err() {
        ScheduleError::Toml(e) => assert!(e.to_string().contains("born_after"), "{e}"),
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_a_school_year_after_year_13() {
    let path = write_temp(
        "school-year",
        &schedule_with("programme = \"example\"\naccepts = [\"A\"]\nschool_year = 14"),
    );
    match load_schedule(&path).unwrap_err() {
        ScheduleError::InvalidSeries { reason, .. } => {
            assert!(reason.contains("school_year"), "{reason}")
        }
        other => panic!("unexpected error: {other}"),
    }
}
