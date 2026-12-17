# greenbook

[![CI](https://github.com/ohtf/greenbook/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ohtf/greenbook/actions/workflows/ci.yml)
[![Docs](https://github.com/ohtf/greenbook/actions/workflows/docs.yml/badge.svg?branch=main)](https://ohtf.github.io/greenbook/)
[![Release](https://img.shields.io/github/v/release/ohtf/greenbook)](https://github.com/ohtf/greenbook/releases/latest)
[![Licence: AGPL-3.0-or-later and CC-BY-SA-4.0](https://img.shields.io/badge/licence-AGPL--3.0--or--later%20%7C%20CC--BY--SA--4.0-blue)](#licence)

The UK routine childhood immunisation schedule as data, with every past version kept, and an engine that checks a child's FHIR vaccination record against it.

Given a record, greenbook reports whether the child is up to date for their age, which doses are missing or were given outside the schedule, and whether they have had every dose the schedule defines. It checks each dose against the schedule version that was in force when that dose fell due.

**Status:** proof of concept. It is not used in care, and its output has not been clinically validated. See [SAFETY.md](SAFETY.md). The schedule data is incomplete; [how the schedule has changed](https://ohtf.github.io/greenbook/green-book/how-the-schedule-has-changed/) lists what is captured.

Documentation, an interactive demo and a presentation: <https://ohtf.github.io/greenbook/>

## Quick start

You need a [Rust toolchain](https://rustup.rs/).

```sh
git clone https://github.com/ohtf/greenbook.git
cd greenbook
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- evaluate \
  rules/schedule-uk-2026-01-01.toml rules/product-map-uk-snomed-dm-2006-11-01.toml \
  conformance/fixtures/six-month-fully-vaccinated.json \
  --evaluated-at 2026-04-29 --format status
```

```text
Up to date for age
```

Drop `--format status` for the report on every series, or use `--format json` for the full result. To install the `greenbook` command and its shell completions:

```sh
cargo install --path rust
greenbook completions install
```

[Getting started](https://ohtf.github.io/greenbook/getting-started/) and the [walkthrough](https://ohtf.github.io/greenbook/walkthrough/) cover the rest, including `evaluate-auto`, which picks the schedule versions that applied to the child.

## Why

The Green Book's schedule is published as a PDF. There is no official machine-readable version, so every clinical system that needs the schedule has its own copy of the rules, written by hand from the PDF. Those copies can contain mistakes, they change on different timetables, and nobody outside a supplier can compare them.

The schedule also changes often, and some changes apply by date of birth. A system that applies today's schedule to every child reports the wrong doses as missing for anyone vaccinated under an earlier version.

greenbook writes each version of the schedule as a dated TOML file and evaluates records against the version that applied. The long-term aim is for the computable schedule to be the source, with the PDF and every system's rules generated from it. [Why a computable version is necessary](https://ohtf.github.io/greenbook/green-book/why-computable/) explains this in more detail.

## How it started

I started greenbook in April 2026, in my own time. I was then working as a freelance developer, through subcontractors, on NHS England's Check Children's Vaccinations project. Telling whether a child is fully vaccinated needs the schedule as data, including how it has changed, and that data did not exist, so I began writing it.

In June 2026 NHS England had my work on that project ended. An email between two companies in the supply chain, which I obtained through a subject access request, says NHS England had reviewed my social media posts, "which expressed quite strong opinions relating to NHS England and health digital policy", and judged my continued involvement too great a risk to its reputation. The same email says no concerns had been raised about my work on the project. [The Register reported the story](https://www.theregister.com/public-sector/2026/12/08/doctor-and-open-source-advocate-dumped-from-nhs-project-over-critical-social-media-posts/5314278) on 8 December 2026.

greenbook was never part of that work, and it is not an NHS England product. It could have been NHS England's. Instead it is open source, for the NHS and anyone else to use.

Marcus Baw

## Repository

| Path | What |
| --- | --- |
| [`spec/`](spec/) | The specification: file formats, evaluation rules, [ubiquitous language](spec/ubiquitous-language.md), [roadmap](spec/roadmap.md) and [open questions](spec/queries.md) |
| [`rules/`](rules/) | The schedule versions (`schedule-*.toml`), product map versions (`product-map-*.toml`), and the codelists generated from SNOMED CT that say which codes count as each product (`codelists/`) |
| [`conformance/`](conformance/) | The shared test suite: FHIR fixtures, the list of cases, and the expected output for each |
| [`rust/`](rust/) | The reference implementation, a library and a command-line tool, which also writes the expected outputs |
| [`js/`](js/) | The JavaScript implementation, which runs the demo |
| [`docs/`](docs/) | The documentation site, with the interactive demo and the presentation |
| [`s/`](s/) | Scripts for repeated tasks; see [`s/README.md`](s/README.md) |

Both implementations follow the spec independently, and the conformance suite checks they give the same answers. Another language can join by running the same suite.

To work on the project, start with [AGENTS.md](AGENTS.md), which lists the checks to run before every commit. `s/test` runs the tests, and `s/docs` serves the documentation site locally.

## Prior art

- **[ICE](https://github.com/cdsframework/ice)** (Immunization Calculation Engine), maintained by the NYC Department of Health and HLN Consulting under the [LGPL-3.0](https://www.gnu.org/licenses/lgpl-3.0.html). It covers the US (ACIP) schedule and evaluates against the current schedule. Its separation of schedule data (per-antigen configuration) from the evaluation engine ([Drools](https://www.drools.org/) rules) is worth studying. It was recognised as a [Digital Public Good](https://digitalpublicgoods.net/) in 2021.
- **[CDC CDSi](https://www.cdc.gov/vaccines/programs/iis/interop-proj/cds.html)** (Clinical Decision Support for Immunization), an implementation-neutral US specification: a logic specification plus supporting data for each antigen, versioned after each ACIP recommendation. A useful design reference, written for the US schedule.
- **UK.** [Green Book chapter 11](https://www.gov.uk/government/publications/immunisation-schedule-the-green-book-chapter-11) is published as PDFs, with a change history on the GOV.UK page. NHS England's [Immunisation FHIR API](https://github.com/uk-gov-mirror/nhsdigital.immunisation-fhir-api) stores and returns vaccination records but does not evaluate them against the schedule. The [UK Core FHIR profiles](https://github.com/uk-gov-mirror/nhsdigital.FHIR-R4-UKCORE-STAGING-MAIN) define `UKCore-Immunization`. We have not found an open, computable, versioned UK schedule.

## Test data sources

NHS England [made hundreds of its GitHub repositories private](https://www.theregister.com/software/2026/05/05/nhs-to-close-source-github-repos-over-ai-security-concerns/5224392) in 2026, including the immunisation and UK Core repositories this README links to. Those links go to copies kept by [uk-gov-mirror](https://github.com/uk-gov-mirror), which may be out of date.

Realistic FHIR immunisation test data is hard to find. These sources have been useful, and they also show how real records carry the dose number, which the engine uses as a cross-check.

- **NHS sandbox example payloads** in [`NHSDigital/immunisation-history-api`](https://github.com/uk-gov-mirror/nhsdigital.immunisation-history-api), under `sandbox/immunization-handler/v1/fhir-responses/` (`covid`, `flu`, `hpv`, `empty`). They include the `UKCore-VaccinationProcedure` extension and `protocolApplied`. greenbook's fixtures follow their shape. Their `vaccineCode` values are actual products, such as "Cervarix vaccine suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)", which is why greenbook matches codes through SNOMED CT's hierarchy rather than by brand.
- **NHS Immunisation History test data pack**, on its [test data page](https://digital.nhs.uk/developer/api-catalogue/immunisation-history-fhir/immunisation-history-fhir-api-test-data): about 120 synthetic patients with varied histories, each event carrying a date, procedure and product, and aligned to the [PDS FHIR API](https://digital.nhs.uk/developer/api-catalogue/personal-demographics-service-fhir) test patients. It is a spreadsheet in the integration environment, not downloadable JSON.
- **UK Core and NHS API examples**: the [Immunisation FHIR API](https://digital.nhs.uk/developer/api-catalogue/immunisation-fhir-api), the deprecated [NHS England FHIR examples on Simplifier](https://simplifier.net/guide/NHSDigital/Home/Examples/AllExamples/Immunization), and the [GP Connect Immunization examples](https://developer.nhs.uk/apis/gpconnect-1-3-0/accessrecord_structured_development_fhir_examples_immunizations.html).
- **SNOMED codes.** The dose number is carried as a SNOMED procedure code in the [`UKCore-VaccinationProcedure`](https://fhir.hl7.org.uk/StructureDefinition/Extension-UKCore-VaccinationProcedure) extension, separate from the dm+d product code in `vaccineCode`. UK MMR and MMRV procedure and product codes are listed by [NHS Networks](https://networks.nhs.uk/blog/snomed-procedure-and-product-codes-for-mmrv-vaccines/), and the pattern for coding doses is described in the [SNOMED COVID-19 implementation guide](https://docs.snomed.org/implementation-guides/snomed-ct-guide-for-covid-19/2-coding-covid-19-related-data/2.5-prevention-treatment-and-education). Second and later doses usually have their own procedure code; a first dose is often recorded with the generic administration code.

## Licence

The code is licensed under the [AGPL-3.0-or-later](LICENSE). The documentation, specification and other written content are licensed under [CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt). [REUSE.toml](REUSE.toml) records which applies to each file.

SNOMED CT concept identifiers in the schedule and product map files belong to SNOMED International and are used under its licence. The schedule content is derived from the Green Book and other UKHSA publications, which are © Crown copyright and published under the [Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/).
