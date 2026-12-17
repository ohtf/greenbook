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

/// Write a product map with one entry, `example`, whose codelist holds code 1.
fn write_map(dir: &Path, coding: &str, valid_from: &str, extra_header: &str, class: &str) {
    let codelist = format!("codelists/{coding}-{valid_from}-example.codelist");
    let body = format!(
        r#"coding_system = "{coding}"
valid_from = "{valid_from}"
{extra_header}

[[product]]
id = "example"
display = "Example vaccine"
product_class = "{class}"
antigens = ["example"]
generic_products = ["1"]
codelist = "{codelist}"
"#
    );
    fs::write(
        dir.join(format!("product-map-uk-{coding}-{valid_from}.toml")),
        body,
    )
    .unwrap();
    write_codelist(dir, &codelist, &["1 Example vaccine"]);
}

fn write_codelist(dir: &Path, relative: &str, members: &[&str]) {
    let path = dir.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let body = format!("---\nid: test\n---\n\n{}\n", members.join("\n"));
    fs::write(path, body).unwrap();
}

/// A map with the given entries, each `(id, class, generic product, codelist members)`.
fn write_entries(dir: &Path, entries: &[(&str, &str, &str, &[&str])]) -> PathBuf {
    let mut body = String::from("coding_system = \"test\"\nvalid_from = \"2020-01-01\"\n");
    for (id, class, generic, members) in entries {
        let codelist = format!("codelists/{id}.codelist");
        body.push_str(&format!(
            "\n[[product]]\nid = \"{id}\"\ndisplay = \"{id}\"\nproduct_class = \"{class}\"\nantigens = [\"example\"]\ngeneric_products = [\"{generic}\"]\ncodelist = \"{codelist}\"\n"
        ));
        write_codelist(dir, &codelist, members);
    }
    let path = dir.join("map.toml");
    fs::write(&path, body).unwrap();
    path
}

fn invalid_reason(path: &Path) -> String {
    match load_product_map(path).unwrap_err() {
        ScheduleError::InvalidProductMap { reason, .. } => reason,
        other => panic!("unexpected error: {other}"),
    }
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
fn every_code_in_an_entrys_codelist_matches_it() {
    let dir = temp_dir("codelist-match");
    let path = write_entries(
        &dir,
        &[(
            "mmr",
            "MMR",
            "10",
            &["10 Generic MMR", "11 Brand MMR", "12 MMR pack"],
        )],
    );
    let map = load_product_map(&path).unwrap();
    for code in ["10", "11", "12"] {
        assert_eq!(map.class_for(code), Some("MMR"), "code {code}");
    }
    assert_eq!(map.display_for("12"), Some("MMR pack"));
    assert_eq!(map.class_for("13"), None);
    assert_eq!(map.code_count(), 3);
}

#[test]
fn entries_of_one_class_may_share_a_code() {
    let dir = temp_dir("shared-code");
    let path = write_entries(
        &dir,
        &[
            ("first", "PCV", "1", &["1 First", "9 Shared brand"]),
            ("second", "PCV", "2", &["2 Second", "9 Shared brand"]),
        ],
    );
    assert_eq!(load_product_map(&path).unwrap().class_for("9"), Some("PCV"));
}

#[test]
fn a_code_in_entries_of_different_classes_is_an_error() {
    let dir = temp_dir("conflicting-code");
    let path = write_entries(
        &dir,
        &[
            ("first", "MMR", "1", &["1 First", "9 Shared"]),
            ("second", "MMRV", "2", &["2 Second", "9 Shared"]),
        ],
    );
    let reason = invalid_reason(&path);
    assert!(
        reason.contains("code 9") && reason.contains("differ"),
        "{reason}"
    );
}

#[test]
fn a_generic_product_missing_from_its_codelist_is_an_error() {
    let dir = temp_dir("missing-generic");
    let path = write_entries(&dir, &[("mmr", "MMR", "10", &["11 Something else"])]);
    let reason = invalid_reason(&path);
    assert!(reason.contains("generic product 10"), "{reason}");
}

#[test]
fn a_repeated_entry_id_or_a_missing_codelist_is_an_error() {
    let dir = temp_dir("repeated-id");
    // Both entries share one codelist file, so it holds both generic products.
    let path = write_entries(
        &dir,
        &[
            ("mmr", "MMR", "1", &["1 One", "2 Two"]),
            ("mmr", "MMR", "2", &["1 One", "2 Two"]),
        ],
    );
    assert!(invalid_reason(&path).contains("listed twice"));

    let dir = temp_dir("missing-codelist");
    let path = write_entries(&dir, &[("mmr", "MMR", "1", &["1 One"])]);
    fs::remove_file(dir.join("codelists/mmr.codelist")).unwrap();
    assert!(invalid_reason(&path).contains("cannot read codelist"));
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
