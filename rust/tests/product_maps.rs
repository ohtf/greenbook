// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Product maps are dated versions, selected by the evaluation date, and they
//! load strictly.

use chrono::NaiveDate;
use greenbook::{load_product_map, load_product_map_versions, product_map_for_date, ScheduleError};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(test_name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "greenbook-maps-{test_name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_map(dir: &Path, coding: &str, valid_from: &str, extra_header: &str, class: &str) {
    let body = format!(
        r#"coding_system = "{coding}"
valid_from = "{valid_from}"
{extra_header}

[[product]]
code = "1"
display = "Example vaccine"
product_class = "{class}"
antigens = ["example"]
"#
    );
    fs::write(
        dir.join(format!("product-map-uk-{coding}-{valid_from}.toml")),
        body,
    )
    .unwrap();
}

fn d(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

#[test]
fn selects_the_version_in_force_on_the_date() {
    let dir = temp_dir("select");
    write_map(&dir, "test", "2020-01-01", "", "Old");
    write_map(&dir, "test", "2023-01-01", "", "New");
    write_map(&dir, "other", "2010-01-01", "", "Other");

    let versions = load_product_map_versions(&dir, "UK", "test").unwrap();
    assert_eq!(versions.len(), 2, "other coding systems are ignored");
    assert_eq!(versions[0].effective_to, Some(d("2023-01-01")));

    let old = product_map_for_date(&versions, d("2022-12-31")).unwrap();
    assert_eq!(old.map.class_for("1"), Some("Old"));
    let new = product_map_for_date(&versions, d("2023-01-01")).unwrap();
    assert_eq!(new.map.class_for("1"), Some("New"));
}

#[test]
fn a_date_before_every_version_is_an_error() {
    let dir = temp_dir("before");
    write_map(&dir, "test", "2020-01-01", "", "Old");
    let versions = load_product_map_versions(&dir, "UK", "test").unwrap();
    match product_map_for_date(&versions, d("2019-12-31")).unwrap_err() {
        ScheduleError::NoProductMapForDate { date, .. } => assert_eq!(date, "2019-12-31"),
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn a_gap_between_versions_is_an_error() {
    let dir = temp_dir("gap");
    write_map(
        &dir,
        "test",
        "2020-01-01",
        "valid_to = \"2020-12-31\"",
        "Old",
    );
    write_map(&dir, "test", "2022-01-01", "", "New");
    let versions = load_product_map_versions(&dir, "UK", "test").unwrap();
    assert!(product_map_for_date(&versions, d("2021-06-01")).is_err());
}

#[test]
fn overlapping_versions_are_an_error() {
    let dir = temp_dir("overlap");
    write_map(
        &dir,
        "test",
        "2020-01-01",
        "valid_to = \"2023-06-30\"",
        "Old",
    );
    write_map(&dir, "test", "2023-01-01", "", "New");
    match load_product_map_versions(&dir, "UK", "test").unwrap_err() {
        ScheduleError::OverlappingProductMapVersions { first, second, .. } => {
            assert_eq!(
                (first.as_str(), second.as_str()),
                ("2020-01-01", "2023-01-01")
            );
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn no_versions_for_the_coding_system_is_an_error() {
    let dir = temp_dir("none");
    write_map(&dir, "other", "2020-01-01", "", "Other");
    assert!(matches!(
        load_product_map_versions(&dir, "UK", "test").unwrap_err(),
        ScheduleError::NoProductMaps { .. }
    ));
}

#[test]
fn a_product_code_listed_twice_is_an_error() {
    let dir = temp_dir("duplicate-code");
    let path = dir.join("map.toml");
    fs::write(
        &path,
        r#"coding_system = "test"
valid_from = "2020-01-01"

[[product]]
code = "1"
display = "A"
product_class = "A"
antigens = []

[[product]]
code = "1"
display = "B"
product_class = "B"
antigens = []
"#,
    )
    .unwrap();
    match load_product_map(&path).unwrap_err() {
        ScheduleError::InvalidProductMap { reason, .. } => {
            assert!(reason.contains("listed twice"), "{reason}")
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn an_unknown_key_or_a_missing_valid_from_is_an_error() {
    let dir = temp_dir("strict");
    let unknown = dir.join("unknown.toml");
    fs::write(
        &unknown,
        "coding_system = \"test\"\nvalid_from = \"2020-01-01\"\nvalid_form = \"2021-01-01\"\n",
    )
    .unwrap();
    assert!(matches!(
        load_product_map(&unknown).unwrap_err(),
        ScheduleError::Toml(_)
    ));

    let missing = dir.join("missing.toml");
    fs::write(&missing, "coding_system = \"test\"\n").unwrap();
    assert!(matches!(
        load_product_map(&missing).unwrap_err(),
        ScheduleError::Toml(_)
    ));
}

#[test]
fn the_repository_rules_have_one_uk_snomed_map_in_force_today() {
    let rules = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let versions = load_product_map_versions(&rules, "UK", "snomed-uk-dm").unwrap();
    assert!(product_map_for_date(&versions, d("2006-11-01")).is_ok());
    assert!(product_map_for_date(&versions, d("2026-12-12")).is_ok());
}
