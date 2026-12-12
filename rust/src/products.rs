// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Product maps: each product code's conformance class and antigens.
//!
//! Product maps are versioned like schedules. Each version is a dated file,
//! `product-map-<jurisdiction>-<coding-system>-<valid_from>.toml`, and holds
//! every product known at its date. An evaluation uses the version in force on
//! the evaluation date. See spec/standard.md, "Product Mapping File".

use crate::error::ScheduleError;
use crate::versions::{covers, effective_ends, RangeProblem};
use chrono::NaiveDate;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductMapFile {
    pub coding_system: String,
    #[serde(default)]
    pub coding_system_url: Option<String>,
    /// The first date this version of the map applies to.
    pub valid_from: NaiveDate,
    /// The last date this version applies to. When absent, the next version's
    /// `valid_from` ends it.
    #[serde(default)]
    pub valid_to: Option<NaiveDate>,
    #[serde(default)]
    pub last_verified: Option<NaiveDate>,
    #[serde(default)]
    pub verification_notes: Option<String>,
    #[serde(default)]
    pub product: Vec<Product>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Product {
    pub code: String,
    pub display: String,
    /// Conformance class (e.g. "6-in-1", "MMR"). A dose conforms to a schedule
    /// series when the series `accepts` its product's class. This is the unit
    /// the Green Book names. The `antigens` list below is used only for the
    /// antigen-coverage view, not for conformance.
    pub product_class: String,
    pub antigens: Vec<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ProductMap {
    pub coding_system: String,
    pub valid_from: NaiveDate,
    pub valid_to: Option<NaiveDate>,
    by_code: HashMap<String, Product>,
}

impl ProductMap {
    pub fn antigens_for(&self, code: &str) -> Option<&[String]> {
        self.by_code.get(code).map(|p| p.antigens.as_slice())
    }

    /// The conformance class for a product code, if known.
    pub fn class_for(&self, code: &str) -> Option<&str> {
        self.by_code.get(code).map(|p| p.product_class.as_str())
    }

    pub fn display_for(&self, code: &str) -> Option<&str> {
        self.by_code.get(code).map(|p| p.display.as_str())
    }
}

/// Load one product map file. Unknown keys, a `valid_to` before `valid_from`,
/// and a product code listed twice are errors.
pub fn load_product_map(path: &Path) -> Result<ProductMap, ScheduleError> {
    let raw = fs::read_to_string(path)?;
    let file: ProductMapFile = toml::from_str(&raw)?;
    let invalid = |reason: String| ScheduleError::InvalidProductMap {
        path: path.display().to_string(),
        reason,
    };
    if file.valid_to.is_some_and(|to| to < file.valid_from) {
        return Err(invalid(format!(
            "valid_to is before valid_from {}",
            file.valid_from
        )));
    }
    let mut by_code = HashMap::new();
    for product in file.product {
        let code = product.code.clone();
        if by_code.insert(code.clone(), product).is_some() {
            return Err(invalid(format!("product code `{code}` is listed twice")));
        }
    }
    Ok(ProductMap {
        coding_system: file.coding_system,
        valid_from: file.valid_from,
        valid_to: file.valid_to,
        by_code,
    })
}

/// One dated version of a product map, with its effective end date.
#[derive(Debug, Clone)]
pub struct ProductMapVersion {
    pub path: PathBuf,
    pub map: ProductMap,
    pub effective_to: Option<NaiveDate>,
}

/// Find every `product-map-<country>-*.toml` in `rules_dir` for one coding
/// system, sorted by `valid_from`, with their effective ranges checked.
pub fn load_product_map_versions(
    rules_dir: &Path,
    country: &str,
    coding_system: &str,
) -> Result<Vec<ProductMapVersion>, ScheduleError> {
    let prefix = format!("product-map-{}-", country.to_ascii_lowercase());
    let mut versions = Vec::new();
    for entry in fs::read_dir(rules_dir)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !path.is_file() || !name.starts_with(&prefix) || !name.ends_with(".toml") {
            continue;
        }
        let map = load_product_map(&path)?;
        if map.coding_system == coding_system {
            versions.push(ProductMapVersion {
                path,
                map,
                effective_to: None,
            });
        }
    }
    if versions.is_empty() {
        return Err(ScheduleError::NoProductMaps {
            country: country.to_string(),
            coding_system: coding_system.to_string(),
            dir: rules_dir.display().to_string(),
        });
    }
    versions.sort_by_key(|v| v.map.valid_from);
    let ranges: Vec<_> = versions
        .iter()
        .map(|v| (v.map.valid_from, v.map.valid_to))
        .collect();
    let ends = effective_ends(&ranges).map_err(|problem| match problem {
        RangeProblem::Duplicate(d) => ScheduleError::DuplicateProductMapVersion {
            coding_system: coding_system.to_string(),
            valid_from: d.to_string(),
        },
        RangeProblem::Inverted(d) => ScheduleError::InvalidProductMap {
            path: d.to_string(),
            reason: "valid_to is before valid_from".into(),
        },
        RangeProblem::Overlap(a, b) => ScheduleError::OverlappingProductMapVersions {
            coding_system: coding_system.to_string(),
            first: a.to_string(),
            second: b.to_string(),
        },
    })?;
    for (version, end) in versions.iter_mut().zip(ends) {
        version.effective_to = end;
    }
    Ok(versions)
}

/// The product map version in force on `date`. A date no version covers is an
/// error, never a silent fallback.
pub fn product_map_for_date(
    versions: &[ProductMapVersion],
    date: NaiveDate,
) -> Result<&ProductMapVersion, ScheduleError> {
    versions
        .iter()
        .find(|v| covers(v.map.valid_from, v.effective_to, date))
        .ok_or_else(|| ScheduleError::NoProductMapForDate {
            coding_system: versions
                .first()
                .map(|v| v.map.coding_system.clone())
                .unwrap_or_default(),
            date: date.to_string(),
        })
}
