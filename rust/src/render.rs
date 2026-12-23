// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Render a schedule as the table by age that the Green Book publishes.
//!
//! A schedule is written series by series. The published form lists, for each
//! age, the vaccines due and the diseases they protect against. Rendering one
//! from the other is how a schedule file is checked against its source
//! document, and how the published table could be generated from the data.

use crate::age::AgeOffset;
use crate::schedule::{Dose, Eligibility, Schedule, Series};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

/// One age in the table, with every dose whose target age it is.
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub age: String,
    pub doses: Vec<RowDose>,
}

/// One dose due at a row's age.
#[derive(Debug, Clone, Serialize)]
pub struct RowDose {
    pub series_id: String,
    /// The series name, with the dose number when the series has more than one.
    pub vaccine: String,
    pub diseases: Vec<String>,
    /// The ages a dose counts at, when they differ from the target age, e.g.
    /// "from 11 months" or "until 14 weeks 6 days".
    pub window: Option<String>,
    /// Who the dose is for, when not every child: sex and birth cohort.
    pub conditions: Vec<String>,
}

// Ages are ordered by the date they fall on for a fixed date of birth.
fn age_order(age: &AgeOffset) -> NaiveDate {
    age.to_date(NaiveDate::from_ymd_opt(2000, 1, 1).expect("valid date"))
}

/// The schedule's rows, ordered by age. Doses that share a target age share a
/// row, in schedule order.
pub fn rows(schedule: &Schedule) -> Vec<Row> {
    let names: HashMap<&str, &str> = schedule
        .antigen
        .iter()
        .map(|a| (a.id.as_str(), a.display_name.as_str()))
        .collect();
    let mut by_age: Vec<(AgeOffset, Vec<RowDose>)> = Vec::new();
    for series in &schedule.series {
        let numbers: BTreeSet<u32> = series.dose.iter().map(|d| d.number).collect();
        for dose in &series.dose {
            let entry = RowDose {
                series_id: series.id.clone(),
                vaccine: if numbers.len() > 1 {
                    format!("{} (dose {})", series.display_name, dose.number)
                } else {
                    series.display_name.clone()
                },
                diseases: series
                    .antigens
                    .iter()
                    .map(|a| names.get(a.as_str()).copied().unwrap_or(a).to_string())
                    .collect(),
                window: window(dose),
                conditions: conditions(series, dose),
            };
            match by_age.iter_mut().find(|(age, _)| *age == dose.target_age) {
                Some((_, doses)) => doses.push(entry),
                None => by_age.push((dose.target_age, vec![entry])),
            }
        }
    }
    by_age.sort_by_key(|(age, _)| age_order(age));
    by_age
        .into_iter()
        .map(|(age, doses)| Row {
            age: age.to_string(),
            doses,
        })
        .collect()
}

fn window(dose: &Dose) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(earliest) = dose.earliest_age {
        if earliest != dose.target_age {
            parts.push(format!("from {earliest}"));
        }
    }
    if let Some(latest) = dose.latest_age {
        parts.push(format!("until {latest}"));
    }
    if let Some(interval) = dose.min_interval_from_previous {
        parts.push(format!("at least {interval} after the previous dose"));
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn cohort(on_or_after: Option<NaiveDate>, before: Option<NaiveDate>) -> Option<String> {
    match (on_or_after, before) {
        (Some(from), Some(to)) => Some(format!("born on or after {from} and before {to}")),
        (Some(from), None) => Some(format!("born on or after {from}")),
        (None, Some(to)) => Some(format!("born before {to}")),
        (None, None) => None,
    }
}

fn conditions(series: &Series, dose: &Dose) -> Vec<String> {
    let Eligibility {
        population,
        male_born_on_or_after,
        born_on_or_after,
        born_before,
        ..
    } = &series.eligibility;
    let mut out = Vec::new();
    match (population.as_str(), male_born_on_or_after) {
        ("female", _) => out.push("girls only".to_string()),
        ("male", Some(from)) => out.push(format!("boys born on or after {from}")),
        ("male", None) => out.push("boys only".to_string()),
        (_, Some(from)) => out.push(format!("girls, and boys born on or after {from}")),
        _ => {}
    }
    out.extend(cohort(*born_on_or_after, *born_before));
    out.extend(series.school_year.map(|year| format!("school year {year}")));
    if let Some(e) = &dose.eligibility {
        out.extend(cohort(e.born_on_or_after, e.born_before));
    }
    out
}

fn heading(schedule: &Schedule) -> String {
    let meta = &schedule.schedule;
    let until = meta
        .valid_to
        .map(|d| format!(" to {d}"))
        .unwrap_or_default();
    format!(
        "{} routine immunisation schedule from {}{until}",
        schedule.jurisdiction.country, meta.valid_from
    )
}

/// Plain text, one line per dose, with the age printed on the first line of
/// each row.
pub fn to_text(schedule: &Schedule) -> String {
    let rows = rows(schedule);
    let mut lines: Vec<[String; 5]> = vec![[
        "Age".into(),
        "Vaccine".into(),
        "Diseases protected against".into(),
        "Window".into(),
        "For".into(),
    ]];
    for row in &rows {
        for (i, dose) in row.doses.iter().enumerate() {
            lines.push([
                if i == 0 {
                    row.age.clone()
                } else {
                    String::new()
                },
                dose.vaccine.clone(),
                dose.diseases.join(", "),
                dose.window.clone().unwrap_or_default(),
                dose.conditions.join("; "),
            ]);
        }
    }
    let mut widths = [0usize; 5];
    for line in &lines {
        for (w, cell) in widths.iter_mut().zip(line) {
            *w = (*w).max(cell.chars().count());
        }
    }
    let mut out = format!(
        "{}\nSource: {}\n\n",
        heading(schedule),
        schedule.schedule.source_document
    );
    for line in &lines {
        let cells: Vec<String> = line
            .iter()
            .zip(widths)
            .map(|(cell, w)| format!("{cell:<w$}"))
            .collect();
        out.push_str(cells.join("  ").trim_end());
        out.push('\n');
    }
    out
}

/// A Markdown table, one row per dose.
pub fn to_markdown(schedule: &Schedule) -> String {
    let escape = |s: &str| s.replace('|', "\\|");
    let mut out = format!(
        "## {}\n\nSource: [{}]({})\n\n| Age | Vaccine | Diseases protected against | Window | For |\n| --- | --- | --- | --- | --- |\n",
        heading(schedule),
        schedule.schedule.source_document,
        schedule.schedule.source_url
    );
    for row in rows(schedule) {
        for (i, dose) in row.doses.iter().enumerate() {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                if i == 0 { row.age.as_str() } else { "" },
                escape(&dose.vaccine),
                escape(&dose.diseases.join(", ")),
                escape(dose.window.as_deref().unwrap_or("")),
                escape(&dose.conditions.join("; ")),
            ));
        }
    }
    out
}
