// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::age::AgeOffset;
use crate::error::ScheduleError;
use crate::versions::{covers, effective_ends, RangeProblem};
use chrono::{Datelike, NaiveDate};
use serde::Deserialize;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub jurisdiction: Jurisdiction,
    pub schedule: ScheduleMeta,
    #[serde(default)]
    pub series: Vec<Series>,
    #[serde(default)]
    pub antigen: Vec<Antigen>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jurisdiction {
    pub country: String,
    pub country_name: Option<String>,
    pub schedule_authority: String,
    pub product_coding_system: String,
    pub language: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleMeta {
    pub valid_from: NaiveDate,
    #[serde(default)]
    pub valid_to: Option<NaiveDate>,
    pub supersedes: Option<NaiveDate>,
    pub source_document: String,
    pub source_url: String,
    pub change_summary: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    pub id: String,
    pub display_name: String,
    pub description: String,
    /// The programme this series belongs to. Series that share a programme are
    /// evaluated together: the programme's recorded doses fill their dose slots
    /// in date order, one dose per slot (e.g. the first- and second-dose MMR
    /// series). See spec/standard.md, section "Programmes".
    pub programme: String,
    /// The product classes whose doses conform to this series (e.g. `["MMR",
    /// "MMRV"]`). Conformance matching is by class, never by antigen overlap.
    /// See spec/conformance-vs-coverage.md and the product map's `product_class`.
    pub accepts: Vec<String>,
    pub antigens: Vec<String>,
    /// The school year the series is offered in, for a programme that runs by
    /// school year rather than by age, such as HPV in school year 8.
    /// evaluate-auto decides which schedule version each of its doses comes
    /// from on the date the child starts that school year, so a whole course
    /// follows the version in force when it began. The doses' ages still set
    /// when they count and fall due. See [`school_year_start`].
    #[serde(default)]
    pub school_year: Option<u32>,
    /// From this version's start, a dose of this series that an earlier
    /// version scheduled and this version does not have is no longer expected
    /// unless a valid recorded dose fills it. For a change that applies to
    /// doses already missed, such as HPV becoming one dose from 1 September
    /// 2023 for teenagers who had started two.
    #[serde(default)]
    pub replaces_outstanding: bool,
    pub eligibility: Eligibility,
    pub dose: Vec<Dose>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eligibility {
    pub population: String,
    #[serde(default)]
    pub male_born_on_or_after: Option<NaiveDate>,
    /// Birth cohort: the series applies only to children born on or after this
    /// date. Applies whatever the child's sex.
    #[serde(default)]
    pub born_on_or_after: Option<NaiveDate>,
    /// Birth cohort: the series applies only to children born before this date.
    #[serde(default)]
    pub born_before: Option<NaiveDate>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dose {
    pub number: u32,
    pub target_age: AgeOffset,
    pub earliest_age: Option<AgeOffset>,
    pub latest_age: Option<AgeOffset>,
    pub min_interval_from_previous: Option<AgeOffset>,
    /// Conditions on this one dose. A dose whose conditions do not hold is not
    /// expected of the child: it is not due and does not count towards the
    /// series' total.
    #[serde(default)]
    pub eligibility: Option<DoseEligibility>,
    /// Set by evaluate-auto, never read from a schedule file: the start of a
    /// later version whose series replaces outstanding doses and does not have
    /// this one. From then the dose is expected only if a valid recorded dose
    /// fills it.
    #[serde(skip)]
    pub withdrawn_from: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoseEligibility {
    #[serde(default)]
    pub born_on_or_after: Option<NaiveDate>,
    #[serde(default)]
    pub born_before: Option<NaiveDate>,
}

impl Dose {
    /// Whether this dose is expected of a child born on `dob`.
    pub fn applies_to(&self, dob: NaiveDate) -> bool {
        self.eligibility
            .as_ref()
            .is_none_or(|e| in_birth_cohort(dob, e.born_on_or_after, e.born_before))
    }
}

/// The date a child born on `dob` starts school year `year`, as school years
/// run in England and Wales: year N starts on 1 September of the school year in
/// which the child turns N + 5. Scotland and Northern Ireland use other
/// cut-off dates.
pub fn school_year_start(dob: NaiveDate, year: u32) -> NaiveDate {
    let turns = dob.year() + year as i32 + 5;
    let starts = if (dob.month(), dob.day()) >= (9, 1) {
        turns
    } else {
        turns - 1
    };
    NaiveDate::from_ymd_opt(starts, 9, 1).expect("1 September exists in every year")
}

/// The largest school year a series may name: year 13, the last year of
/// secondary education in England and Wales.
const LAST_SCHOOL_YEAR: u32 = 13;

/// Whether `dob` falls in the half-open birth cohort `[on_or_after, before)`.
/// A missing bound is unbounded on that side.
pub fn in_birth_cohort(
    dob: NaiveDate,
    on_or_after: Option<NaiveDate>,
    before: Option<NaiveDate>,
) -> bool {
    on_or_after.is_none_or(|d| dob >= d) && before.is_none_or(|d| dob < d)
}

fn check_cohort_bounds(
    series: &str,
    what: &str,
    on_or_after: Option<NaiveDate>,
    before: Option<NaiveDate>,
) -> Result<(), ScheduleError> {
    if let (Some(from), Some(to)) = (on_or_after, before) {
        if from >= to {
            return Err(ScheduleError::InvalidSeries {
                series: series.to_string(),
                reason: format!(
                    "{what} birth cohort is empty: born_on_or_after {from} is not before born_before {to}"
                ),
            });
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Antigen {
    pub id: String,
    pub display_name: String,
    pub snomed_concept: String,
    #[serde(default)]
    pub snomed_description: Option<String>,
}

pub fn load_schedule(path: &Path) -> Result<Schedule, ScheduleError> {
    let raw = fs::read_to_string(path)?;
    let schedule: Schedule = toml::from_str(&raw)?;
    validate_referential_integrity(&schedule)?;
    Ok(schedule)
}

#[derive(Debug, Clone)]
pub struct ScheduleVersion {
    pub path: PathBuf,
    pub schedule: Schedule,
    pub effective_to: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleVersionSummary {
    pub path: String,
    pub valid_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub source_document: String,
    pub change_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleSelection {
    pub country: String,
    pub dob: NaiveDate,
    pub evaluated_at: NaiveDate,
    pub rule: String,
    pub versions: Vec<ScheduleVersionSummary>,
}

#[derive(Debug, Clone)]
pub struct HistoricalSchedule {
    pub schedule: Schedule,
    pub selection: ScheduleSelection,
}

pub fn load_schedule_versions(
    rules_dir: &Path,
    country: &str,
) -> Result<Vec<ScheduleVersion>, ScheduleError> {
    let prefix = format!("schedule-{}-", country.to_ascii_lowercase());
    let mut versions = Vec::new();

    for entry in fs::read_dir(rules_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !file_name.starts_with(&prefix) || !file_name.ends_with(".toml") {
            continue;
        }

        let schedule = load_schedule(&path)?;
        if !schedule.jurisdiction.country.eq_ignore_ascii_case(country) {
            continue;
        }
        versions.push(ScheduleVersion {
            path,
            schedule,
            effective_to: None,
        });
    }

    if versions.is_empty() {
        return Err(ScheduleError::NoScheduleVersions {
            country: country.to_string(),
            dir: rules_dir.display().to_string(),
        });
    }

    versions.sort_by_key(|v| v.schedule.schedule.valid_from);
    validate_and_fill_effective_ranges(&mut versions)?;
    Ok(versions)
}

pub fn load_effective_schedule_for_date(
    rules_dir: &Path,
    country: &str,
    dob: NaiveDate,
    evaluated_at: NaiveDate,
) -> Result<HistoricalSchedule, ScheduleError> {
    let versions = load_schedule_versions(rules_dir, country)?;
    effective_schedule_for_versions(&versions, country, dob, evaluated_at)
}

pub fn effective_schedule_for_versions(
    versions: &[ScheduleVersion],
    country: &str,
    dob: NaiveDate,
    evaluated_at: NaiveDate,
) -> Result<HistoricalSchedule, ScheduleError> {
    let evaluation_version = version_for_date(versions, country, evaluated_at)?;
    let mut effective = evaluation_version.schedule.clone();
    effective.schedule.change_summary =
        Some("Effective historical schedule assembled by dose due date.".into());
    effective.series.clear();
    effective.antigen.clear();

    let chosen = choose_dose_slots(versions, country, dob, evaluated_at)?;

    let mut index_by_id: HashMap<String, usize> = HashMap::new();
    let mut antigen_by_id: BTreeMap<String, Antigen> = BTreeMap::new();
    let mut used_counts: HashMap<NaiveDate, usize> = HashMap::new();

    for (vi, version) in versions.iter().enumerate() {
        for (si, series) in version.schedule.series.iter().enumerate() {
            let selected: Vec<Dose> = series
                .dose
                .iter()
                .enumerate()
                .filter_map(|(di, dose)| {
                    let withdrawn_from = chosen.get(&(vi, si, di))?;
                    let mut dose = dose.clone();
                    dose.withdrawn_from = *withdrawn_from;
                    Some(dose)
                })
                .collect();
            if selected.is_empty() {
                continue;
            }
            *used_counts
                .entry(version.schedule.schedule.valid_from)
                .or_default() += selected.len();

            let mut selected_series = series.clone();
            selected_series.dose = selected;
            selected_series
                .dose
                .sort_by_key(|dose| dose.target_age.to_date(dob));
            for antigen in &version.schedule.antigen {
                antigen_by_id
                    .entry(antigen.id.clone())
                    .or_insert_with(|| antigen.clone());
            }
            insert_effective_series(
                &mut effective.series,
                &mut index_by_id,
                selected_series,
                version.schedule.schedule.valid_from,
                dob,
            );
        }
    }
    effective.antigen = antigen_by_id.into_values().collect();

    let versions_used = versions
        .iter()
        .filter(|v| used_counts.contains_key(&v.schedule.schedule.valid_from))
        .map(|v| ScheduleVersionSummary {
            path: v.path.display().to_string(),
            valid_from: v.schedule.schedule.valid_from,
            effective_to: v.effective_to,
            source_document: v.schedule.schedule.source_document.clone(),
            change_summary: v.schedule.schedule.change_summary.clone(),
        })
        .collect();

    Ok(HistoricalSchedule {
        schedule: effective,
        selection: ScheduleSelection {
            country: country.to_string(),
            dob,
            evaluated_at,
            rule: "each dose (series and dose number) is taken from the schedule version in force on the earliest date any version scheduled it before that version ended, by target age or, for a series offered in a school year, the start of that year; not-yet-due doses are projected from the version in force on evaluated_at; a later version that replaces outstanding doses withdraws those it does not have unless a valid dose fills them".into(),
            versions: versions_used,
        },
    })
}

fn validate_and_fill_effective_ranges(
    versions: &mut [ScheduleVersion],
) -> Result<(), ScheduleError> {
    let ranges: Vec<_> = versions
        .iter()
        .map(|v| (v.schedule.schedule.valid_from, v.schedule.schedule.valid_to))
        .collect();
    let ends = effective_ends(&ranges).map_err(|problem| match problem {
        RangeProblem::Duplicate(d) => ScheduleError::DuplicateScheduleVersion(d.to_string()),
        RangeProblem::Inverted(d) => ScheduleError::InvalidScheduleRange {
            valid_from: d.to_string(),
        },
        RangeProblem::Overlap(a, b) => ScheduleError::OverlappingScheduleVersions {
            first: a.to_string(),
            second: b.to_string(),
        },
    })?;
    for (version, end) in versions.iter_mut().zip(ends) {
        version.effective_to = end;
    }
    Ok(())
}

fn version_for_date<'a>(
    versions: &'a [ScheduleVersion],
    country: &str,
    date: NaiveDate,
) -> Result<&'a ScheduleVersion, ScheduleError> {
    versions
        .iter()
        .find(|v| covers(v.schedule.schedule.valid_from, v.effective_to, date))
        .ok_or_else(|| ScheduleError::NoScheduleForDate {
            country: country.to_string(),
            date: date.to_string(),
        })
}

/// A dose slot: indices of the version, the series within it, and the dose
/// within that series.
type SlotIndex = (usize, usize, usize);

/// The dose slots that make up one child's effective schedule.
///
/// A dose is identified across versions by its series id and dose number. When
/// versions schedule it at different ages, taking each version's slot only if
/// that version was in force on the slot's own date gives a child the dose
/// twice or not at all wherever the change date falls between the two dates.
/// So each dose is decided once, on the earliest date that any version
/// scheduled it for this child, counting only versions still in force on the
/// date they scheduled it (a 2014 slot at 8 weeks says nothing about a baby
/// born in 2025). Only versions known on the evaluation date count, so doses
/// not yet due are projected from the version in force then, as before. The
/// version in force on the decision date supplies the dose, or leaves it out
/// if it has none. For the change of 1 July 2025 this puts a
/// baby's 12- and 16-week doses on the same side of the change, decided by
/// the 12-week appointment, as the letter of 30 April 2025 does.
///
/// The decision date can come from a version that schedules the dose earlier
/// than the version itself started, and fall where the version in force had
/// no such dose for this child: a dose introduced for a new birth cohort, such
/// as MenB for babies born from 1 July 2015, given at 2 months when it began
/// and at 8 weeks in later versions. A version that has not started cannot
/// withdraw a dose, so the dose is then decided on the earliest date a version
/// in force on that date scheduled it.
///
/// A series offered in a school year is scheduled on the date the child starts
/// that year, not at its doses' ages: HPV is given in school year 8, and the
/// 12th birthday, its first dose's age, falls in year 7. So a change from the
/// start of a school year applies to the children in that year group, and
/// every dose of a course comes from the version in force when it began.
///
/// Doses for a birth cohort that excludes the child are ignored. Any slot
/// date, up to the evaluation date, that no version covers is an error.
///
/// Each chosen slot maps to the date a later version withdrew it, if one did;
/// see [`withdrawn_from`].
fn choose_dose_slots(
    versions: &[ScheduleVersion],
    country: &str,
    dob: NaiveDate,
    evaluated_at: NaiveDate,
) -> Result<HashMap<SlotIndex, Option<NaiveDate>>, ScheduleError> {
    let mut slots: BTreeMap<(&str, u32), Vec<(SlotIndex, NaiveDate)>> = BTreeMap::new();
    for (vi, version) in versions.iter().enumerate() {
        for (si, series) in version.schedule.series.iter().enumerate() {
            let eligibility = &series.eligibility;
            if !in_birth_cohort(dob, eligibility.born_on_or_after, eligibility.born_before) {
                continue;
            }
            for (di, dose) in series.dose.iter().enumerate() {
                if !dose.applies_to(dob) {
                    continue;
                }
                let at_age = dose.target_age.to_date(dob);
                let scheduled = series
                    .school_year
                    .map_or(at_age, |year| school_year_start(dob, year));
                for date in [dose_due_at(dose, dob), at_age, scheduled] {
                    version_for_date(versions, country, date.min(evaluated_at))?;
                }
                slots
                    .entry((series.id.as_str(), dose.number))
                    .or_default()
                    .push(((vi, si, di), scheduled));
            }
        }
    }

    let mut chosen = HashMap::new();
    for ((id, number), candidates) in &slots {
        // Only what was known on the evaluation date counts: a version that
        // starts later is ignored, and one still in force then has no end yet.
        let counted: Vec<&(SlotIndex, NaiveDate)> = candidates
            .iter()
            .filter(|((vi, _, _), scheduled)| {
                let version = &versions[*vi];
                version.schedule.schedule.valid_from <= evaluated_at
                    && version
                        .effective_to
                        .is_none_or(|end| end > evaluated_at || *scheduled < end)
            })
            .collect();
        let Some(decided_on) = counted.iter().map(|(_, scheduled)| *scheduled).min() else {
            continue;
        };
        let has_candidate = |valid_from: NaiveDate| {
            candidates
                .iter()
                .any(|((vi, _, _), _)| versions[*vi].schedule.schedule.valid_from == valid_from)
        };
        let mut valid_from = version_for_date(versions, country, decided_on.min(evaluated_at))?
            .schedule
            .schedule
            .valid_from;
        if !has_candidate(valid_from) {
            let in_own_time = counted
                .iter()
                .filter(|((vi, _, _), scheduled)| {
                    versions[*vi].schedule.schedule.valid_from <= *scheduled
                })
                .map(|(_, scheduled)| *scheduled)
                .min();
            let Some(decided_on) = in_own_time else {
                continue;
            };
            valid_from = version_for_date(versions, country, decided_on.min(evaluated_at))?
                .schedule
                .schedule
                .valid_from;
        }
        let withdrawn = withdrawn_from(versions, id, *number, valid_from, dob, evaluated_at);
        chosen.extend(
            candidates
                .iter()
                .filter(|((vi, _, _), _)| versions[*vi].schedule.schedule.valid_from == valid_from)
                .map(|(slot, _)| (*slot, withdrawn)),
        );
    }
    Ok(chosen)
}

/// The start of the first version after `decided_by`, known on the evaluation
/// date, that withdraws dose `number` of series `id` for this child: its
/// series of that id has `replaces_outstanding` set, includes the child's
/// birth cohort, and has no such dose for the child.
fn withdrawn_from(
    versions: &[ScheduleVersion],
    id: &str,
    number: u32,
    decided_by: NaiveDate,
    dob: NaiveDate,
    evaluated_at: NaiveDate,
) -> Option<NaiveDate> {
    versions
        .iter()
        .filter(|v| {
            let from = v.schedule.schedule.valid_from;
            from > decided_by && from <= evaluated_at
        })
        .filter_map(|v| {
            let series = v
                .schedule
                .series
                .iter()
                .find(|s| s.id == id && s.replaces_outstanding)?;
            let e = &series.eligibility;
            let includes_child = in_birth_cohort(dob, e.born_on_or_after, e.born_before);
            let has_dose = series
                .dose
                .iter()
                .any(|d| d.number == number && d.applies_to(dob));
            (includes_child && !has_dose).then_some(v.schedule.schedule.valid_from)
        })
        .min()
}

fn dose_due_at(dose: &Dose, dob: NaiveDate) -> NaiveDate {
    dose.earliest_age.unwrap_or(dose.target_age).to_date(dob)
}

fn insert_effective_series(
    out: &mut Vec<Series>,
    index_by_id: &mut HashMap<String, usize>,
    mut series: Series,
    valid_from: NaiveDate,
    dob: NaiveDate,
) {
    if let Some(i) = index_by_id.get(&series.id).copied() {
        if compatible_series(&out[i], &series) {
            out[i].eligibility = series.eligibility;
            out[i].dose.append(&mut series.dose);
            out[i].dose.sort_by_key(|dose| dose.target_age.to_date(dob));
            return;
        }
    }

    if index_by_id.contains_key(&series.id) {
        series.id = format!("{}@{}", series.id, valid_from);
    }

    index_by_id.insert(series.id.clone(), out.len());
    out.push(series);
}

/// Whether two versions' series with the same id are one series for this
/// child: the same name, programme, product classes and antigens.
///
/// Eligibility is not compared, and the merged series takes the later
/// version's. choose_dose_slots only takes series whose birth cohort includes
/// the child, so a series that gains a cohort bound, like the 5-in-1 limited
/// to babies born before 1 August 2017, is still one series.
fn compatible_series(a: &Series, b: &Series) -> bool {
    a.display_name == b.display_name
        && a.programme == b.programme
        && a.accepts == b.accepts
        && a.antigens == b.antigens
}

fn validate_referential_integrity(schedule: &Schedule) -> Result<(), ScheduleError> {
    let known: std::collections::HashSet<&str> =
        schedule.antigen.iter().map(|a| a.id.as_str()).collect();
    for series in &schedule.series {
        if series.programme.trim().is_empty() {
            return Err(ScheduleError::InvalidSeries {
                series: series.id.clone(),
                reason: "programme is empty".into(),
            });
        }
        if series.accepts.is_empty() {
            return Err(ScheduleError::InvalidSeries {
                series: series.id.clone(),
                reason: "accepts lists no product class".into(),
            });
        }
        if series
            .school_year
            .is_some_and(|year| year > LAST_SCHOOL_YEAR)
        {
            return Err(ScheduleError::InvalidSeries {
                series: series.id.clone(),
                reason: format!("school_year is after year {LAST_SCHOOL_YEAR}"),
            });
        }
        check_cohort_bounds(
            &series.id,
            "series",
            series.eligibility.born_on_or_after,
            series.eligibility.born_before,
        )?;
        for dose in &series.dose {
            if let Some(e) = &dose.eligibility {
                check_cohort_bounds(
                    &series.id,
                    &format!("dose {}", dose.number),
                    e.born_on_or_after,
                    e.born_before,
                )?;
            }
        }
        let mut seen = std::collections::HashSet::new();
        for class in &series.accepts {
            if !seen.insert(class.as_str()) {
                return Err(ScheduleError::InvalidSeries {
                    series: series.id.clone(),
                    reason: format!("accepts lists product class `{class}` more than once"),
                });
            }
        }
        for ant in &series.antigens {
            if !known.contains(ant.as_str()) {
                return Err(ScheduleError::UnknownAntigen {
                    series: series.id.clone(),
                    antigen: ant.clone(),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn school_year_starts_on_1_september_of_the_year_the_child_turns_n_plus_5() {
        // Born 1 September 2001 to 31 August 2002: year 8 in 2014/15.
        assert_eq!(school_year_start(date("2001-09-01"), 8), date("2014-09-01"));
        assert_eq!(school_year_start(date("2002-08-31"), 8), date("2014-09-01"));
        assert_eq!(school_year_start(date("2001-08-31"), 8), date("2013-09-01"));
        assert_eq!(school_year_start(date("2006-09-01"), 8), date("2019-09-01"));
        assert_eq!(school_year_start(date("2004-02-29"), 9), date("2017-09-01"));
    }
}
