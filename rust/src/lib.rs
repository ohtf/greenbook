// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

pub mod age;
pub mod codelist;
pub mod error;
pub mod evaluate;
pub mod fhir;
pub mod products;
pub mod render;
pub mod schedule;
pub mod versions;

pub use age::AgeOffset;
pub use error::{EvaluationError, FhirError, ParseError, ScheduleError};
pub use evaluate::{
    evaluate, DuplicateDose, OverallStatus, RecordedDose, SeriesCompletionStatus, SeriesStatus,
    UnmatchedDose, VaccinationStatus,
};
pub use fhir::{parse_fhir_bundle, Immunisation, VaccinationRecord};
pub use products::{
    load_product_map, load_product_map_versions, product_map_for_date, Product, ProductMap,
    ProductMapVersion,
};
pub use schedule::{
    effective_schedule_for_versions, load_effective_schedule_for_date, load_schedule,
    load_schedule_versions, Antigen, Dose, DoseEligibility, Eligibility, HistoricalSchedule,
    Jurisdiction, Schedule, ScheduleSelection, ScheduleVersion, ScheduleVersionSummary, Series,
};
