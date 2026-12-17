// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Rendering a schedule as its table by age.

use greenbook::load_schedule;
use greenbook::render::{rows, to_markdown, to_text};
use std::path::PathBuf;

fn schedule(name: &str) -> greenbook::Schedule {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../conformance/rules")
        .join(name);
    load_schedule(&path).unwrap()
}

#[test]
fn rows_are_ordered_by_age_and_doses_sharing_an_age_share_a_row() {
    let rows = rows(&schedule("schedule-test-cohorts.toml"));
    let ages: Vec<&str> = rows.iter().map(|r| r.age.as_str()).collect();
    assert_eq!(ages, ["12 months", "18 months", "3 years 4 months"]);

    let at_one: Vec<&str> = rows[0].doses.iter().map(|d| d.vaccine.as_str()).collect();
    assert_eq!(at_one, ["MMR (first dose)", "Hib/MenC"]);
}

#[test]
fn birth_cohorts_windows_and_diseases_are_shown() {
    let rows = rows(&schedule("schedule-test-cohorts.toml"));
    let mmr_at_18_months = &rows[1].doses[0];
    assert_eq!(mmr_at_18_months.vaccine, "MMR (second dose)");
    assert_eq!(mmr_at_18_months.conditions, ["born on or after 2024-07-01"]);
    assert_eq!(
        mmr_at_18_months.window.as_deref(),
        Some("at least 4 weeks after the previous dose")
    );
    assert_eq!(mmr_at_18_months.diseases, ["Measles", "Mumps", "Rubella"]);
    assert_eq!(rows[0].doses[1].conditions, ["born before 2024-07-01"]);
}

#[test]
fn eligibility_by_sex_is_described() {
    let rows = rows(&schedule("schedule-test-sex.toml"));
    let conditions: Vec<String> = rows[0]
        .doses
        .iter()
        .map(|d| d.conditions.join("; "))
        .collect();
    assert_eq!(
        conditions,
        [
            "girls only",
            "boys only",
            "girls, and boys born on or after 2006-09-01"
        ]
    );
}

#[test]
fn text_and_markdown_name_the_schedule_and_its_source() {
    let s = schedule("schedule-test-cohorts.toml");
    let text = to_text(&s);
    assert!(text.starts_with("XX routine immunisation schedule from 2020-01-01\nSource: Synthetic conformance schedule\n"));
    assert!(text.contains("3 years 4 months  MMR (second dose)"));

    let markdown = to_markdown(&s);
    assert!(markdown.contains("| Age | Vaccine | Diseases protected against | Window | For |"));
    assert!(markdown.contains("| 18 months | MMR (second dose) | Measles, Mumps, Rubella |"));
}
