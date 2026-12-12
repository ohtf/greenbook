// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("empty age string")]
    Empty,

    #[error("expected a unit after number {0}")]
    MissingUnit(u32),

    #[error("unknown age unit `{0}` (expected days/weeks/months/years)")]
    UnknownUnit(String),

    #[error("invalid number `{0}`")]
    InvalidNumber(String),
}

#[derive(Debug, Error)]
pub enum ScheduleError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("toml parse error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("age parse error: {0}")]
    Age(#[from] ParseError),

    #[error("series `{series}` references unknown antigen `{antigen}`")]
    UnknownAntigen { series: String, antigen: String },

    #[error("series `{series}` is invalid: {reason}")]
    InvalidSeries { series: String, reason: String },

    #[error("no schedule versions found for country `{country}` in {dir}")]
    NoScheduleVersions { country: String, dir: String },

    #[error("duplicate schedule version `{0}`")]
    DuplicateScheduleVersion(String),

    #[error("schedule version `{valid_from}` has valid_to before valid_from")]
    InvalidScheduleRange { valid_from: String },

    #[error("schedule versions overlap: `{first}` and `{second}`")]
    OverlappingScheduleVersions { first: String, second: String },

    #[error("no schedule version for country `{country}` covers {date}")]
    NoScheduleForDate { country: String, date: String },

    #[error("product map `{path}` is invalid: {reason}")]
    InvalidProductMap { path: String, reason: String },

    #[error("no `{coding_system}` product maps found for country `{country}` in {dir}")]
    NoProductMaps {
        country: String,
        coding_system: String,
        dir: String,
    },

    #[error("duplicate `{coding_system}` product map version `{valid_from}`")]
    DuplicateProductMapVersion {
        coding_system: String,
        valid_from: String,
    },

    #[error("`{coding_system}` product map versions overlap: `{first}` and `{second}`")]
    OverlappingProductMapVersions {
        coding_system: String,
        first: String,
        second: String,
    },

    #[error("no `{coding_system}` product map version covers {date}")]
    NoProductMapForDate { coding_system: String, date: String },
}

#[derive(Debug, Error)]
pub enum FhirError {
    #[error("json parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("bundle is missing a Patient resource")]
    NoPatient,

    #[error("Immunization is missing a SNOMED vaccineCode")]
    MissingVaccineCode,

    #[error("could not parse FHIR date/dateTime `{0}`")]
    BadDate(String),
}

#[derive(Debug, Error)]
pub enum EvaluationError {
    #[error("schedule references unknown antigen `{0}` not in the antigen registry")]
    UnknownAntigen(String),
}
