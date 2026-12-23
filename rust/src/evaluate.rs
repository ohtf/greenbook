// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The evaluation engine.
//!
//! Takes a parsed vaccination record, a schedule, and a product map, and answers
//! two distinct questions (see spec/conformance-vs-coverage.md and spec/standard.md §"Evaluation Logic"):
//!
//! 1. **Conformance** - did the patient receive the doses the Green Book named, at
//!    valid ages and intervals? Doses are matched to series by *product class*.
//! 2. **Status** - the headline, age-relative "is this patient up to date for their
//!    age?", plus a strict "have they had every dose the schedule defines?" flag.
//!
//! Antigen *coverage* ("what diseases are they protected against?") is a separate,
//! deferred computation and is not produced here yet.
//!
//! **Programmes and dose sequencing.** Series that name the same `programme` (e.g.
//! the first- and second-dose MMR series) are evaluated together: every recorded
//! dose whose product class one of those series accepts is allocated across the
//! programme's dose slots in **date order**, which is the one signal a human
//! can't mis-key. A dose counts once in each programme that accepts its class, so
//! an MMRV dose can fill an MMR slot and a varicella slot. The recorded
//! `protocolApplied` dose number and any dose encoded in the SNOMED procedure
//! code are **cross-checks** that raise a flag on disagreement, never overriding
//! the date-based allocation.
//!
//! **Duplicates ("echoes").** The same physical vaccination is often recorded twice
//! from different systems with different dates. Where two records share the same
//! procedure code they are taken to be the same act; the earliest is kept and the
//! rest reported as duplicates rather than counted as extra doses.

use crate::error::EvaluationError;
use crate::fhir::{Immunisation, VaccinationRecord};
use crate::products::ProductMap;
use crate::schedule::{in_birth_cohort, Dose, Eligibility, Schedule, Series};
use chrono::{Months, NaiveDate};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// The full result of evaluating one patient against one schedule.
#[derive(Debug, Clone, Serialize)]
pub struct VaccinationStatus {
    /// The headline, age-relative determination (see [`OverallStatus`]).
    pub status: OverallStatus,
    /// Strict, age-independent flag: every series the patient is eligible for is
    /// `Complete` (every dose at every age received and valid). A correctly
    /// vaccinated 6-month-old is up-to-date but *not* yet `fully_vaccinated`.
    pub fully_vaccinated: bool,
    /// The date the patient was evaluated against (today, or a supplied date).
    pub evaluated_at: NaiveDate,
    /// `valid_from` of the schedule version used.
    pub schedule_version: NaiveDate,
    /// One entry per series in the schedule, in schedule order.
    pub by_series: Vec<SeriesStatus>,
    /// Recorded doses that matched no series at all - either an unknown product
    /// code or a known product whose class no series in this schedule asks for.
    /// These would otherwise vanish silently from the report.
    pub unmatched_doses: Vec<UnmatchedDose>,
    /// Recorded doses dropped as likely duplicates ("echoes") of an earlier dose
    /// with the same procedure code. Reported, not counted.
    pub duplicate_doses: Vec<DuplicateDose>,
}

/// The headline answer to "is this patient correctly vaccinated for their age?".
///
/// This is deliberately distinct from the strict [`VaccinationStatus::fully_vaccinated`]
/// flag: that asks the age-independent "have they had *everything* the schedule
/// ever defines?". See spec/standard.md §"Overall status".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OverallStatus {
    /// Every dose that is *due* by `evaluated_at` has been received and is valid.
    /// Doses not yet due are not held against the patient, so a perfectly
    /// on-schedule infant lands here rather than looking "partially vaccinated".
    UpToDateForAge,
    /// At least one dose that is already due is missing (or only satisfied by a
    /// dose given outside the standard schedule). This is the case the old
    /// `PartiallyVaccinated` used to cover.
    BehindForAge,
    /// No valid doses recorded at all, despite some being due.
    Unvaccinated,
    /// Cannot determine - e.g. the patient is eligible for no series.
    Unknown,
}

/// Per-series outcome.
#[derive(Debug, Clone, Serialize)]
pub struct SeriesStatus {
    pub series_id: String,
    pub display_name: String,
    pub status: SeriesCompletionStatus,
    /// Whether the patient is eligible for this series at all. When false, the
    /// completion status is `NotApplicable` and the series is excluded from the
    /// overall determination.
    pub eligible: bool,
    /// True when eligibility could not be decided for certain - currently only
    /// when a sex-restricted series meets a patient whose `gender` is
    /// `other`/`unknown`. The patient is treated as eligible, but flagged.
    pub eligibility_uncertain: bool,
    /// Total doses the series defines.
    pub doses_expected: u32,
    /// Of those, how many are *due* by `evaluated_at` (earliest_age reached).
    pub doses_due: u32,
    /// How many recorded doses were valid (within the standard schedule).
    pub doses_valid: u32,
    /// True when the patient has a valid dose for every dose due so far. This is
    /// the per-series input to the headline `UpToDateForAge` status.
    pub up_to_date_for_age: bool,
    /// Every recorded dose matched to this series, valid or not.
    pub doses_recorded: Vec<RecordedDose>,
    /// Free-text notes about the series as a whole (e.g. eligibility uncertainty).
    pub notes: Vec<String>,
}

/// A series' standing against the doses it defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SeriesCompletionStatus {
    /// All expected doses received and valid.
    Complete,
    /// At least one valid dose, but fewer than expected.
    Partial,
    /// No valid doses.
    None,
    /// Patient not eligible for this series.
    NotApplicable,
}

/// A single recorded vaccination event, assigned to a series.
#[derive(Debug, Clone, Serialize)]
pub struct RecordedDose {
    pub date: NaiveDate,
    /// Human-readable age at administration, e.g. "3mo 2w 6d".
    pub age_at_dose: String,
    pub vaccine_code: String,
    pub display: Option<String>,
    /// Which dose number in the series this was taken to be (by date order), if it
    /// landed within the expected count.
    pub assigned_dose_number: Option<u32>,
    /// True when the dose falls *within* the standard schedule (right age,
    /// interval met, not past any cutoff). False means "outside standard
    /// schedule" - the dose still happened, it just doesn't count. See §5.
    pub within_schedule: bool,
    /// When `within_schedule` is false, the specific reasons (too early, too
    /// late, interval too short, ...). Empty when the dose is fine.
    pub schedule_notes: Vec<String>,
    /// Soft cross-check warnings that do *not* affect validity - notably when the
    /// recorded dose number (FHIR `protocolApplied` or the SNOMED procedure code)
    /// disagrees with the position derived from dates. Surfaced for human review.
    pub flags: Vec<String>,
}

/// A recorded dose that belongs to no series in the loaded schedule.
#[derive(Debug, Clone, Serialize)]
pub struct UnmatchedDose {
    pub date: NaiveDate,
    pub vaccine_code: String,
    pub display: Option<String>,
    /// Why it matched nothing: unknown product code, or a known product whose
    /// class no series in this schedule version asks for.
    pub reason: String,
}

/// A recorded dose dropped as a likely duplicate of an earlier dose.
#[derive(Debug, Clone, Serialize)]
pub struct DuplicateDose {
    pub date: NaiveDate,
    pub vaccine_code: String,
    pub display: Option<String>,
    /// The procedure code shared with the kept dose (the duplicate signal).
    pub procedure_code: Option<String>,
    /// The date of the earlier dose this one duplicates.
    pub duplicate_of: NaiveDate,
}

/// Evaluate a vaccination record against a schedule.
pub fn evaluate(
    record: &VaccinationRecord,
    schedule: &Schedule,
    product_map: &ProductMap,
    evaluated_at: NaiveDate,
) -> Result<VaccinationStatus, EvaluationError> {
    // 1. Drop duplicate "echoes" before anything else, so the same physical jab
    //    recorded twice from two systems isn't counted as two doses.
    let (kept, duplicate_doses) = detect_duplicates(&record.immunisations);

    // 2. Group the schedule's series by programme, preserving the order in which
    //    each programme first appears. Series in one programme are evaluated
    //    together so its doses are allocated across their slots by date.
    let mut programme_order: Vec<&str> = Vec::new();
    let mut programme_series: HashMap<&str, Vec<&Series>> = HashMap::new();
    for s in &schedule.series {
        let programme = s.programme.as_str();
        if !programme_series.contains_key(programme) {
            programme_order.push(programme);
        }
        programme_series.entry(programme).or_default().push(s);
    }

    // 3. Evaluate each programme; collect the per-series results. A programme's
    //    doses are those whose class any of its series accepts.
    let mut series_statuses: Vec<SeriesStatus> = Vec::with_capacity(schedule.series.len());
    for programme in &programme_order {
        let group = &programme_series[*programme];
        let accepted: HashSet<&str> = group
            .iter()
            .flat_map(|s| s.accepts.iter().map(String::as_str))
            .collect();
        let programme_doses: Vec<&Immunisation> = kept
            .iter()
            .copied()
            .filter(|imm| {
                product_map
                    .class_for(&imm.vaccine_code)
                    .is_some_and(|class| accepted.contains(class))
            })
            .collect();
        series_statuses.extend(evaluate_programme(
            group,
            &programme_doses,
            record,
            evaluated_at,
        ));
    }

    // 4. Restore original schedule order for the report.
    let order: HashMap<&str, usize> = schedule
        .series
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.as_str(), i))
        .collect();
    series_statuses.sort_by_key(|st| order[st.series_id.as_str()]);

    let unmatched = find_unmatched_doses(&kept, schedule, product_map);
    let status = aggregate(&series_statuses);

    // "Fully vaccinated" is the strict sense: every series the patient is
    // eligible for is Complete, regardless of age. Distinct from the headline.
    let eligible: Vec<&SeriesStatus> = series_statuses.iter().filter(|s| s.eligible).collect();
    let fully_vaccinated = !eligible.is_empty()
        && eligible
            .iter()
            .all(|s| s.status == SeriesCompletionStatus::Complete);

    Ok(VaccinationStatus {
        status,
        fully_vaccinated,
        evaluated_at,
        schedule_version: schedule.schedule.valid_from,
        by_series: series_statuses,
        unmatched_doses: unmatched,
        duplicate_doses,
    })
}

/// Detect duplicate "echoes": records sharing a procedure code are the same act.
/// The earliest is kept; the rest are reported as duplicates. Records with no
/// procedure code are always kept (we have no duplicate signal for them).
///
/// `immunisations` is assumed date-sorted (the FHIR parser sorts), so the first
/// occurrence of a procedure code is the earliest.
fn detect_duplicates(immunisations: &[Immunisation]) -> (Vec<&Immunisation>, Vec<DuplicateDose>) {
    let mut seen: HashMap<&str, NaiveDate> = HashMap::new();
    let mut kept: Vec<&Immunisation> = Vec::new();
    let mut duplicates: Vec<DuplicateDose> = Vec::new();

    for imm in immunisations {
        match imm.procedure_code.as_deref() {
            Some(code) => match seen.get(code) {
                Some(first_date) => duplicates.push(DuplicateDose {
                    date: imm.date,
                    vaccine_code: imm.vaccine_code.clone(),
                    display: imm.display.clone(),
                    procedure_code: imm.procedure_code.clone(),
                    duplicate_of: *first_date,
                }),
                None => {
                    seen.insert(code, imm.date);
                    kept.push(imm);
                }
            },
            None => kept.push(imm),
        }
    }
    (kept, duplicates)
}

/// Evaluate all series that share one programme together, allocating the
/// programme's recorded doses across the series' dose slots by date.
fn evaluate_programme(
    group: &[&Series],
    programme_doses: &[&Immunisation],
    record: &VaccinationRecord,
    evaluated_at: NaiveDate,
) -> Vec<SeriesStatus> {
    // Eligibility per series in the group, and the doses of each series that
    // apply to this child's birth cohort. A series with no applicable dose is
    // not applicable to the child.
    let applicable: Vec<Vec<&Dose>> = group
        .iter()
        .map(|s| s.dose.iter().filter(|d| d.applies_to(record.dob)).collect())
        .collect();
    let eligs: Vec<EligibilityOutcome> = group
        .iter()
        .enumerate()
        .map(|(gi, s)| {
            let outcome = check_eligibility(&s.eligibility, record);
            if outcome.eligible && applicable[gi].is_empty() {
                EligibilityOutcome {
                    eligible: false,
                    uncertain: false,
                    note: Some(format!(
                        "no dose in this series applies to a child born on {}",
                        record.dob
                    )),
                }
            } else {
                outcome
            }
        })
        .collect();

    // Build the ordered list of dose slots from the *eligible* series, sorted by
    // the date each dose is targeted at. Each slot remembers which series it
    // belongs to (index into `group`).
    struct Slot<'a> {
        gi: usize,
        /// Index into `applicable[gi]`.
        ai: usize,
        dose: &'a Dose,
    }
    let mut slots: Vec<Slot> = Vec::new();
    for (gi, doses) in applicable.iter().enumerate() {
        if eligs[gi].eligible {
            for (ai, dose) in doses.iter().enumerate() {
                slots.push(Slot { gi, ai, dose });
            }
        }
    }
    slots.sort_by_key(|sl| sl.dose.target_age.to_date(record.dob));

    // The series an "extra" dose (beyond all slots) is attached to: the last
    // eligible series in the group.
    let last_eligible_gi = (0..group.len()).rev().find(|&gi| eligs[gi].eligible);

    // Walk the programme's doses in date order, assigning each to the next slot.
    let mut recorded_by_gi: Vec<Vec<RecordedDose>> = vec![Vec::new(); group.len()];
    let mut last_valid_date: Option<NaiveDate> = None;
    let mut filled = vec![false; slots.len()];

    for (i, imm) in programme_doses.iter().enumerate() {
        let mut schedule_notes: Vec<String> = Vec::new();
        let mut flags: Vec<String> = Vec::new();
        let mut within_schedule = true;
        let mut assigned: Option<u32> = None;

        // A dose dated before the child was born cannot have been given then,
        // so the record is wrong. Say so, and skip the age checks, whose
        // reasons would mislead.
        let before_birth = imm.date < record.dob;
        if before_birth {
            within_schedule = false;
            schedule_notes.push(format!(
                "dated before the date of birth ({}) - check the record; outside standard schedule",
                record.dob
            ));
        }

        let target_gi = if i < slots.len() {
            let slot = &slots[i];
            assigned = Some(slot.dose.number);

            // Too early.
            if let (Some(earliest), false) = (slot.dose.earliest_age, before_birth) {
                let earliest_date = earliest.to_date(record.dob);
                if imm.date < earliest_date {
                    within_schedule = false;
                    schedule_notes.push(format!(
                        "given before earliest_age {} ({}) - outside standard schedule",
                        earliest, earliest_date
                    ));
                }
            }
            // Too late (hard cutoff).
            if let Some(latest) = slot.dose.latest_age {
                let latest_date = latest.to_date(record.dob);
                if imm.date > latest_date {
                    within_schedule = false;
                    schedule_notes.push(format!(
                        "given after latest_age {} ({}) - outside standard schedule",
                        latest, latest_date
                    ));
                }
            }
            // Interval too short since the previous *valid* dose in this programme.
            if let (Some(min_int), Some(prev)) =
                (slot.dose.min_interval_from_previous, last_valid_date)
            {
                let earliest_by_interval = min_int.to_date(prev);
                if imm.date < earliest_by_interval {
                    within_schedule = false;
                    schedule_notes.push(format!(
                        "interval from previous dose < {} (needs to be on/after {}) - outside standard schedule",
                        min_int, earliest_by_interval
                    ));
                }
            }

            // Cross-check the date-derived dose number against the recorded
            // signals. Disagreement is flagged for review, never overriding.
            if let Some(recorded_n) = imm.dose_number {
                if recorded_n != slot.dose.number {
                    flags.push(format!(
                        "recorded dose number {} disagrees with position-by-date (dose {}) - sequence may be mis-keyed",
                        recorded_n, slot.dose.number
                    ));
                }
            }
            if let Some(proc_n) = dose_from_procedure(imm.procedure_display.as_deref()) {
                if proc_n != slot.dose.number {
                    flags.push(format!(
                        "procedure code indicates dose {} but by date this is dose {}",
                        proc_n, slot.dose.number
                    ));
                }
            }

            slot.gi
        } else {
            // More doses than the programme defines.
            within_schedule = false;
            schedule_notes.push("extra dose beyond the expected count for this programme".into());
            // Attach to the last eligible series so it is still reported.
            match last_eligible_gi {
                Some(gi) => gi,
                None => continue, // no eligible series in the group; ignore
            }
        };

        recorded_by_gi[target_gi].push(RecordedDose {
            date: imm.date,
            age_at_dose: age_between(record.dob, imm.date),
            vaccine_code: imm.vaccine_code.clone(),
            display: imm.display.clone(),
            assigned_dose_number: assigned,
            within_schedule,
            schedule_notes,
            flags,
        });

        if within_schedule {
            last_valid_date = Some(imm.date);
            if let Some(f) = filled.get_mut(i) {
                *f = true;
            }
        }
    }

    // A dose a later schedule version withdrew (see `Dose::withdrawn_from`) is
    // expected only if a valid recorded dose fills its slot.
    let is_withdrawn = |dose: &Dose| dose.withdrawn_from.is_some_and(|d| d <= evaluated_at);
    let mut kept: Vec<Vec<bool>> = applicable
        .iter()
        .map(|doses| doses.iter().map(|d| !is_withdrawn(d)).collect())
        .collect();
    for (slot, filled) in slots.iter().zip(&filled) {
        if *filled {
            kept[slot.gi][slot.ai] = true;
        }
    }
    let expected: Vec<Vec<&Dose>> = applicable
        .iter()
        .zip(&kept)
        .map(|(doses, kept)| {
            doses
                .iter()
                .zip(kept)
                .filter(|(_, k)| **k)
                .map(|(d, _)| *d)
                .collect()
        })
        .collect();

    // Build a SeriesStatus for each series in the group.
    group
        .iter()
        .enumerate()
        .map(|(gi, s)| {
            let elig = &eligs[gi];
            let mut notes: Vec<String> = elig.note.clone().into_iter().collect();
            for (dose, _) in applicable[gi]
                .iter()
                .zip(&kept[gi])
                .filter(|(_, k)| !**k)
            {
                if let Some(from) = dose.withdrawn_from {
                    notes.push(format!(
                        "dose {} is no longer expected: the schedule version from {from} does not have it",
                        dose.number
                    ));
                }
            }
            let doses_expected = expected[gi].len() as u32;
            let doses_due = doses_due_for(&expected[gi], record.dob, evaluated_at);

            if !elig.eligible {
                return SeriesStatus {
                    series_id: s.id.clone(),
                    display_name: s.display_name.clone(),
                    status: SeriesCompletionStatus::NotApplicable,
                    eligible: false,
                    eligibility_uncertain: elig.uncertain,
                    doses_expected,
                    doses_due,
                    doses_valid: 0,
                    up_to_date_for_age: true,
                    doses_recorded: Vec::new(),
                    notes,
                };
            }

            let recorded = std::mem::take(&mut recorded_by_gi[gi]);
            let doses_valid = recorded.iter().filter(|d| d.within_schedule).count() as u32;
            let status = if doses_valid >= doses_expected {
                SeriesCompletionStatus::Complete
            } else if doses_valid > 0 {
                SeriesCompletionStatus::Partial
            } else {
                SeriesCompletionStatus::None
            };

            SeriesStatus {
                series_id: s.id.clone(),
                display_name: s.display_name.clone(),
                status,
                eligible: true,
                eligibility_uncertain: elig.uncertain,
                doses_expected,
                doses_due,
                doses_valid,
                up_to_date_for_age: doses_valid >= doses_due,
                doses_recorded: recorded,
                notes,
            }
        })
        .collect()
}

/// How many of a series' expected doses are *due* by the evaluation date. A
/// dose is due once its `earliest_age` (or `target_age`, if no earliest is set)
/// is reached.
fn doses_due_for(doses: &[&Dose], dob: NaiveDate, evaluated_at: NaiveDate) -> u32 {
    doses
        .iter()
        .filter(|dose| {
            let due_at = dose.earliest_age.unwrap_or(dose.target_age).to_date(dob);
            due_at <= evaluated_at
        })
        .count() as u32
}

/// Parse a dose number from a SNOMED procedure code's display text, e.g.
/// "Administration of second dose of ... vaccine (procedure)" -> 2. The *first*
/// dose is often recorded with the generic administration code (no "first" in
/// it), so a `None` here just means "no explicit dose stated".
fn dose_from_procedure(display: Option<&str>) -> Option<u32> {
    let d = display?.to_ascii_lowercase();
    for (word, n) in [
        ("first", 1u32),
        ("second", 2),
        ("third", 3),
        ("fourth", 4),
        ("fifth", 5),
    ] {
        if d.contains(&format!("{} dose", word)) {
            return Some(n);
        }
    }
    None
}

/// Outcome of an eligibility check for one series.
struct EligibilityOutcome {
    eligible: bool,
    /// Eligibility could not be decided for certain (gender other/unknown on a
    /// sex-restricted series); we default to eligible and flag it.
    uncertain: bool,
    /// Optional explanation to surface to the reader.
    note: Option<String>,
}

/// Decide whether a patient is eligible for a series.
///
/// Rules (spec/standard.md §"Eligibility check"):
/// - `born_on_or_after` / `born_before` restrict the series to a birth cohort,
///   whatever the child's sex.
/// - `population` "all" is universally eligible, subject to any
///   `male_born_on_or_after` cohort restriction on males.
/// - `population` "female"/"male" requires the patient's sex to match.
/// - When the FHIR `gender` is `other`/`unknown`, we cannot apply a sex rule, so
///   we treat the patient as eligible and set `uncertain` so the determination's
///   dependence on a missing data point is visible.
fn check_eligibility(eligibility: &Eligibility, record: &VaccinationRecord) -> EligibilityOutcome {
    // A birth cohort is decided by the date of birth alone, which is always
    // known, so it is checked first and is never uncertain.
    if !in_birth_cohort(
        record.dob,
        eligibility.born_on_or_after,
        eligibility.born_before,
    ) {
        return EligibilityOutcome {
            eligible: false,
            uncertain: false,
            note: Some(format!(
                "born on {} - outside the birth cohort for this series ({})",
                record.dob,
                cohort_description(eligibility.born_on_or_after, eligibility.born_before)
            )),
        };
    }

    let gender = record.gender.as_deref();
    let is_male = gender == Some("male");
    let is_female = gender == Some("female");
    // "other", "unknown", or absent: sex-based rules cannot be applied.
    let sex_unknown = !is_male && !is_female;

    match eligibility.population.as_str() {
        "female" => {
            if is_female {
                EligibilityOutcome {
                    eligible: true,
                    uncertain: false,
                    note: None,
                }
            } else if sex_unknown {
                EligibilityOutcome {
                    eligible: true,
                    uncertain: true,
                    note: Some(
                        "female-only series; patient gender is other/unknown, treated as eligible"
                            .into(),
                    ),
                }
            } else {
                EligibilityOutcome {
                    eligible: false,
                    uncertain: false,
                    note: None,
                }
            }
        }
        "male" => {
            if is_male {
                male_cohort_outcome(eligibility, record)
            } else if sex_unknown {
                EligibilityOutcome {
                    eligible: true,
                    uncertain: true,
                    note: Some(
                        "male-only series; patient gender is other/unknown, treated as eligible"
                            .into(),
                    ),
                }
            } else {
                EligibilityOutcome {
                    eligible: false,
                    uncertain: false,
                    note: None,
                }
            }
        }
        // "all" (or anything else we don't restrict on): everyone is eligible,
        // except that a male-cohort cutoff can still exclude males born too early
        // (e.g. HPV, offered to all girls but only to boys born on/after a date).
        _ => {
            if is_male {
                male_cohort_outcome(eligibility, record)
            } else if sex_unknown && eligibility.male_born_on_or_after.is_some() {
                // A male born before the cutoff would be ineligible, so an
                // unknown-gender patient's eligibility genuinely depends on the
                // missing sex/DOB-cohort fact.
                EligibilityOutcome {
                    eligible: true,
                    uncertain: true,
                    note: Some(
                        "series restricts males by birth cohort; patient gender is other/unknown, treated as eligible"
                            .into(),
                    ),
                }
            } else {
                EligibilityOutcome {
                    eligible: true,
                    uncertain: false,
                    note: None,
                }
            }
        }
    }
}

/// Describe a birth cohort for a note, e.g. "born on or after 2024-07-01".
fn cohort_description(on_or_after: Option<NaiveDate>, before: Option<NaiveDate>) -> String {
    match (on_or_after, before) {
        (Some(from), Some(to)) => format!("born on or after {from} and before {to}"),
        (Some(from), None) => format!("born on or after {from}"),
        (None, Some(to)) => format!("born before {to}"),
        (None, None) => "any date of birth".into(),
    }
}

/// Apply a `male_born_on_or_after` cohort cutoff to a male patient.
fn male_cohort_outcome(
    eligibility: &Eligibility,
    record: &VaccinationRecord,
) -> EligibilityOutcome {
    match eligibility.male_born_on_or_after {
        Some(cutoff) if record.dob < cutoff => EligibilityOutcome {
            eligible: false,
            uncertain: false,
            note: Some(format!(
                "male born before {} - outside the eligible birth cohort",
                cutoff
            )),
        },
        _ => EligibilityOutcome {
            eligible: true,
            uncertain: false,
            note: None,
        },
    }
}

/// Collect recorded doses that belong to no series in the schedule, so they are
/// reported rather than silently dropped. Operates on the de-duplicated set.
fn find_unmatched_doses(
    kept: &[&Immunisation],
    schedule: &Schedule,
    product_map: &ProductMap,
) -> Vec<UnmatchedDose> {
    // The set of product classes any series in this schedule accepts.
    let schedule_classes: HashSet<&str> = schedule
        .series
        .iter()
        .flat_map(|s| s.accepts.iter().map(String::as_str))
        .collect();

    let mut unmatched = Vec::new();
    for imm in kept {
        match product_map.class_for(&imm.vaccine_code) {
            // Code isn't in the product map at all.
            None => unmatched.push(UnmatchedDose {
                date: imm.date,
                vaccine_code: imm.vaccine_code.clone(),
                display: imm.display.clone(),
                reason: "unknown product code (not in the product map)".into(),
            }),
            // Known product, but no series in this schedule version uses its
            // class (e.g. a 5-in-1 dose against the 2026 6-in-1 schedule).
            Some(class) if !schedule_classes.contains(class) => unmatched.push(UnmatchedDose {
                date: imm.date,
                vaccine_code: imm.vaccine_code.clone(),
                display: imm.display.clone(),
                reason: format!(
                    "product class \"{}\" has no series in this schedule version",
                    class
                ),
            }),
            // Otherwise it was handled by a series.
            Some(_) => {}
        }
    }
    unmatched
}

/// Roll the per-series outcomes up into the headline age-relative status.
fn aggregate(series: &[SeriesStatus]) -> OverallStatus {
    // Only series the patient is eligible for count toward the overall picture.
    let applicable: Vec<&SeriesStatus> = series.iter().filter(|s| s.eligible).collect();

    if applicable.is_empty() {
        return OverallStatus::Unknown;
    }

    let total_valid: u32 = applicable.iter().map(|s| s.doses_valid).sum();
    let total_due: u32 = applicable.iter().map(|s| s.doses_due).sum();
    let all_up_to_date = applicable.iter().all(|s| s.up_to_date_for_age);

    if total_valid == 0 {
        // No valid doses anywhere. If nothing was due yet (e.g. a newborn) the
        // patient is trivially up to date; otherwise they are unvaccinated.
        if total_due == 0 {
            OverallStatus::UpToDateForAge
        } else {
            OverallStatus::Unvaccinated
        }
    } else if all_up_to_date {
        OverallStatus::UpToDateForAge
    } else {
        OverallStatus::BehindForAge
    }
}

/// Render the gap between two dates as a compact human age string like
/// "3mo 2w 6d". Used for "age at dose" in the report. Calendar-aware: whole
/// months are counted from the date of birth, clamping to the end of a shorter
/// month, and the remaining days are split into weeks and days. Counting from
/// the date of birth, not month by month, stops the day of the month slipping
/// after a short month. Matches ageBetween() in js/greenbook.js. A date before
/// birth has no age and renders as "before birth".
fn age_between(dob: NaiveDate, when: NaiveDate) -> String {
    if when < dob {
        return "before birth".into();
    }
    let after = |months: u32| dob.checked_add_months(Months::new(months));
    let mut months = 0u32;
    while after(months + 1).is_some_and(|d| d <= when) {
        months += 1;
    }
    let anchor = after(months).unwrap_or(dob);
    let days = (when - anchor).num_days().max(0) as u32;
    let (years, months) = (months / 12, months % 12);
    let (weeks, leftover) = (days / 7, days % 7);
    let mut parts = Vec::new();
    if years > 0 {
        parts.push(format!("{}y", years));
    }
    if months > 0 {
        parts.push(format!("{}mo", months));
    }
    if weeks > 0 {
        parts.push(format!("{}w", weeks));
    }
    if leftover > 0 || parts.is_empty() {
        parts.push(format!("{}d", leftover));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::age_between;
    use chrono::NaiveDate;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn counts_months_from_the_date_of_birth() {
        // Counting month by month would slip from the 29th to the 28th after
        // February and give "11mo 3w 5d".
        assert_eq!(age_between(d("2024-10-29"), d("2025-10-24")), "11mo 3w 4d");
        assert_eq!(age_between(d("2024-10-29"), d("2025-10-29")), "1y");
        assert_eq!(age_between(d("2025-10-29"), d("2025-12-24")), "1mo 3w 4d");
    }

    #[test]
    fn a_leap_day_birthday_is_reached_on_the_last_day_of_february() {
        assert_eq!(age_between(d("2024-02-29"), d("2025-02-28")), "1y");
        assert_eq!(age_between(d("2024-02-29"), d("2025-02-27")), "11mo 4w 1d");
    }

    #[test]
    fn the_day_of_birth_and_before_it() {
        assert_eq!(age_between(d("2025-10-29"), d("2025-10-29")), "0d");
        assert_eq!(
            age_between(d("2025-10-29"), d("2024-12-24")),
            "before birth"
        );
    }
}
