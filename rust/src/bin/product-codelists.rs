// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Generate the `.codelist` files that product maps name, using `sct`.
//!
//!   product-codelists [--check] [PRODUCT-MAP...]
//!
//! For each entry of each SNOMED CT product map (by default every
//! `rules/product-map-*.toml` whose coding system is `snomed-uk-dm`), expand
//! the entry's generic products with `sct ecl expand` into every code that
//! counts as that product: the generic products and everything beneath them,
//! the packs that contain any of those, and the brands of the actual products.
//! A codelist whose membership is unchanged is left alone. A changed or new
//! one gets fresh front matter and `sct codelist add` writes its members, so
//! the file follows sct's convention and records the SNOMED CT release used.
//!
//! `--check` writes nothing and exits 1 if any codelist differs from what the
//! current release gives. `sct` finds its database as usual; set SCT_DB to
//! choose one. Exit status 2 means sct failed.

use chrono::Local;
use greenbook::codelist::parse_members;
use greenbook::products::ProductMapFile;
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const CODING_SYSTEM: &str = "snomed-uk-dm";
const PACKAGE: &str = "781405001 |Medicinal product package|";
const CONTAINS: &str = "774160008 |Contains clinical drug|";
const TRADE_FAMILY: &str = "9191801000001103 |Trade family|";

fn main() -> ExitCode {
    let mut check = false;
    let mut maps: Vec<PathBuf> = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--check" => check = true,
            "-h" | "--help" => {
                println!("Usage: product-codelists [--check] [PRODUCT-MAP...]");
                return ExitCode::SUCCESS;
            }
            _ => maps.push(PathBuf::from(arg)),
        }
    }
    if maps.is_empty() {
        maps = default_maps();
    }
    match run(&maps, check) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn default_maps() -> Vec<PathBuf> {
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules = rules.canonicalize().unwrap_or(rules);
    let mut maps: Vec<PathBuf> = fs::read_dir(&rules)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("product-map-") && n.ends_with(".toml"))
                })
                .collect()
        })
        .unwrap_or_default();
    maps.sort();
    maps
}

/// Returns Ok(true) when every codelist is current (or was written), and
/// Ok(false) when `--check` found a difference.
fn run(maps: &[PathBuf], check: bool) -> Result<bool, String> {
    let mut current = true;
    for map_path in maps {
        let raw = fs::read_to_string(map_path)
            .map_err(|e| format!("cannot read {}: {e}", map_path.display()))?;
        let map: ProductMapFile =
            toml::from_str(&raw).map_err(|e| format!("{}: {e}", map_path.display()))?;
        if map.coding_system != CODING_SYSTEM {
            println!(
                "skip   {} (coding system `{}`, not {CODING_SYSTEM})",
                map_path.display(),
                map.coding_system
            );
            continue;
        }
        let base = map_path.parent().unwrap_or(Path::new("."));
        let map_name = map_path.file_name().unwrap().to_string_lossy().to_string();
        for product in &map.product {
            let path = base.join(&product.codelist);
            let ecl = expression(&product.generic_products);
            let wanted = expand(&ecl)?;
            let existing = match fs::read_to_string(&path) {
                Ok(text) => Some((
                    parse_members(&text)
                        .map_err(|p| format!("{}: {p}", path.display()))?
                        .into_iter()
                        .map(|m| m.code)
                        .collect::<BTreeSet<_>>(),
                    front_matter_value(&text, "created"),
                    front_matter_value(&text, "version")
                        .and_then(|v| v.parse::<u32>().ok())
                        .unwrap_or(0),
                )),
                Err(_) => None,
            };
            if let Some((members, _, _)) = &existing {
                if *members == wanted {
                    println!("ok     {} ({} codes)", path.display(), wanted.len());
                    continue;
                }
            }
            let added: Vec<_> = match &existing {
                Some((members, _, _)) => wanted.difference(members).cloned().collect(),
                None => wanted.iter().cloned().collect(),
            };
            let removed: Vec<_> = match &existing {
                Some((members, _, _)) => members.difference(&wanted).cloned().collect(),
                None => Vec::new(),
            };
            if check {
                current = false;
                println!(
                    "DIFFER {}: {} to add, {} to remove{}",
                    path.display(),
                    added.len(),
                    removed.len(),
                    if existing.is_none() { " (missing)" } else { "" }
                );
                continue;
            }
            let today = Local::now().date_naive().to_string();
            let (created, version) = match &existing {
                Some((_, created, version)) => (created.clone().unwrap_or(today.clone()), *version),
                None => (today.clone(), 0),
            };
            let stem = path.file_stem().unwrap().to_string_lossy().to_string();
            let front = front_matter(
                &stem,
                &product.id,
                &product.display,
                &map_name,
                &ecl,
                &created,
                &today,
                version,
            );
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            fs::write(&path, front).map_err(|e| format!("{}: {e}", path.display()))?;
            add_members(&path, &wanted)?;
            println!(
                "wrote  {} ({} codes: {} added, {} removed)",
                path.display(),
                wanted.len(),
                added.len(),
                removed.len()
            );
        }
    }
    Ok(current)
}

/// Everything that counts as the generic products: themselves and their
/// descendants, the packs containing any of those, and the brands (trade
/// families) of the actual products beneath them.
fn expression(generic_products: &[String]) -> String {
    let generic = generic_products
        .iter()
        .map(|g| format!("<< {g}"))
        .collect::<Vec<_>>()
        .join(" OR ");
    format!(
        "({generic}) OR (< {PACKAGE} : {CONTAINS} = ({generic})) OR ((>! ({generic})) AND (< {TRADE_FAMILY}))"
    )
}

fn expand(ecl: &str) -> Result<BTreeSet<String>, String> {
    let output = Command::new("sct")
        .args(["ecl", "expand", ecl])
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("cannot run sct: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "sct ecl expand failed for {ecl}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let codes: BTreeSet<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_digit()))
        .map(String::from)
        .collect();
    if codes.is_empty() {
        return Err(format!("sct ecl expand matched nothing for {ecl}"));
    }
    Ok(codes)
}

fn add_members(path: &Path, codes: &BTreeSet<String>) -> Result<(), String> {
    let mut child = Command::new("sct")
        .args(["codelist", "add"])
        .arg(path)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run sct: {e}"))?;
    {
        let stdin = child.stdin.as_mut().expect("piped stdin");
        for code in codes {
            writeln!(stdin, "{code}").map_err(|e| format!("writing to sct: {e}"))?;
        }
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("waiting for sct: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "sct codelist add failed for {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

/// A YAML single-quoted scalar.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

#[allow(clippy::too_many_arguments)]
fn front_matter(
    stem: &str,
    product_id: &str,
    display: &str,
    map_name: &str,
    ecl: &str,
    created: &str,
    updated: &str,
    version: u32,
) -> String {
    format!(
        "---
id: {stem}
title: {title}
description: {description}
terminology: SNOMED CT
created: {created}
updated: {updated}
version: {version}
status: draft
licence: AGPL-3.0-or-later
copyright: {copyright}
appropriate_use: {appropriate_use}
misuse: {misuse}
methodology: {methodology}
authors:
- name: Marcus Baw
  role: author
---

# concepts
",
        title = quoted(&format!("{display} (UK dm+d)")),
        description = quoted(&format!(
            "Every SNOMED CT code that counts as product `{product_id}` in greenbook's {map_name}: its generic products, the actual products and packs beneath them, and their brands. Generated by product-codelists; do not edit by hand."
        )),
        copyright = quoted(
            "Copyright 2026 Marcus Baw and Baw Medical Ltd. SNOMED CT content © IHTSDO, used under the NHS England national licence."
        ),
        appropriate_use = quoted(
            "Matching a vaccine code in a child's immunisation record to its product class and antigens, in greenbook's evaluation against the UK routine childhood schedule."
        ),
        misuse = quoted(
            "Not a complete list of vaccines, not clinically validated, and not for prescribing, stock control or any purpose outside greenbook."
        ),
        methodology = quoted(&format!("sct ecl expand \"{ecl}\"")),
    )
}

/// A top-level value from the front matter, unquoted.
fn front_matter_value(text: &str, key: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        if let Some(value) = line.strip_prefix(&format!("{key}:")) {
            return Some(value.trim().trim_matches('\'').to_string());
        }
    }
    None
}
