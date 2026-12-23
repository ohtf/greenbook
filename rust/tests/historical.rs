// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::NaiveDate;
use greenbook::{
    evaluate, load_effective_schedule_for_date, load_product_map, load_schedule, parse_fhir_bundle,
    ScheduleError,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(rel)
}

fn temp_rules_dir(test_name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "greenbook-{test_name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn pediacel_conforms_to_the_2006_schedule_but_not_the_2026_schedule() {
    let products =
        load_product_map(&repo_path("rules/product-map-uk-snomed-dm-2006-11-01.toml")).unwrap();
    let bundle = r#"
{
  "resourceType": "Bundle",
  "type": "collection",
  "entry": [
    {
      "resource": {
        "resourceType": "Patient",
        "id": "patient-2006",
        "birthDate": "2006-11-01",
        "gender": "female"
      }
    },
    {
      "resource": {
        "resourceType": "Immunization",
        "status": "completed",
        "vaccineCode": {
          "coding": [{
            "system": "http://snomed.info/sct",
            "code": "9300601000001102",
            "display": "Pediacel (product)"
          }]
        },
        "occurrenceDateTime": "2007-01-01"
      }
    }
  ]
}
"#;
    let record = parse_fhir_bundle(bundle).unwrap();
    let evaluated_at = NaiveDate::from_ymd_opt(2007, 1, 15).unwrap();

    let schedule_2006 = load_schedule(&repo_path("rules/schedule-uk-2006-11-01.toml")).unwrap();
    let status_2006 = evaluate(&record, &schedule_2006, &products, evaluated_at).unwrap();
    let five_in_one = status_2006
        .by_series
        .iter()
        .find(|s| s.series_id == "5in1-primary")
        .unwrap();
    assert_eq!(five_in_one.doses_valid, 1);
    assert!(five_in_one.doses_recorded[0].within_schedule);
    assert!(status_2006.unmatched_doses.is_empty());

    let schedule_2026 = load_schedule(&repo_path("rules/schedule-uk-2026-01-01.toml")).unwrap();
    let status_2026 = evaluate(&record, &schedule_2026, &products, evaluated_at).unwrap();
    assert_eq!(status_2026.unmatched_doses.len(), 1);
    assert_eq!(
        status_2026.unmatched_doses[0].reason,
        "product class \"5-in-1\" has no series in this schedule version"
    );
}

fn write_schedule(dir: &Path, date: &str, valid_to: Option<&str>, class: &str) {
    let valid_to_line = valid_to
        .map(|d| format!("valid_to = \"{d}\"\n"))
        .unwrap_or_default();
    let schedule = format!(
        r#"
[jurisdiction]
country = "UK"
schedule_authority = "Test"
product_coding_system = "test"
language = "en-GB"

[schedule]
valid_from = "{date}"
{valid_to_line}source_document = "Synthetic {date}"
source_url = "https://example.test/{date}"

[[series]]
id = "primary"
display_name = "Primary"
description = "Synthetic primary course."
programme = "{class}"
accepts = ["{class}"]
antigens = ["example"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "8 weeks"
earliest_age = "8 weeks"

[[series.dose]]
number = 2
target_age = "12 weeks"
earliest_age = "12 weeks"
min_interval_from_previous = "4 weeks"

[[series.dose]]
number = 3
target_age = "16 weeks"
earliest_age = "16 weeks"
min_interval_from_previous = "4 weeks"

[[antigen]]
id = "example"
display_name = "Example"
snomed_concept = "1"
"#
    );
    fs::write(dir.join(format!("schedule-uk-{date}.toml")), schedule).unwrap();
}

#[test]
fn effective_schedule_selects_dose_slots_by_due_date_version() {
    let dir = temp_rules_dir("due-date-version");
    write_schedule(&dir, "2020-01-01", Some("2020-12-31"), "5-in-1");
    write_schedule(&dir, "2021-01-01", None, "6-in-1");

    let dob = NaiveDate::from_ymd_opt(2020, 10, 1).unwrap();
    let evaluated_at = NaiveDate::from_ymd_opt(2021, 3, 1).unwrap();
    let historical = load_effective_schedule_for_date(&dir, "UK", dob, evaluated_at).unwrap();

    assert_eq!(historical.selection.versions.len(), 2);
    assert_eq!(historical.schedule.series.len(), 2);

    let old_series = historical
        .schedule
        .series
        .iter()
        .find(|s| s.accepts == ["5-in-1"])
        .unwrap();
    assert_eq!(old_series.id, "primary");
    assert_eq!(
        old_series.dose.iter().map(|d| d.number).collect::<Vec<_>>(),
        vec![1, 2]
    );

    let new_series = historical
        .schedule
        .series
        .iter()
        .find(|s| s.accepts == ["6-in-1"])
        .unwrap();
    assert_eq!(new_series.id, "primary@2021-01-01");
    assert_eq!(
        new_series.dose.iter().map(|d| d.number).collect::<Vec<_>>(),
        vec![3]
    );
}

#[test]
fn effective_schedule_reports_gap_when_no_version_covers_due_date() {
    let dir = temp_rules_dir("gap");
    write_schedule(&dir, "2020-01-01", Some("2020-11-30"), "5-in-1");
    write_schedule(&dir, "2021-01-01", None, "6-in-1");

    let dob = NaiveDate::from_ymd_opt(2020, 10, 1).unwrap();
    let evaluated_at = NaiveDate::from_ymd_opt(2021, 3, 1).unwrap();
    let err = load_effective_schedule_for_date(&dir, "UK", dob, evaluated_at).unwrap_err();

    match err {
        ScheduleError::NoScheduleForDate { date, .. } => {
            assert_eq!(date, "2020-12-24");
        }
        other => panic!("unexpected error: {other}"),
    }
}

fn write_timing_schedule(
    dir: &Path,
    date: &str,
    valid_to: Option<&str>,
    menb_dose_2: &str,
    pcv_dose_1: &str,
) {
    let valid_to_line = valid_to
        .map(|d| format!("valid_to = \"{d}\"\n"))
        .unwrap_or_default();
    let schedule = format!(
        r#"
[jurisdiction]
country = "UK"
schedule_authority = "Test"
product_coding_system = "test"
language = "en-GB"

[schedule]
valid_from = "{date}"
{valid_to_line}source_document = "Synthetic {date}"
source_url = "https://example.test/{date}"

[[series]]
id = "menb-primary"
display_name = "MenB"
description = "Synthetic MenB course."
programme = "menb"
accepts = ["MenB"]
antigens = ["example"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "8 weeks"

[[series.dose]]
number = 2
target_age = "{menb_dose_2}"

[[series.dose]]
number = 3
target_age = "12 months"

[[series]]
id = "pcv-primary"
display_name = "PCV"
description = "Synthetic PCV course."
programme = "pcv"
accepts = ["PCV"]
antigens = ["example"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "{pcv_dose_1}"

[[series.dose]]
number = 2
target_age = "12 months"

[[antigen]]
id = "example"
display_name = "Example"
snomed_concept = "1"
"#
    );
    fs::write(dir.join(format!("schedule-uk-{date}.toml")), schedule).unwrap();
}

fn dose_ages(historical: &greenbook::HistoricalSchedule, programme: &str) -> Vec<(u32, String)> {
    let mut ages: Vec<(u32, String)> = historical
        .schedule
        .series
        .iter()
        .filter(|s| s.programme == programme)
        .flat_map(|s| s.dose.iter())
        .map(|d| (d.number, d.target_age.to_string()))
        .collect();
    ages.sort();
    ages
}

#[test]
fn a_dose_whose_timing_changes_is_taken_once_from_one_version() {
    // On 1 July 2025 the second MenB dose moved from 16 to 12 weeks and the
    // first PCV dose from 12 to 16 weeks. The 2014 version, with PCV at 8
    // weeks, ended long before and must not affect a baby born in 2025.
    let dir = temp_rules_dir("timing-change");
    write_timing_schedule(
        &dir,
        "2014-09-01",
        Some("2016-09-19"),
        "16 weeks",
        "8 weeks",
    );
    write_timing_schedule(&dir, "2023-09-01", None, "16 weeks", "12 weeks");
    write_timing_schedule(&dir, "2025-07-01", None, "12 weeks", "16 weeks");
    let evaluated_at = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();

    let old_timing = (
        vec![
            (1, "8 weeks".to_string()),
            (2, "16 weeks".to_string()),
            (3, "12 months".to_string()),
        ],
        vec![(1, "12 weeks".to_string()), (2, "12 months".to_string())],
    );
    let new_timing = (
        vec![
            (1, "8 weeks".to_string()),
            (2, "12 weeks".to_string()),
            (3, "12 months".to_string()),
        ],
        vec![(1, "16 weeks".to_string()), (2, "12 months".to_string())],
    );

    for (dob, expected) in [
        // 12 and 16 weeks both before 1 July 2025.
        ("2025-03-01", &old_timing),
        // 12 weeks on 24 June, before the change; 16 weeks on 22 July, after.
        // The 12-week appointment decides: the old timing throughout, not
        // two PCV doses and no second MenB dose.
        ("2025-04-01", &old_timing),
        // 12 weeks on 3 July, after the change.
        ("2025-04-10", &new_timing),
    ] {
        let dob: NaiveDate = dob.parse().unwrap();
        let historical = load_effective_schedule_for_date(&dir, "UK", dob, evaluated_at).unwrap();
        assert_eq!(
            (
                dose_ages(&historical, "menb"),
                dose_ages(&historical, "pcv")
            ),
            *expected,
            "born {dob}"
        );
    }
}

#[test]
fn a_dose_for_another_birth_cohort_is_ignored() {
    // The 2026 version limits the series to children born before 2024-07-01;
    // the 2023 version has it for everyone. A child born after the cohort
    // ends, whose dose falls due after the change, has no such dose.
    let dir = temp_rules_dir("cohort-change");
    write_schedule(&dir, "2023-09-01", None, "Hib/MenC");
    write_schedule(&dir, "2026-01-01", None, "Hib/MenC");
    let path = dir.join("schedule-uk-2026-01-01.toml");
    let text = fs::read_to_string(&path).unwrap().replace(
        "population = \"all\"",
        "population = \"all\"\nborn_before = \"2024-07-01\"",
    );
    fs::write(&path, text).unwrap();

    let evaluated_at = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let in_cohort = load_effective_schedule_for_date(
        &dir,
        "UK",
        NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(),
        evaluated_at,
    )
    .unwrap();
    assert_eq!(in_cohort.schedule.series[0].dose.len(), 3);

    // Born 2025-09-20: 8 weeks on 2025-11-15 (2023 version), 12 weeks on
    // 2025-12-13 (2023 version), 16 weeks on 2026-01-10 (2026 version, which
    // excludes the child). Doses 1 and 2 come from 2023 because the 2026
    // version, though it lists them, never applied to this child.
    let after_cohort = load_effective_schedule_for_date(
        &dir,
        "UK",
        NaiveDate::from_ymd_opt(2025, 9, 20).unwrap(),
        evaluated_at,
    )
    .unwrap();
    let numbers: Vec<u32> = after_cohort.schedule.series[0]
        .dose
        .iter()
        .map(|d| d.number)
        .collect();
    assert_eq!(numbers, [1, 2]);
}

fn uk_schedule_for(dob: &str, evaluated_at: &str) -> greenbook::HistoricalSchedule {
    load_effective_schedule_for_date(
        &repo_path("rules"),
        "UK",
        dob.parse().unwrap(),
        evaluated_at.parse().unwrap(),
    )
    .unwrap()
}

#[test]
fn babies_either_side_of_the_july_2025_change_have_each_infant_dose_once() {
    let ages = |pairs: &[(u32, &str)]| -> Vec<(u32, String)> {
        pairs.iter().map(|(n, a)| (*n, a.to_string())).collect()
    };
    let old_menb = ages(&[(1, "8 weeks"), (2, "16 weeks"), (3, "12 months")]);
    let old_pcv = ages(&[(1, "12 weeks"), (2, "12 months")]);
    let new_menb = ages(&[(1, "8 weeks"), (2, "12 weeks"), (3, "12 months")]);
    let new_pcv = ages(&[(1, "16 weeks"), (2, "12 months")]);

    for (dob, menb, pcv) in [
        ("2025-03-01", &old_menb, &old_pcv),
        // 12 weeks on 2025-06-24, before the change; 16 weeks after it.
        ("2025-04-01", &old_menb, &old_pcv),
        // 12 weeks on 2025-07-03, after the change.
        ("2025-04-10", &new_menb, &new_pcv),
        ("2025-09-01", &new_menb, &new_pcv),
    ] {
        let schedule = uk_schedule_for(dob, "2026-12-01");
        assert_eq!(&dose_ages(&schedule, "menb"), menb, "MenB, born {dob}");
        assert_eq!(&dose_ages(&schedule, "pcv"), pcv, "PCV, born {dob}");
    }
}

#[test]
fn children_born_either_side_of_1_july_2024_follow_their_cohort() {
    // Born before 1 July 2024: Hib/MenC at one year, three 6-in-1 doses, the
    // second MMR dose at 3 years 4 months, and one varicella dose (MMRV) then.
    let before = uk_schedule_for("2024-03-01", "2026-12-01");
    assert_eq!(
        dose_ages(&before, "hib-menc"),
        [(1, "12 months".to_string())]
    );
    assert_eq!(dose_ages(&before, "6-in-1").len(), 3);
    assert_eq!(
        dose_ages(&before, "mmr"),
        [
            (1, "12 months".to_string()),
            (2, "3 years 4 months".to_string())
        ]
    );
    assert_eq!(
        dose_ages(&before, "varicella"),
        [(1, "3 years 4 months".to_string())]
    );

    // Born on or after: no Hib/MenC, a fourth 6-in-1 dose and the second MMR
    // dose at 18 months, and varicella at 18 months and 3 years 4 months.
    let after = uk_schedule_for("2024-09-01", "2026-12-01");
    assert!(dose_ages(&after, "hib-menc").is_empty());
    assert_eq!(
        dose_ages(&after, "6-in-1").last(),
        Some(&(4, "18 months".to_string()))
    );
    assert_eq!(
        dose_ages(&after, "mmr"),
        [(1, "12 months".to_string()), (2, "18 months".to_string())]
    );
    assert_eq!(
        dose_ages(&after, "varicella"),
        [
            (1, "18 months".to_string()),
            (2, "3 years 4 months".to_string())
        ]
    );
}

#[test]
fn a_child_with_doses_due_before_november_2006_is_not_evaluated() {
    // 5-in-1 dose 1 counts from 6 weeks, 2006-07-13, which no version covers.
    let err = load_effective_schedule_for_date(
        &repo_path("rules"),
        "UK",
        "2006-06-01".parse().unwrap(),
        "2026-12-01".parse().unwrap(),
    )
    .unwrap_err();
    assert!(matches!(err, ScheduleError::NoScheduleForDate { .. }));
}

#[test]
fn a_dose_introduced_for_a_birth_cohort_is_kept_when_a_later_version_schedules_it_earlier() {
    // MenB began on 1 September 2015 at 2 months for babies born on or after
    // 1 July 2015; from 1 July 2016 the schedule gave infant ages in weeks.
    // For a baby born on 1 July 2015, 8 weeks (26 August 2015) is before MenB
    // began, so deciding the dose on that date alone would lose it.
    let dir = temp_rules_dir("cohort-introduction");
    for (date, valid_to, menb_dose_1) in [
        ("2014-09-01", Some("2015-08-31"), None),
        ("2015-09-01", Some("2016-06-30"), Some("2 months")),
        ("2016-07-01", None, Some("8 weeks")),
    ] {
        let valid_to_line = valid_to
            .map(|d| format!("valid_to = \"{d}\"\n"))
            .unwrap_or_default();
        let menb = menb_dose_1
            .map(|age| {
                format!(
                    r#"
[[series]]
id = "menb-primary"
display_name = "MenB"
description = "Synthetic MenB course."
programme = "menb"
accepts = ["MenB"]
antigens = ["example"]

[series.eligibility]
population = "all"
born_on_or_after = "2015-07-01"

[[series.dose]]
number = 1
target_age = "{age}"
"#
                )
            })
            .unwrap_or_default();
        let schedule = format!(
            r#"
[jurisdiction]
country = "UK"
schedule_authority = "Test"
product_coding_system = "test"
language = "en-GB"

[schedule]
valid_from = "{date}"
{valid_to_line}source_document = "Synthetic {date}"
source_url = "https://example.test/{date}"

[[series]]
id = "mmr-primary"
display_name = "MMR"
description = "Synthetic MMR dose."
programme = "mmr"
accepts = ["MMR"]
antigens = ["example"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "12 months"
{menb}
[[antigen]]
id = "example"
display_name = "Example"
snomed_concept = "1"
"#
        );
        fs::write(dir.join(format!("schedule-uk-{date}.toml")), schedule).unwrap();
    }

    let historical = load_effective_schedule_for_date(
        &dir,
        "UK",
        NaiveDate::from_ymd_opt(2015, 7, 1).unwrap(),
        NaiveDate::from_ymd_opt(2016, 12, 1).unwrap(),
    )
    .unwrap();
    assert_eq!(
        dose_ages(&historical, "menb"),
        [(1, "2 months".to_string())]
    );
}

#[test]
fn children_born_around_the_2015_to_2017_changes_follow_their_cohort() {
    // MenB for babies born on or after 1 July 2015, at 2 and 4 months then.
    assert_eq!(
        dose_ages(&uk_schedule_for("2015-07-01", "2016-12-01"), "menb"),
        [
            (1, "2 months".to_string()),
            (2, "4 months".to_string()),
            (3, "12 months".to_string())
        ]
    );
    assert!(dose_ages(&uk_schedule_for("2015-06-30", "2016-12-01"), "menb").is_empty());

    // The infant MenC dose went by visit date: 3 months on 2016-06-16, before
    // the withdrawal on 1 July 2016, and on 2016-08-01, after it.
    assert_eq!(
        dose_ages(&uk_schedule_for("2016-03-16", "2017-06-01"), "menc"),
        [(1, "3 months".to_string())]
    );
    assert!(dose_ages(&uk_schedule_for("2016-05-01", "2017-06-01"), "menc").is_empty());

    // A 5-in-1 course either side of 1 August 2017 stays one series, although
    // the 2017 version limits it to babies born before that date.
    let may_2017 = uk_schedule_for("2017-05-15", "2018-07-01");
    let five_in_one: Vec<&str> = may_2017
        .schedule
        .series
        .iter()
        .filter(|s| s.programme == "5-in-1")
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(five_in_one, ["5in1-primary"]);
    assert_eq!(dose_ages(&may_2017, "5-in-1").len(), 3);
    assert!(dose_ages(&may_2017, "6-in-1").is_empty());

    let august_2017 = uk_schedule_for("2017-08-01", "2018-09-01");
    assert!(dose_ages(&august_2017, "5-in-1").is_empty());
    assert_eq!(
        dose_ages(&august_2017, "6-in-1"),
        [
            (1, "8 weeks".to_string()),
            (2, "12 weeks".to_string()),
            (3, "16 weeks".to_string())
        ]
    );
}

#[test]
fn hpv_for_the_first_boys_offered_it_is_one_series_of_two_doses() {
    // Born 2007-01-01: 12 on 2019-01-01, while HPV was for girls only, and
    // starting school year 8 when boys were added on 1 September 2019.
    let hpv = |at: &str| {
        uk_schedule_for("2007-01-01", at)
            .schedule
            .series
            .into_iter()
            .filter(|s| s.programme == "hpv")
            .collect::<Vec<_>>()
    };
    let before = hpv("2019-06-01");
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].eligibility.population, "female");

    let after = hpv("2019-12-15");
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].dose.len(), 2);
    assert_eq!(
        after[0].eligibility.male_born_on_or_after,
        NaiveDate::from_ymd_opt(2006, 9, 1)
    );
}

fn series_dose_ages(historical: &greenbook::HistoricalSchedule, id: &str) -> Vec<(u32, String)> {
    historical
        .schedule
        .series
        .iter()
        .filter(|s| s.id == id)
        .flat_map(|s| s.dose.iter())
        .map(|d| (d.number, d.target_age.to_string()))
        .collect()
}

#[test]
fn children_born_around_the_2013_changes_follow_their_cohort() {
    // The second infant MenC dose, at 4 months, went from 1 June 2013.
    assert_eq!(
        series_dose_ages(&uk_schedule_for("2013-01-31", "2014-06-01"), "menc-primary"),
        [(1, "3 months".to_string()), (2, "4 months".to_string())]
    );
    assert_eq!(
        series_dose_ages(&uk_schedule_for("2013-02-01", "2014-06-01"), "menc-primary"),
        [(1, "3 months".to_string())]
    );

    // Rotavirus from 1 July 2013, for babies born on or after 1 May 2013.
    assert!(series_dose_ages(
        &uk_schedule_for("2013-04-30", "2014-06-01"),
        "rotavirus-primary"
    )
    .is_empty());
    assert_eq!(
        series_dose_ages(
            &uk_schedule_for("2013-05-01", "2014-06-01"),
            "rotavirus-primary"
        ),
        [(1, "2 months".to_string()), (2, "3 months".to_string())]
    );
}

/// A copy of the UK rules with the 2006 version starting in 1990, so that
/// teenagers born before November 2006, whose infant doses no version covers,
/// can be evaluated.
fn uk_rules_from_1990(test_name: &str) -> PathBuf {
    let dir = temp_rules_dir(test_name);
    for entry in fs::read_dir(repo_path("rules")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if name.starts_with("schedule-uk-") && name.ends_with(".toml") {
            let text = fs::read_to_string(&path)
                .unwrap()
                .replace("valid_from = \"2006-11-01\"", "valid_from = \"1990-01-01\"");
            fs::write(dir.join(name), text).unwrap();
        }
    }
    dir
}

#[test]
fn hpv_starts_with_girls_who_started_year_8_in_september_2008() {
    // The first girls offered HPV were born from 1 September 1995, in year 8
    // in 2008/09. A girl born a day earlier started year 8 in September 2007.
    let dir = uk_rules_from_1990("hpv-2008");
    let hpv = |dob: &str| {
        let historical = load_effective_schedule_for_date(
            &dir,
            "UK",
            dob.parse().unwrap(),
            "2012-12-01".parse().unwrap(),
        )
        .unwrap();
        series_dose_ages(&historical, "hpv-primary")
    };
    let three = vec![
        (1, "12 years".to_string()),
        (2, "12 years 1 month".to_string()),
        (3, "12 years 6 months".to_string()),
    ];
    assert!(hpv("1995-08-31").is_empty());
    assert_eq!(hpv("1995-09-01"), three);
    assert_eq!(hpv("1998-08-31"), three);
}

#[test]
fn the_first_girls_offered_two_doses_of_hpv_are_expected_two() {
    // HPV is given in school year 8. Girls born on or after 1 September 2001
    // turned 12 while the three-dose 2013 version was in force, but started
    // year 8 in September 2014, when HPV became two doses.
    let dir = uk_rules_from_1990("hpv-2014");
    let hpv = |dob: &str| {
        let historical = load_effective_schedule_for_date(
            &dir,
            "UK",
            dob.parse().unwrap(),
            "2017-12-01".parse().unwrap(),
        )
        .unwrap();
        series_dose_ages(&historical, "hpv-primary")
    };
    let three = vec![
        (1, "12 years".to_string()),
        (2, "12 years 1 month".to_string()),
        (3, "12 years 6 months".to_string()),
    ];
    let two = vec![(1, "12 years".to_string()), (2, "13 years".to_string())];
    assert_eq!(hpv("2001-08-31"), three);
    assert_eq!(hpv("2001-09-01"), two);
    assert_eq!(hpv("2002-02-15"), two);
}

#[test]
fn hpv_for_boys_follows_the_school_year_they_start_year_8() {
    // Boys born on or after 1 September 2006 started year 8 in September 2019,
    // when HPV was extended to boys; a boy born a day earlier started it in
    // September 2018 and was not offered it.
    let dir = uk_rules_from_1990("hpv-boys");
    let hpv_population = |dob: &str| {
        let historical = load_effective_schedule_for_date(
            &dir,
            "UK",
            dob.parse().unwrap(),
            "2021-06-01".parse().unwrap(),
        )
        .unwrap();
        let series: Vec<_> = historical
            .schedule
            .series
            .into_iter()
            .filter(|s| s.programme == "hpv")
            .collect();
        assert_eq!(series.len(), 1);
        (
            series[0].eligibility.population.clone(),
            series[0].eligibility.male_born_on_or_after,
        )
    };
    assert_eq!(hpv_population("2006-08-31"), ("female".to_string(), None));
    assert_eq!(
        hpv_population("2006-09-01"),
        ("all".to_string(), NaiveDate::from_ymd_opt(2006, 9, 1))
    );
}

#[test]
fn pcv_follows_the_birth_cohort_either_side_of_1_january_2020() {
    assert_eq!(
        dose_ages(&uk_schedule_for("2019-12-31", "2021-06-01"), "pcv"),
        [
            (1, "8 weeks".to_string()),
            (2, "16 weeks".to_string()),
            (3, "12 months".to_string())
        ]
    );
    assert_eq!(
        dose_ages(&uk_schedule_for("2020-01-01", "2021-06-01"), "pcv"),
        [(1, "12 weeks".to_string()), (2, "12 months".to_string())]
    );
}

/// A bundle for a girl born on `dob` with a Gardasil dose on each date.
fn hpv_record(dob: &str, dates: &[&str]) -> greenbook::VaccinationRecord {
    let mut entries = vec![format!(
        r#"{{"resource": {{"resourceType": "Patient", "id": "p", "birthDate": "{dob}", "gender": "female"}}}}"#
    )];
    for date in dates {
        entries.push(format!(
            r#"{{"resource": {{"resourceType": "Immunization", "status": "completed", "vaccineCode": {{"coding": [{{"system": "http://snomed.info/sct", "code": "10880211000001104"}}]}}, "occurrenceDateTime": "{date}"}}}}"#
        ));
    }
    let bundle = format!(
        r#"{{"resourceType": "Bundle", "type": "collection", "entry": [{}]}}"#,
        entries.join(",")
    );
    parse_fhir_bundle(&bundle).unwrap()
}

#[test]
fn a_second_hpv_dose_is_not_expected_from_september_2023() {
    // Born 2008-01-15: school year 8 from September 2020, under the two-dose
    // version. From 1 September 2023 HPV is one dose, also for teenagers who
    // had started two.
    let products =
        load_product_map(&repo_path("rules/product-map-uk-snomed-dm-2006-11-01.toml")).unwrap();
    let hpv = |dates: &[&str], at: &str| {
        let record = hpv_record("2008-01-15", dates);
        let at: NaiveDate = at.parse().unwrap();
        let historical = uk_schedule_for("2008-01-15", &at.to_string());
        let status = evaluate(&record, &historical.schedule, &products, at).unwrap();
        status
            .by_series
            .into_iter()
            .find(|s| s.series_id == "hpv-primary")
            .unwrap()
    };

    let before = hpv(&["2020-11-02"], "2023-06-01");
    assert_eq!((before.doses_expected, before.doses_due), (2, 2));
    assert!(!before.up_to_date_for_age);

    let after = hpv(&["2020-11-02"], "2026-12-23");
    assert_eq!((after.doses_expected, after.doses_valid), (1, 1));
    assert!(after.up_to_date_for_age);
    assert_eq!(after.notes.len(), 1, "{:?}", after.notes);

    // A second dose that was given still counts.
    let both = hpv(&["2020-11-02", "2021-11-01"], "2026-12-23");
    assert_eq!((both.doses_expected, both.doses_valid), (2, 2));
    assert!(both.notes.is_empty());
}

#[test]
fn a_version_that_replaces_outstanding_doses_withdraws_those_it_lacks() {
    // Two doses in school year 8 until 31 August 2023, then one dose, also for
    // children who had started two. Born 2008-01-15: year 8 from September
    // 2020, second dose at 13 on 2021-01-15.
    let dir = temp_rules_dir("replaces-outstanding");
    for (date, valid_to, replaces, second_dose) in [
        ("2020-01-01", "valid_to = \"2023-08-31\"\n", "", true),
        ("2023-09-01", "", "replaces_outstanding = true\n", false),
    ] {
        let second = if second_dose {
            "\n[[series.dose]]\nnumber = 2\ntarget_age = \"13 years\"\nmin_interval_from_previous = \"6 months\"\n"
        } else {
            ""
        };
        let schedule = format!(
            r#"
[jurisdiction]
country = "UK"
schedule_authority = "Test"
product_coding_system = "test"
language = "en-GB"

[schedule]
valid_from = "{date}"
{valid_to}source_document = "Synthetic {date}"
source_url = "https://example.test/{date}"

[[series]]
id = "hpv-primary"
display_name = "HPV"
description = "Synthetic HPV course."
programme = "hpv"
accepts = ["HPV"]
antigens = ["hpv"]
school_year = 8
{replaces}
[series.eligibility]
population = "female"

[[series.dose]]
number = 1
target_age = "12 years"
{second}
[[antigen]]
id = "hpv"
display_name = "HPV"
snomed_concept = "1"
"#
        );
        fs::write(dir.join(format!("schedule-uk-{date}.toml")), schedule).unwrap();
    }
    let products =
        load_product_map(&repo_path("rules/product-map-uk-snomed-dm-2006-11-01.toml")).unwrap();
    let hpv = |dates: &[&str], at: &str| {
        let record = hpv_record("2008-01-15", dates);
        let at: NaiveDate = at.parse().unwrap();
        let historical = load_effective_schedule_for_date(&dir, "UK", record.dob, at).unwrap();
        let status = evaluate(&record, &historical.schedule, &products, at).unwrap();
        status.by_series.into_iter().next().unwrap()
    };

    let before = hpv(&["2020-11-02"], "2023-06-01");
    assert_eq!((before.doses_expected, before.doses_due), (2, 2));
    assert!(!before.up_to_date_for_age);

    let after = hpv(&["2020-11-02"], "2023-09-01");
    assert_eq!((after.doses_expected, after.doses_valid), (1, 1));
    assert!(after.up_to_date_for_age);
    assert_eq!(after.notes.len(), 1, "{:?}", after.notes);

    // A second dose that was given still counts.
    let both = hpv(&["2020-11-02", "2021-11-01"], "2026-12-23");
    assert_eq!((both.doses_expected, both.doses_valid), (2, 2));
}

#[test]
fn menacwy_counts_for_the_menc_teenage_booster() {
    // Born 2001-01-01: 14 on 2015-01-01, under the MenC booster, and in school
    // year 9 in 2015/16, when MenACWY replaced it.
    let dir = uk_rules_from_1990("menacwy-for-menc");
    let products =
        load_product_map(&repo_path("rules/product-map-uk-snomed-dm-2006-11-01.toml")).unwrap();
    let dose = |code: &str, date: &str| {
        format!(
            r#"{{"resource": {{"resourceType": "Immunization", "status": "completed", "vaccineCode": {{"coding": [{{"system": "http://snomed.info/sct", "code": "{code}"}}]}}, "occurrenceDateTime": "{date}"}}}}"#
        )
    };
    let bundle = format!(
        r#"{{"resourceType": "Bundle", "type": "collection", "entry": [{{"resource": {{"resourceType": "Patient", "id": "p", "birthDate": "2001-01-01", "gender": "male"}}}}, {}, {}, {}]}}"#,
        dose("4793211000001106", "2001-04-01"),
        dose("4793211000001106", "2001-05-01"),
        dose("10544501000001100", "2015-10-01"),
    );
    let record = parse_fhir_bundle(&bundle).unwrap();
    let at = NaiveDate::from_ymd_opt(2016, 6, 1).unwrap();
    let historical = load_effective_schedule_for_date(&dir, "UK", record.dob, at).unwrap();
    let status = evaluate(&record, &historical.schedule, &products, at).unwrap();
    let booster = status
        .by_series
        .iter()
        .find(|s| s.series_id == "menc-teenage-booster")
        .unwrap();
    assert_eq!(
        booster.status,
        greenbook::evaluate::SeriesCompletionStatus::Complete
    );
    assert!(status.unmatched_doses.is_empty());
}
