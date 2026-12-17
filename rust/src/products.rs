// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Product maps: which vaccine products count as which product class.
//!
//! A product map is written by a person at the level of the generic product:
//! each entry names a product class, its antigens, and the generic products
//! (dm+d VTMs or VMPs) that belong to it. A generated `.codelist` file beside
//! the map lists every code that counts as that entry: the generic products,
//! the actual products and packs beneath them, and their brands. The engine
//! matches a recorded code exactly against those codelists, so it needs no
//! terminology server. `product-codelists` regenerates the codelists with
//! `sct`. See spec/standard.md, "Product Mapping File".
//!
//! Product maps are versioned like schedules. Each version is a dated file,
//! `product-map-<jurisdiction>-<coding-system>-<valid_from>.toml`, and holds
//! every product known at its date. An evaluation uses the version in force on
//! the evaluation date.

use crate::codelist::parse_members;
use crate::error::ScheduleError;
use crate::versions::{covers, effective_ends, RangeProblem};
use chrono::NaiveDate;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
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
    /// Short identifier, unique within the map.
    pub id: String,
    pub display: String,
    /// Conformance class (e.g. "6-in-1", "MMR"). A dose conforms to a schedule
    /// series when the series `accepts` its product's class. This is the unit
    /// the Green Book names. The `antigens` list below is used only for the
    /// antigen-coverage view, not for conformance.
    pub product_class: String,
    pub antigens: Vec<String>,
    /// The generic products whose codes make up this entry. The codelist
    /// generator expands each one; the engine reads only the codelist.
    pub generic_products: Vec<String>,
    /// The generated codelist, relative to the product map file.
    pub codelist: String,
    #[serde(default)]
    pub notes: Option<String>,
}

/// One recorded code's match: the entry it belongs to and its term.
#[derive(Debug, Clone)]
struct CodeMatch {
    product: usize,
    term: String,
}

#[derive(Debug, Clone)]
pub struct ProductMap {
    pub coding_system: String,
    pub valid_from: NaiveDate,
    pub valid_to: Option<NaiveDate>,
    pub products: Vec<Product>,
    by_code: HashMap<String, CodeMatch>,
}

impl ProductMap {
    /// The product map entry a recorded code belongs to, if any.
    pub fn product_for(&self, code: &str) -> Option<&Product> {
        self.by_code.get(code).map(|m| &self.products[m.product])
    }

    pub fn antigens_for(&self, code: &str) -> Option<&[String]> {
        self.product_for(code).map(|p| p.antigens.as_slice())
    }

    /// The conformance class for a product code, if known.
    pub fn class_for(&self, code: &str) -> Option<&str> {
        self.product_for(code).map(|p| p.product_class.as_str())
    }

    /// The code's term, as its codelist records it.
    pub fn display_for(&self, code: &str) -> Option<&str> {
        self.by_code.get(code).map(|m| m.term.as_str())
    }

    /// How many distinct codes the map recognises.
    pub fn code_count(&self) -> usize {
        self.by_code.len()
    }
}

/// Load one product map file and the codelists its entries name. Unknown keys,
/// a `valid_to` before `valid_from`, a repeated entry id, an entry with no
/// generic products, a missing or empty codelist, a generic product missing
/// from its own codelist, and one code claimed by entries of different classes
/// or antigens are all errors.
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
    let base = path.parent().unwrap_or(Path::new("."));
    let mut ids = HashSet::new();
    let mut by_code: HashMap<String, CodeMatch> = HashMap::new();
    for (index, product) in file.product.iter().enumerate() {
        if !ids.insert(product.id.as_str()) {
            return Err(invalid(format!(
                "product id `{}` is listed twice",
                product.id
            )));
        }
        if product.generic_products.is_empty() {
            return Err(invalid(format!(
                "product `{}` lists no generic products",
                product.id
            )));
        }
        let codelist_path = base.join(&product.codelist);
        let text = fs::read_to_string(&codelist_path).map_err(|e| {
            invalid(format!(
                "product `{}`: cannot read codelist {}: {e}",
                product.id,
                codelist_path.display()
            ))
        })?;
        let members = parse_members(&text).map_err(|problem| {
            invalid(format!(
                "product `{}`: codelist {}: {problem}",
                product.id,
                codelist_path.display()
            ))
        })?;
        if members.is_empty() {
            return Err(invalid(format!(
                "product `{}`: codelist {} has no members",
                product.id,
                codelist_path.display()
            )));
        }
        for generic in &product.generic_products {
            if !members.iter().any(|m| &m.code == generic) {
                return Err(invalid(format!(
                    "product `{}`: generic product {generic} is not in its codelist {}; regenerate the codelists",
                    product.id,
                    codelist_path.display()
                )));
            }
        }
        for member in members {
            if let Some(existing) = by_code.get(&member.code) {
                let other = &file.product[existing.product];
                if other.product_class != product.product_class
                    || other.antigens != product.antigens
                {
                    return Err(invalid(format!(
                        "code {} is in the codelists of products `{}` ({}) and `{}` ({}), which differ",
                        member.code, other.id, other.product_class, product.id, product.product_class
                    )));
                }
                continue;
            }
            by_code.insert(
                member.code,
                CodeMatch {
                    product: index,
                    term: member.term,
                },
            );
        }
    }
    Ok(ProductMap {
        coding_system: file.coding_system,
        valid_from: file.valid_from,
        valid_to: file.valid_to,
        products: file.product,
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
