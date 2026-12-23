# The Standard

This document defines the data formats and evaluation semantics. It is implementation-neutral: any language that can parse TOML and JSON can implement a conforming evaluator.

---

## File Format: `schedule.toml`

### Design principles

- [TOML](https://toml.io/) (Tom's Obvious Minimal Language)
- Human-readable without training; editable by clinical informaticians, ideally with GUI tooling support
- Plain text, not a specialist language. SNOMED CT ECL, FHIR (`PlanDefinition`, `ImmunizationRecommendation`) and a custom rule language were considered as the authoring format and not chosen: each needs a specialist to read, and FHIR's schedule resources were not designed for dated versions. The aim is that a clinician can read a schedule file and check it against the Green Book without help
- Strongly typed (TOML's type system prevents YAML-style ambiguities)
- Schedule is **series-centric** for authoring; the CLI `render` command produces the **age-centric** table for publication
- Each schedule version is a separate dated file
- Global by design with a `jurisdiction` block to determine where it's applicable.
- Files are tracked in git, giving a full audit trail of who changed what and when
- Loading is strict. A key the format does not define, such as a misspelling or a retired field name, is an error, so a mistake cannot pass silently

### Directory structure

Both kinds of canonical source - schedule versions and product mappings - live together in a single top-level `rules/` directory. A filename prefix carries the kind, so the two are unmistakable and each globs cleanly (`schedule-*.toml`, `product-map-*.toml`):

```
rules/
  schedule-uk-2026-01-01.toml      # current schedule
  schedule-uk-2020-01-01.toml
  schedule-uk-2015-09-01.toml
  ...
  product-map-uk-snomed-dm-2006-11-01.toml   # UK SNOMED drug extension product map
  codelists/
    uk-snomed-dm-mmr.codelist                # generated: every code that counts as one product map entry
    ...
```

After the `schedule-` prefix, a schedule file is named `<jurisdiction>-<valid_from>` so its effective date is inferable from the name without parsing the file. A product map is named `product-map-<jurisdiction>-<coding-system>-<valid_from>`. The codelists its entries name are generated; see "Product Mapping File".

The format is global by design (the `jurisdiction` block carries the country and authority), so adding a second jurisdiction needs no format change - the jurisdiction code is already in the filename, so the flat layout absorbs new countries directly:

```
rules/
  schedule-uk-2026-01-01.toml
  schedule-us-2026-01-01.toml
  product-map-uk-snomed-dm-2006-11-01.toml
  product-map-us-cvx-2026-01-01.toml
```

Should one jurisdiction's history grow large enough to warrant it, files may later be grouped into per-kind or per-country subdirectories (`rules/uk/schedule-2026-01-01.toml`) without a format change. No non-UK data exists yet.

The jurisdiction code is `UK`. ISO 3166-1 alpha-2 assigns the United Kingdom the code `GB` ("United Kingdom of Great Britain and Northern Ireland"), which does include Northern Ireland - but because the label "Great Britain" reads as excluding it, this project uses the ISO 3166 exceptionally-reserved code `UK` to make the UK-wide scope of the Green Book unambiguous. (The BCP 47 language tag stays `en-GB`; there is no `en-UK`.)

### Full annotated example

The values illustrate the format and are not kept up to date with the schedule; the schedule files themselves are in `rules/`.

```toml
# =============================================================================
# NHS Routine Childhood Immunisation Schedule
# =============================================================================
# This file is the primary computable representation of the schedule.
# The PDF chapter is generated from this file - not the other way around.
#
# To propose a change: copy this file with the new valid_from date as the
# filename, edit it, and open a pull request.
# =============================================================================

[jurisdiction]
country = "UK"                          # ISO 3166 exceptionally-reserved code; used instead of the primary alpha-2 "GB" so the UK-wide scope (incl. Northern Ireland) is unambiguous
country_name = "United Kingdom"
schedule_authority = "UKHSA"
schedule_authority_url = "https://www.gov.uk/government/organisations/uk-health-security-agency"
product_coding_system = "snomed-uk-dm" # snomed-uk-dm | cvx | amt | snomed-int
language = "en-GB"                     # BCP 47 (https://www.rfc-editor.org/info/bcp47)

[schedule]
valid_from = "2026-01-01"
valid_to = "2029-12-31" # optional; if omitted, the next version's valid_from defines the end
supersedes = "2020-01-01"
source_document = "Green Book Chapter 11, updated 30 March 2026"
source_url = "https://assets.publishing.service.gov.uk/media/..."
change_summary = """
  Added 18-month vaccination appointment.
  See CHANGELOG.md for full details.
"""

# ---------- SERIES ----------
# One [[series]] block per vaccination programme.
# antigens references IDs defined in the [[antigen]] registry below.

[[series]]
id = "6in1-primary"
display_name = "6-in-1"
description = """
  Primary immunisation against diphtheria, tetanus, pertussis (whooping cough),
  polio, Hib (Haemophilus influenzae type b) and hepatitis B.
"""
programme = "6-in-1"         # series in one programme share their doses
accepts = ["6-in-1"]         # conformance: doses of these product classes match this series
antigens = ["diphtheria", "tetanus", "pertussis", "polio", "hib", "hepatitis-b"]  # coverage only

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "8 weeks"
earliest_age = "8 weeks"

[[series.dose]]
number = 2
target_age = "12 weeks"
earliest_age = "10 weeks"
min_interval_from_previous = "4 weeks"

[[series.dose]]
number = 3
target_age = "16 weeks"
earliest_age = "14 weeks"
min_interval_from_previous = "4 weeks"


[[series]]
id = "rotavirus-primary"
display_name = "Rotavirus"
description = "Primary immunisation against rotavirus gastroenteritis."
programme = "rotavirus"
accepts = ["Rotavirus"]
antigens = ["rotavirus"]

[series.eligibility]
population = "all"
notes = "First dose must be given before 15 weeks. Course must be completed by 24 weeks."

[[series.dose]]
number = 1
target_age = "8 weeks"
earliest_age = "6 weeks"
latest_age = "14 weeks 6 days"   # hard cutoff - do not give after 15 weeks

[[series.dose]]
number = 2
target_age = "12 weeks"
min_interval_from_previous = "4 weeks"
latest_age = "23 weeks 6 days"   # hard cutoff - course must complete by 24 weeks


[[series]]
id = "menb-primary"
display_name = "MenB"
description = "Immunisation against meningococcal group B disease."
programme = "menb"
accepts = ["MenB"]
antigens = ["meningococcal-b"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "8 weeks"
earliest_age = "8 weeks"

[[series.dose]]
number = 2
target_age = "16 weeks"
earliest_age = "14 weeks"
min_interval_from_previous = "4 weeks"

[[series.dose]]
number = 3
target_age = "12 months"
earliest_age = "12 months"
min_interval_from_previous = "6 months"


[[series]]
id = "pcv-primary"
display_name = "PCV (pneumococcal)"
description = "Immunisation against pneumococcal disease."
programme = "pcv"
accepts = ["PCV"]
antigens = ["pneumococcal"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "12 weeks"
earliest_age = "8 weeks"

[[series.dose]]
number = 2
target_age = "12 months"
earliest_age = "12 months"
min_interval_from_previous = "8 weeks"


[[series]]
id = "hib-menc-booster"
display_name = "Hib/MenC booster"
description = "Booster providing additional protection against Hib and meningococcal group C."
programme = "hib-menc"
accepts = ["Hib/MenC"]
antigens = ["hib", "meningococcal-c"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "12 months"
earliest_age = "12 months"


[[series]]
id = "mmr-primary"
display_name = "MMR (first dose)"
description = "First dose of measles, mumps and rubella vaccine."
programme = "mmr"
accepts = ["MMR"]
antigens = ["measles", "mumps", "rubella"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "12 months"
earliest_age = "12 months"


[[series]]
id = "mmr-second"
display_name = "MMR (second dose)"
description = "Second dose of measles, mumps and rubella vaccine."
programme = "mmr"
accepts = ["MMR"]
antigens = ["measles", "mumps", "rubella"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 2
target_age = "3 years 4 months"
earliest_age = "3 years"
min_interval_from_previous = "1 month"


[[series]]
id = "hpv-primary"
display_name = "HPV"
description = """
  Immunisation against human papillomavirus types causing cervical cancer
  and other HPV-related cancers.
"""
programme = "hpv"
accepts = ["HPV"]
antigens = ["hpv"]
school_year = 8              # offered in school year 8; see "Historical Versioning"

[series.eligibility]
population = "all"
notes = """
  All females up to 25th birthday.
  Males born on or after 2006-09-01 up to 25th birthday.
"""
male_born_on_or_after = "2006-09-01"

[[series.dose]]
number = 1
target_age = "12 years"     # delivered in school year 8
earliest_age = "11 years 6 months"

[[series.dose]]
number = 2
target_age = "13 years"
min_interval_from_previous = "6 months"


[[series]]
id = "tdap-ipv-booster"
display_name = "Td/IPV booster (3-in-1 teenage booster)"
description = "Booster against tetanus, diphtheria and polio."
programme = "td-ipv"
accepts = ["Td/IPV"]
antigens = ["tetanus", "diphtheria", "polio"]

[series.eligibility]
population = "all"

[[series.dose]]
number = 1
target_age = "14 years"     # school year 9
earliest_age = "13 years 6 months"


# ---------- ANTIGEN REGISTRY ----------
# Short IDs used in series blocks map to SNOMED CT concepts here.
# SNOMED CT concept codes are international and stable.
# These IDs are intended to be stable across schedule versions and jurisdictions.

[[antigen]]
id = "diphtheria"
display_name = "Diphtheria"
snomed_concept = "397430003"
snomed_description = "Diphtheria caused by Corynebacterium diphtheriae (disorder)"

[[antigen]]
id = "tetanus"
display_name = "Tetanus"
snomed_concept = "76902006"
snomed_description = "Tetanus (disorder)"

[[antigen]]
id = "pertussis"
display_name = "Pertussis (whooping cough)"
snomed_concept = "27836007"
snomed_description = "Pertussis (disorder)"

[[antigen]]
id = "polio"
display_name = "Poliomyelitis"
snomed_concept = "398102009"
snomed_description = "Acute poliomyelitis (disorder)"

[[antigen]]
id = "hib"
display_name = "Haemophilus influenzae type b (Hib)"
snomed_concept = "709410003"
snomed_description = "Haemophilus influenzae type b infection (disorder)"

[[antigen]]
id = "hepatitis-b"
display_name = "Hepatitis B"
snomed_concept = "66071002"
snomed_description = "Viral hepatitis type B (disorder)"

[[antigen]]
id = "rotavirus"
display_name = "Rotavirus"
snomed_concept = "18624000"
snomed_description = "Disease caused by Rotavirus (disorder)"

[[antigen]]
id = "meningococcal-b"
display_name = "Meningococcal group B"
snomed_concept = "1354584007"
snomed_description = "Meningococcal infectious disease caused by Neisseria meningitidis serogroup B (disorder)"

[[antigen]]
id = "meningococcal-c"
display_name = "Meningococcal group C"
snomed_concept = "1388517009"
snomed_description = "Meningococcal infectious disease caused by Neisseria meningitidis serogroup C (disorder)"

[[antigen]]
id = "pneumococcal"
display_name = "Pneumococcal disease"
snomed_concept = "16814004"
snomed_description = "Pneumococcal infectious disease (disorder)"

[[antigen]]
id = "measles"
display_name = "Measles"
snomed_concept = "14189004"
snomed_description = "Measles (disorder)"

[[antigen]]
id = "mumps"
display_name = "Mumps"
snomed_concept = "36989005"
snomed_description = "Mumps (disorder)"

[[antigen]]
id = "rubella"
display_name = "Rubella"
snomed_concept = "36653000"
snomed_description = "Rubella (disorder)"

[[antigen]]
id = "hpv"
display_name = "Human papillomavirus (HPV)"
snomed_concept = "240532009"
snomed_description = "Human papillomavirus infection (disorder)"
```

---

## Product Mapping File: `rules/product-map-*.toml`

FHIR records contain product codes (SNOMED CT). The product map bridges each code to two things: its `product_class` (the conformance unit the Green Book names, used to match doses to series) and the `antigens` it covers (used for the disease-coverage view). See [conformance vs coverage](./conformance-vs-coverage.md).

### Matching real records

Records code the same vaccine at different levels. NHS England's sandbox records use the actual product a manufacturer makes, such as `12238911000001100` "Cervarix vaccine suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)". Other systems record the pack, the brand ("Cervarix"), or the generic product. In the SNOMED CT UK drug extension all of these sit beneath, or are tied to, one generic product, so matching through the hierarchy finds the product's meaning whichever level was recorded.

The product map is therefore written by a person at the level of the generic product, and a generated codelist holds every code that counts as each entry:

- Each `[[product]]` entry names a `product_class`, its `antigens`, and its `generic_products`: the dm+d VTM (the vaccine regardless of form) where the VTM matches the class exactly, or the VMPs (the generic product in a given form) where it does not. Each code carries its SNOMED CT fully specified name as a comment.
- Each entry's `codelist` is a `.codelist` file in [sct](https://github.com/pacharanero/sct)'s plain-text format, generated by `s/product-codelists`. It lists the generic products and everything beneath them, the packs that contain any of them, and the brands of the actual products: in ECL, `(<< G) OR (< 781405001 |Medicinal product package| : 774160008 |Contains clinical drug| = (<< G)) OR ((>! (<< G)) AND (< 9191801000001103 |Trade family|))`. The expression is recorded in each codelist's front matter.
- The engines match a recorded code exactly against the codelists, so neither needs a terminology server at run time. `sct` is needed only to regenerate the codelists, after an entry changes or when a new SNOMED CT release adds products.

Choose the generic products with care. A VTM can cover vaccines that must not count: the VTM "Pneumococcal vaccine" also covers the polysaccharide vaccine PPV23 and the adult-only Capvaxive, so the PCV entry lists its conjugate VMPs instead. The VTM "Meningococcal group B vaccine" covers Trumenba, which is not interchangeable with Bexsero, so the MenB entry lists the Bexsero VMP. Read a new or changed codelist before committing it.

A code may appear in two entries only when they agree on class and antigens, as a brand spanning two forms of one vaccine does. A code in two entries that differ is a load error.

A code SNOMED CT has retired is not in any codelist, because the expansion covers only active concepts, so a record carrying one is reported as an unknown product. Matching retired codes through SNOMED CT's historical associations is [roadmap](./roadmap.md) work.

### Files and versions

The mapping is a separate file per coding system so it can be maintained independently and shared across jurisdictions using the same coding system. The codelists live in `rules/codelists/`, named `<jurisdiction>-<coding-system>-<entry id>.codelist`.

Product maps are versioned like schedules. Each version is a dated file with a `valid_from` and an optional `valid_to` in its header, and the same range rules apply: versions are half-open, the next version's `valid_from` ends one without a `valid_to`, and duplicates or overlaps are load errors. Each version holds every product known at its date, old and current, because a product's antigen composition is intrinsic and the schedule decides whether its class conforms at a given date. A new version is added when an entry's class or antigens change, so that an evaluation at an earlier date keeps the mapping that applied then. Regenerating a codelist for a new SNOMED CT release adds codes without changing their meaning, so it does not need a new version.

An evaluation uses one product map version: the one in force on the evaluation date for the coding system the schedule names in `jurisdiction.product_coding_system`. A date no version covers is an error. `evaluate-auto` selects the version from the rules directory; `evaluate` and `--product-map` take an explicit file.

Like schedules, product maps load strictly: an unknown key, a repeated entry id, an entry with no generic products, a missing or empty codelist, a generic product missing from its own codelist, or a `valid_to` before `valid_from` is an error.

When products change over time, a historical dose of the old product counts toward the antigens it actually covered, not those of the replacement. Antigen-level evaluation handles this naturally: a Pediacel (5-in-1) dose counts toward diphtheria/tetanus/pertussis/polio/Hib but not hepatitis B, even when the schedule that applies to the patient now expects 6-in-1. The test suite must exercise both the 5-in-1 → 6-in-1 transition and the MMRV → MMR case, where the non-overlapping varicella antigen makes the substitution lossy in the opposite direction.

### Example

Two entries from `rules/product-map-uk-snomed-dm-2006-11-01.toml`:

```toml
coding_system = "snomed-uk-dm"
coding_system_url = "https://snomed.info/sct"
valid_from = "2006-11-01"

[[product]]
id = "mmr"
display = "MMR vaccine"
product_class = "MMR"
antigens = ["measles", "mumps", "rubella"]
generic_products = [
  "9895811000001107", # Measles + Mumps + Rubella vaccine (product)
]
codelist = "codelists/uk-snomed-dm-mmr.codelist"

[[product]]
id = "pcv"
display = "Pneumococcal conjugate vaccine"
product_class = "PCV"
antigens = ["pneumococcal"]
generic_products = [
  "3439111000001102",  # Pneumococcal polysaccharide conjugated vaccine suspension for injection 0.5ml vials (product)
  "10245211000001108", # Pneumococcal polysaccharide conjugated vaccine (adsorbed) suspension for injection 0.5ml pre-filled syringes (product)
]
codelist = "codelists/uk-snomed-dm-pcv.codelist"
```

Part of the generated `rules/codelists/uk-snomed-dm-mmr.codelist`, which holds 18 codes: the VTM, three generic products, their actual products and packs, and the brands Priorix, M-M-RVAXPRO and M-M-R II.

```
---
id: uk-snomed-dm-mmr
title: MMR vaccine (UK dm+d)
terminology: SNOMED CT
snomed_release: 2026-11-18
methodology: 'sct ecl expand "(<< 9895811000001107) OR ..."'
...
---

# concepts

9895811000001107 Measles + Mumps + Rubella vaccine
4639811000001109 Measles, Mumps and Rubella vaccine (live) powder and solvent for solution for injection 0.5ml vials
4621611000001106 Priorix vaccine powder and solvent for solution for injection 0.5ml vials (GlaxoSmithKline UK Ltd)
9312401000001102 Priorix
...
```

---

## FHIR Input Format

### Minimum viable input bundle

```json
{
  "resourceType": "Bundle",
  "type": "collection",
  "entry": [
    {
      "resource": {
        "resourceType": "Patient",
        "id": "patient-1",
        "birthDate": "2023-08-15"
      }
    },
    {
      "resource": {
        "resourceType": "Immunization",
        "status": "completed",
        "vaccineCode": {
          "coding": [{
            "system": "http://snomed.info/sct",
            "code": "39114911000001105",
            "display": "Infanrix Hexa vaccine (product)"
          }]
        },
        "patient": { "reference": "Patient/patient-1" },
        "occurrenceDateTime": "2023-10-16",
        "protocolApplied": [{
          "doseNumberPositiveInt": 1
        }]
      }
    }
  ]
}
```

Sources of FHIR vaccination records compatible with this format:

- NHS Digital Immunisation FHIR API ([`NHSDigital/immunisation-fhir-api`](https://github.com/uk-gov-mirror/nhsdigital.immunisation-fhir-api), now private; the link goes to the uk-gov-mirror copy)
- NIMS (National Immunisation Management System) exports
- GP system exports (EMIS, SystmOne) via [GP Connect](https://digital.nhs.uk/services/gp-connect)

Multiple `Immunization` resources in a single bundle constitute the complete patient record. Records from different sources (GP, school immunisation, pharmacy) can be composed into a single bundle for evaluation.

---

## Evaluation Logic

### Eligibility check

Before evaluating a series for a patient, check every condition in its `eligibility` table. All of them must hold:

1. `born_on_or_after` and `born_before` - the birth cohort. If present, the patient's date of birth must be on or after the first date and before the second. This applies whatever the patient's sex. A patient outside the cohort makes the series `NotApplicable`.
2. `population` - if `"all"`, proceed. If `"female"` or `"male"`, check patient sex from the `Patient` resource.
3. `male_born_on_or_after` - if present and patient is male, check DOB >= this date. If DOB is before this date, mark series as `NotApplicable`.

A single dose can carry its own birth cohort in a `[series.dose.eligibility]` table with the same `born_on_or_after` and `born_before` keys. A dose whose cohort excludes the patient is not expected of them: it is never due, and it does not count towards the series' total. If no dose of a series applies to the patient, the series is `NotApplicable`.

This is how one schedule version expresses a change that depends on date of birth. From 1 January 2026 the second MMR dose is due at 18 months for children born on or after 1 July 2024, and at 3 years 4 months for children born before that date:

```toml
[[series.dose]]
number = 2
target_age = "18 months"

[series.dose.eligibility]
born_on_or_after = "2024-07-01"

[[series.dose]]
number = 2
target_age = "3 years 4 months"

[series.dose.eligibility]
born_before = "2024-07-01"
```

Both bounds are half-open: `born_on_or_after` includes its date and `born_before` excludes it, so two cohorts that meet at one date do not overlap and leave no gap. A cohort whose `born_on_or_after` is not before its `born_before` is empty, and the loader rejects it.

When the FHIR `Patient.gender` field is `other` or `unknown`, the evaluator treats the patient as eligible for any sex-restricted series and attaches an uncertainty flag to the result so downstream consumers can see that the determination depends on a missing data point.

### Two questions: conformance and coverage

Evaluation answers two distinct questions, with two different matching rules. See [conformance vs coverage](./conformance-vs-coverage.md).

- **Schedule conformance** - "did the patient receive the doses the Green Book asked for, at valid ages and intervals?" The Green Book names *products* per appointment, so conformance matches a dose to a series by **product class**, not antigen overlap. This is what determines series completion and overall status below.
- **Antigen coverage** - "what diseases is the patient protected against?" Computed separately by aggregating the antigens of every product received, independent of series. (Deferred; the data model supports it additively.)

Matching by product class is what prevents a 6-in-1 dose - which contains Hib, tetanus, diphtheria and polio - from being incorrectly counted against the Hib/MenC or Td/IPV booster series.

### Dose validity (conformance)

A dose belongs to a series if the product's `product_class` is one of the classes the series `accepts`. A matched dose is **within the standard schedule** if all of:

1. The date of administration is on or after `earliest_age` (calculated from DOB).
2. If `latest_age` is set, the date is on or before that age.
3. The interval from the previous valid dose is >= `min_interval_from_previous`.

A dose that fails any of these checks was still given - the FHIR record is evidence the event happened - but it falls **outside the standard schedule**. This can run in either direction: too early (before `earliest_age`, or short of the minimum interval) or too late (after a `latest_age` cutoff). Such a dose is recorded as received, labelled "outside standard schedule" with the specific reason, and does not count toward series completion. For doses with a hard `latest_age` cutoff - rotavirus being the clearest case, where late administration carries a real intussusception risk - not counting it is clinically required; for marginal cases the label is a flag for human review rather than a clinical ruling. "Outside standard schedule" is preferred over "invalid": the dose is a real clinical event, just not one that satisfies the course.

A dose dated before the patient's date of birth is outside the standard schedule too, for a different reason: it cannot have been given on that date, so the record is wrong. Its note says the date is before birth and asks for the record to be checked, in place of an earliest-age reason, and its age at dose is shown as "before birth". It still fills a dose slot in date order, so the child's status stays conservative until someone corrects the record.

A dose whose product class no series in the applicable schedule accepts (e.g. a 5-in-1 dose against a 6-in-1 schedule) conforms to nothing in that version and is surfaced as unmatched rather than counted.

### Programmes

Every series names a `programme`, and the series that share a programme are evaluated together. The clearest case is MMR: the first-dose series (`mmr-primary`) and the second-dose series (`mmr-second`) are both in programme `mmr`. The programme's recorded doses are allocated across its dose slots (ordered by target age) one dose per slot, in **date order**. So the earliest MMR dose fills MMR dose 1, the next fills MMR dose 2, and `min_interval_from_previous` for dose 2 is measured from dose 1. Matching each series independently against every dose would flag a correctly vaccinated child's dose 2 as an "extra" under the first-dose series and their dose 1 as "too early" under the second, which is wrong.

A programme's recorded doses are every dose whose product class is accepted by at least one of its series. A series can accept more than one class: from January 2026 the Green Book counts "MMR-containing vaccine (as MMR or MMRV)" towards the MMR doses, so an MMR series in a 2026 schedule can accept `["MMR", "MMRV"]`.

A dose counts once in **each** programme that accepts its class. An MMRV dose protects against varicella as well as measles, mumps and rubella, so it can fill a slot in programme `mmr` and a slot in programme `varicella` at the same time. Within one programme a dose fills at most one slot.

The programme is named explicitly, not inferred from the classes, for two reasons. A programme's accepted classes can change from one schedule version to the next, and an effective schedule can hold series from both versions. And two programmes can accept the same class on purpose, as `mmr` and `varicella` both accept MMRV.

### Dose sequencing

Which physical dose is dose 1, dose 2, ...? Three signals can indicate it, none reliable alone across UK source systems:

- the **date** of administration (relative order);
- `protocolApplied.doseNumberPositiveInt` in the FHIR record;
- the SNOMED **procedure** code (in the [`UKCore-VaccinationProcedure`](https://fhir.hl7.org.uk/StructureDefinition/Extension-UKCore-VaccinationProcedure) extension, distinct from the dm+d *product* code in `vaccineCode`), whose concept can name the dose - e.g. "Administration of *second dose* of ...". Note the *first* dose is often recorded with the generic administration code, so the procedure code reliably indicates dose 2+ but not always dose 1.

The recorded dose number and procedure code are **entered by people**, who can get them wrong. So **date order is authoritative** for allocation, and the other two are cross-checks: a disagreement raises a soft `flag` on the `RecordedDose` (it does not affect validity) for human review, rather than overriding the dates.

### Duplicate doses ("echoes")

The Immunisation API draws on several upstream systems, and the same physical vaccination is frequently recorded **twice with different dates** - e.g. one system digitally notifies the dose, and a GP surgery separately keys it in by hand using the date the paper notification arrived. Counting both would inflate the course. Where two records carry the **same procedure code** they are taken to be the same act: the earliest is kept and the rest are reported as `duplicate_doses` rather than counted. (Records without a procedure code carry no duplicate signal and are all kept.)

### Series completion

Per series, against the doses defined for it:

- `Complete` - all expected doses received and valid
- `Partial` - at least one valid dose but fewer than expected
- `None` - no valid doses
- `NotApplicable` - patient not eligible for this series (see eligibility)

Each series is additionally annotated with whether each outstanding dose is **due** (its `earliest_age` is on or before `evaluated_at`) or **not yet due**. This is what separates "a dose that should have been given by now is missing" from "the patient simply hasn't reached the age for the next dose", and it drives the headline status below.

### Overall status

"Is this person fully vaccinated?" is ambiguous, so evaluation reports two complementary determinations.

**Up-to-date for age** is the headline, age-relative answer - "are there gaps that should have been filled by now?":

- `UpToDateForAge` - every dose that is *due* by `evaluated_at` has been received and is valid; doses not yet due are not held against the patient
- `BehindForAge` - at least one *due* dose is missing, or is only satisfied by a dose given outside the standard schedule (this is the case the retired `PartiallyVaccinated` used to cover)
- `Unvaccinated` - no valid doses recorded at all
- `Unknown` - patient DOB missing, or no records and the evaluator cannot distinguish genuinely unvaccinated from absent data

**Fully vaccinated** is a strict, age-independent flag retained alongside the headline status: true only when every applicable series is `Complete` - every dose at every age received and valid. A correctly-vaccinated 6-month-old is `UpToDateForAge` but not yet fully vaccinated; an adult who completed the whole childhood schedule is both. Because "fully vaccinated" is loose clinical shorthand for "up to date", it is reported as an explicit, precisely-defined flag rather than as the headline term. We deliberately do *not* model a "fully immunised for life stage" status: with new vaccines added across the life course (shingles, pneumococcal for older adults, and so on) that target is a moving one requiring constant maintenance, whereas "all doses in this schedule version" is bounded and stable.

Between them these cover consumer need (1) "is this child correctly vaccinated for their age?" (the headline status) and need (2) "what are the specific gaps?" (the per-series breakdown with due/not-yet-due annotations). Two further consumer needs are foreseen but out of scope for v1 - (3) a predicted future vaccination schedule and (4) detection of record errors such as duplicates - and are tracked on the [roadmap](roadmap.md).

---

## Future extensions (designed for, not v1)

### At-risk and overriding rules

The current schedule has additional or extended series for immunocompromised children, premature infants, hepatitis B carrier contacts, and similar groups. These are out of scope for v1, but the `eligibility` structure should not preclude them. The intended model is a numerical priority on each rule, analogous to MX records in DNS: the primary schedule applies by default, and a higher-priority at-risk rule whose eligibility predicate matches overrides the primary rule for that patient. This keeps the primary schedule readable in isolation and avoids tangling at-risk logic into the default path.

### Catch-up schedules

When a patient presents late (for example a 3-year-old with no previous vaccinations), the catch-up schedule differs from the primary one. v1 evaluates only against the primary schedule and flags incomplete series. The `eligibility` structure must accommodate catch-up rules in a future version without a rewrite, and the v1 test suite includes catch-up scenarios so the structure is exercised against realistic inputs from the outset.

### Catch-up campaigns when a vaccine is introduced

When a vaccine joins the routine schedule, older children are often offered it once, in a campaign for named birth cohorts, as with MenC from 1999. Whether a child should have had a dose then depends on their date of birth and on the campaign, not only on the routine schedule: a child aged five when a campaign started may have been in its cohorts, and a child aged fifteen may not. A campaign can use the same birth-cohort conditions as a series (`born_on_or_after`, `born_before`), but it has its own dates and is not one of the routine schedule's dose slots, so it may need its own kind of series. Until campaigns are modelled, a campaign dose is judged against the routine schedule's slots like any other dose, and a child is not expected to have had one.

---

## Historical Versioning

Historical evaluation is a valid-time problem at the **dose slot** level, not a single "pick a schedule by DOB" lookup.

Each schedule file has a `valid_from` date and may optionally have a `valid_to` date. When `valid_to` is absent, the next schedule version's `valid_from` date defines the previous version's effective end. In practice versions are treated as half-open ranges: a version applies from `valid_from` up to, but not including, the next version's `valid_from` (or the day after its explicit `valid_to`). If no version covers a dose's due date, that is a data gap and the evaluator must report it rather than silently falling back.

The automatic historical evaluator builds an **effective schedule** for one patient and one evaluation date:

1. Parse patient DOB from the FHIR bundle.
2. Load all `rules/schedule-<country>-*.toml` files for the jurisdiction.
3. Ignore dose slots for a birth cohort, at series or dose level, that excludes the patient.
4. Identify each dose across versions by its series and dose number. For each version that has the dose, calculate the date it was scheduled for this patient: its `target_age`, or for a series with a `school_year`, the date the patient starts that school year.
5. Decide each dose on the earliest of those dates, counting only versions still in force on the date they scheduled it. Use only what was known on the evaluation date: ignore versions that start after it, and treat a version still in force on it as not yet ended. Take the dose from the version in force on the decision date, or leave it out if that version does not have it. The exception is a decision date that comes from a version scheduling the dose before that version started: a version that has not started cannot withdraw a dose, so if the version in force then does not have it, decide the dose instead on the earliest date a version in force on that date scheduled it.
6. If that date is after the evaluation date, take the dose from the version in force on the evaluation date instead. This keeps "what is next?" behaviour possible without pretending to know future schedule changes.
7. If any remaining slot's date, by `earliest_age` or `target_age` and up to the evaluation date, falls where no version is in force, report the gap.
8. Withdraw a dose when a later version, known on the evaluation date, has a series of the same id with `replaces_outstanding = true` that includes the patient but not that dose. From that version's start the dose is expected only if a valid recorded dose fills it; otherwise it is neither due nor counted, and the series notes that it was withdrawn.
9. Make the doses one series wherever the versions they come from agree on the series' name, programme, product classes and antigens. The series takes the eligibility of the latest of those versions.
10. Evaluate the patient's record against the resulting effective schedule using the normal conformance engine.

Deciding each dose once matters when a new version changes the age for a dose. Selecting each version's slot on its own date gives a child the dose twice or not at all whenever the change date falls between the two dates. On 1 July 2025 the first PCV dose moved from 12 to 16 weeks and the second MenB dose from 16 to 12 weeks; for a baby whose 12-week appointment came before that date and 16-week appointment after it, both doses are decided on the 12-week date, so the baby stays on the old timing, as the letter of 30 April 2025 says. Counting only versions still in force on their own date keeps a version that ended years earlier, such as one with PCV at 8 weeks, from deciding doses for a child born long after it.

The exception in step 5 covers doses introduced for a birth cohort. MenB began on 1 September 2015 at 2 months for babies born on or after 1 July 2015, and later versions give it at 8 weeks. For a baby born on 1 July 2015, 8 weeks fell on 26 August 2015, before MenB began, so without the exception the version in force that day, which had no MenB, would leave the dose out.

Step 4 uses the school year for programmes that run by school year rather than by age. HPV is given in school year 8, but its first dose's `target_age` is 12, and the 12th birthday falls in school year 7. A change that starts with a school year applies to the children in that year group, so deciding HPV doses at 12 would give the first cohort the previous version's course. From September 2014 HPV was two doses instead of three for girls starting year 8, born on or after 1 September 2001, who turned 12 a year earlier under the three-dose schedule. With `school_year = 8` every dose of the course is decided on the date the child starts year 8. The doses' ages still set when they count and fall due.

School years follow England and Wales: year N starts on 1 September of the school year in which the child turns N + 5, so year 8 starts on the first 1 September after the 12th birthday. Scotland and Northern Ireland use other cut-off dates, which greenbook does not yet model. A `school_year` after year 13 is rejected.

Step 8 is for a change that applies to doses already missed. HPV became one dose from 1 September 2023, and the [letter of 29 June 2023](https://www.gov.uk/government/publications/hpv-vaccination-programme-changes-from-september-2023-letter/hpv-vaccination-programme-changes-from-september-2023-letter) counts a teenager who had one dose of the two-dose course as fully vaccinated. The 2023 HPV series sets `replaces_outstanding = true`, so from that date a second dose scheduled by an earlier version is no longer expected. A second dose that was given still counts, rather than being reported as an extra dose.

Step 9 keeps a series whole when its eligibility changes between versions. The 5-in-1 gained a birth-cohort bound in August 2017, when the 6-in-1 replaced it for younger babies, and a baby whose 5-in-1 doses span that date still has one 5-in-1 series.

This answers the default user question: **"is this person up to date for age on <date>?"** where `<date>` defaults to today. The rarer medicolegal question "were they up to date on some past date using only knowledge available then?" uses the same evaluation date mechanism, but may need stricter provenance reporting later.

The human-readable verbose report may show the schedule-selection rationale. JSON output intentionally remains the evaluation result for now; schedule-selection metadata can be added later if a consumer needs it.

Schedule files for historical versions are curated manually, working back from the current schedule using Green Book chapter revisions and JCVI/DoH publications as sources. The change history on the GOV.UK Green Book Chapter 11 page provides a useful skeleton for reconstruction.

Provenance is file-level for v1: one `source_document` and `source_url` per schedule file is sufficient. Historical reconstruction that combines changes from several publications may later need per-series or per-dose citations, but file-level provenance is enough for the initial historical set. Pre-URL-era sources are handled by archiving the source document in this repository and citing that archived copy as the authoritative source.

Likely scope for full historical coverage: approximately 1990 to present, covering roughly 8-12 distinct schedule versions. This is a bounded, tractable curation task.
