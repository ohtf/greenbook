# Roadmap

Where greenbook is and what comes next. It tracks the gap between the [specification](./) and the implementation. Edit it as work lands: when an item is done, tick it, then move it to [Done](#done) as a one-line entry or delete it. Open design questions live in [queries.md](./queries.md).

Legend: [x] done, [~] in progress or partially done, [ ] not started. `R<number>` codes identify work items and `HS-<number>` codes identify house-style audit items. Codes are never renumbered or reused. Items marked **(nightly)** are in the [nightly queue](#nightly-queue).

## Status

The engine parses a FHIR R4 bundle, loads a TOML schedule and a product map, and reports for each series whether the child is up to date, which doses fall outside the schedule, which doses match nothing, and which are duplicates. `evaluate-auto` checks each dose against the schedule version in force when it fell due. Series accept a list of product classes and name their programme, so one dose can count in two programmes, and series and doses can be limited to a birth cohort. Product maps are dated versions. The Rust reference and the JavaScript implementation agree on every case in the shared conformance suite.

The weak point is the schedule data. Twelve schedule versions exist (2006, 2010, 2013, 2014, 2015, 2016, 2017, 2019, 2020, September 2023, July 2025 and January 2026), and they cover every date from November 2006 without a gap. Nothing before November 2006 is covered, so `evaluate-auto` stops for children born before about September 2006, and HPV for girls from September 2008 is not yet captured (R30). [SAFETY.md](../SAFETY.md) records this as hazard H3. The years before 2006 (R6, R7) are the priority.

## Guiding principle

Build the format and engine correctly so that historical versions, at-risk rules and catch-up rules are additions, not rewrites. Judge every design choice against that test.

## Open work

### Schedule data

Clinical content. Each change needs a cited source and a human review before it merges. None of these items are for the nightly queue.

- [ ] **R30 - HPV from September 2008.** `schedule-uk-2006-11-01.toml` runs to 30 November 2010, but HPV vaccine for girls in school year 8 began in September 2008, with a catch-up to 18 from 2009. HPV is decided when a girl starts school year 8, so for girls who started it from September 2008 to September 2010, born from 1 September 1995 to 31 August 1998, `evaluate-auto` expects no HPV dose. Find the 2008 programme letter and end the 2006 version on 31 August 2008, with a version from 1 September 2008. Those girls' infant doses fall before November 2006, so they meet the gap error first until R7.
- [ ] **R6 - Find the 1992 and 1996 Green Book editions** and any earlier schedule documents, through an archive or library search.
- [ ] **R7 - Capture the schedule back to about 1990,** in small reviewed slices, once R6 has found the sources.

### Engine and output

- [ ] **R8 - Antigen coverage in the reference output.** Add `by_antigen` to the Rust engine and the expected outputs. The JavaScript engine computes it for the demo today and drops it before comparison.
- [ ] **R9 - Reconcile the types with the spec (nightly).** `spec/rust-impl.md` describes an `Interval` type and fields that have drifted from `rust/src/schedule.rs`. Make the document match the code, or note where the code should change. Done when every struct in `rust-impl.md` matches the code or carries a note.
- [ ] **R10 - Predicted future schedule.** List the doses a child has not yet reached the age for, with dates, assuming no schedule change.
- [ ] **R28 - Separate the age a dose counts from and the age it is due.** `earliest_age` means both. Where the Green Book allows a dose earlier than its appointment (the second MMR dose from 15 months in the 2025 chapter, MenACWY from 10 years), a schedule file has to choose: an early earliest age marks children behind before their appointment, and a late one reports an early but valid dose as outside the schedule. The 2025 and 2026 files choose the second, which fails safe. Add a separate due age.
- [ ] **R29 - Conformance cases across schedule versions.** Each conformance case names one schedule file, so a child whose doses fell due under more than one version cannot be tested: every teenager, and children born around the 2025 changes. Let a case name the rules directory instead and select versions by due date, as `evaluate-auto` does, and port that selection (`effective_schedule_for_versions` in `rust/src/schedule.rs`) to the JavaScript engine, which has none. Done when a case spanning two versions passes in both engines.
- [ ] **R25 - Match retired codes.** A code SNOMED CT has retired, such as `10582301000001108` (a Prevenar 13 syringe concept retired in 2010), is in no codelist, so a record carrying one is reported as an unknown product. SNOMED CT records what replaced each retired concept. Add retired concepts whose replacement is in a codelist when generating it. Needs an sct database built with the association reference sets (`sct ndjson --refsets all`, then `sct sqlite`), a long build; and dm+d retirements may lack replacements, so check that first. Done when a record carrying `10582301000001108` counts as PCV, or this item records why it cannot.
- [ ] **R26 - Report generic products no entry covers.** At each SNOMED CT release, list the generic products beneath an entry's VTM that no product map entry covers, both the ones left out on purpose (PPV23, Capvaxive, Trumenba) and new ones (a new form or a new vaccine), so a person decides each. A `--report` mode for `s/product-codelists`. Done when the report lists those three as left out, and a new generic product under a covered VTM shows up in it.
- [ ] **R12 - Other record-quality checks.** Implausibly spaced doses and other record errors that are distinct from schedule non-conformance, such as a product recorded on a date when it was not in use in the UK. That one needs each product's dates of use in the product map.

### Command-line tool

- [ ] **R13 - `validate <schedule>`.** Logical checks beyond what loading already enforces: dose numbers in order (allowing two doses with the same number in different birth cohorts), a minimum interval on every dose after the first, earliest age not after target age.
- [ ] **R15 - `diff <a> <b>`.** Compare two schedule versions, for reviewing changes.

### Tests

- [ ] **R17 - HPV fixtures.** Add conformance cases for a partly vaccinated teenager and for an unvaccinated older child. Waits for R29: a teenager's infant doses fell due under schedules the 2026 file does not describe (a 5-in-1 dose is unmatched against it), so the case has to select versions by date. Done when both cases pass in both engines.
- [ ] **R20 - Use the MMR catch-up scenarios (nightly).** Turn the scenarios in [`test-data/mmr-test-scenarios.md`](../test-data/mmr-test-scenarios.md) into tests, or record why a scenario cannot be tested yet. Done when each scenario is a test or has a note.
- [ ] **R21 - A late presenter.** A child who first presents at three with no vaccinations. Catch-up rules are deferred, so the case records what the engine says today.

## House-style audit

Audit of 2026-12-07 against [pacharanero/house-style](https://github.com/pacharanero/house-style). HS-1 to HS-17 and HS-19 are done. The open item:

- [ ] **HS-18 - A hero image in the README.** A screenshot of the demo dashboard near the top. Check it at the README's rendered width.

Not applicable: `tauri-gui.md` and `ui.md` (the demo is a static page, not an application), `library-extraction.md` (one crate, no extracted engine yet) and `mcp.md` (no MCP server).

## Nightly queue

The [nightly runbook](./nightly.md) picks from this list, in this order. Each item is small, needs no clinical judgement, and has a stated test for done. Add an item here only when it meets those conditions.

1. R9
2. R20

## Deferred

Out of scope for now. The format and engine must not rule them out.

- **At-risk and overriding rules.** A numbered priority on eligibility rules, like DNS MX records: a higher-priority rule that matches replaces the primary one. See [standard.md](./standard.md), "Future extensions".
- **Catch-up schedules.** Different from evaluating against the routine schedule. The engine currently reports incomplete series.
- **Catch-up campaigns when a vaccine is introduced.** One-off offers to older birth cohorts, such as MenC from 1999. See [standard.md](./standard.md), "Catch-up campaigns when a vaccine is introduced".
- **Seasonal programmes.** The children's flu vaccine is offered every autumn by age or school year, which does not fit a series of doses at set ages. Evaluation leaves it out for now.
- **The schedule as a dataset of its own.** The schedule and product files could be published separately from the engine, with their own identity, so that a standards body or the schedule's publisher could adopt and maintain them. They are useful without greenbook's engine.
- **Other jurisdictions.** The jurisdiction code is already in each file name, so another country's files can sit beside the UK's in `rules/` with no format change.

## Done

- Baseline, CI, and the first design decisions: conformance by product class, the status model, doses outside the standard schedule, eligibility by sex.
- The current-schedule engine: programmes, dose sequencing by date with cross-checks, duplicate detection, unmatched doses.
- Historical versions: selection by due date, `evaluate-auto`, `versions`, the source corpus, and schedule versions for 2006, 2010 and 2014.
- House-style audit items HS-1 to HS-15: licensing and REUSE, CI hardening, SAFETY.md, Dependabot, docs, scripts and agent instructions.
- HS-16: the CLI resets SIGPIPE, so piping its output into `head` no longer panics.
Once we've settled tt   ne, c   uld we g     ck t       ur  ne, which is bring the current schedule up t     tend   ur three lf f   ur, lf five. R sixnd R seven s   tt were essentlly crting verifbly c    rrectnd c   mpleterchive    f c mpuble b    ut cciti    n schedules, which in itselfnd setely is semi-useful t   sll number     f pe    ple.- HS-17: the README opens with CI, docs, release and licence badges, each linking to its source.
- HS-19: `s/check-docs-nav`, run in CI, checks every docs page is in the nav or excluded.
- R19: conformance case `historical-pediacel-2006`, a 5-in-1 dose checked against the 2006 schedule.
- R18: conformance cases `sex-unknown-hpv` and `male-born-before-hpv-cohort`, on synthetic rules, cover every eligibility rule that depends on sex, including the `eligibility_uncertain` flag.
- R11: a dose dated before birth is outside the standard schedule with a note to check the record, and its age shows as "before birth". Conformance case `dose-dated-before-birth`.
- R2: in the 2026 schedule file the one-year doses (MMR, PCV, MenB, Hib/MenC) count from 12 months, as Green Book chapter 11 says, not from 11 months. The 11 months came from the first sketch of the format in the April 2026 scoping conversation and had no stated reason.
- MenACWY counts for the teenage MenC booster in `schedule-uk-2013-06-01.toml` and `schedule-uk-2014-09-01.toml`, because the MenACWY letter of 22 June 2015 makes it a direct replacement and some teenagers who turned 14 before September 2015 had it instead (decided 2026-12-23).
- R5: versions from 1 July 2016 (infant MenC withdrawn), 1 August 2017 (6-in-1), 1 September 2019 (HPV for boys), 1 January 2020 (PCV at 12 weeks and one year for babies born from that date) and 1 September 2023 (HPV in one dose) close the gap from September 2016 to August 2023, from PHE's and UKHSA's published schedules and the letters announcing each change. A series can name the school year it is offered in (`school_year`), so HPV courses follow the version in force when a child starts year 8, and a version can withdraw doses already outstanding (`replaces_outstanding`), so a teenager who had one HPV dose of two is complete from 1 September 2023.
- R3: `schedule-uk-2010-12-01.toml` ends on 31 May 2013, and `schedule-uk-2013-06-01.toml` withdraws the MenC dose at four months and adds rotavirus for babies born on or after 1 May 2013 and the teenage MenC booster, from PHE's poster of the routine schedule from June 2013 and the letters of 30 April and 7 May 2013.
- R4: `schedule-uk-2014-09-01.toml` ends on 31 August 2015, and `schedule-uk-2015-09-01.toml` adds MenB for babies born on or after 1 July 2015 and MenACWY in place of the teenage MenC booster, from PHE's summer 2015 schedule and the letters of 22 June 2015.
- R27: `evaluate-auto` decides each dose (series and dose number) once across schedule versions, on the earliest date a version still in force then scheduled it, so a change in a dose's timing no longer gives a child the dose twice or not at all. Fixed lost MMR and PCV doses for children born around November 2009, and gap errors from other birth cohorts' doses.
- R1: the schedule from 1 July 2025 (`schedule-uk-2025-07-01.toml`, from Green Book chapter 11 of 28 May 2025) and from 1 January 2026 (rewritten from the chapter of 30 March 2026 and the MMRV letter of 31 October 2025): MenB and PCV timing, Hib/MenC withdrawn, the 18-month appointment by birth cohort, MMRV and varicella by birth cohort, HPV in one dose, and the pre-school and MenACWY boosters. MMRV, varicella and MenACWY product entries added.
- R14: `greenbook render <schedule>` prints a schedule as its table by age, as text, Markdown or JSON, with each dose's window and who it is for, for checking a schedule file against its source.
- R24: product matching goes through the SNOMED CT hierarchy. Product map entries are written at generic-product level, and `s/product-codelists` generates a `.codelist` per entry with `sct`: the generic products, the actual products and packs beneath them, and their brands. Real records' actual-product codes now match; the fixtures use them, and case `hpv-cervarix-product-pack-and-generic` matches one vaccine coded three ways.
- Schedule data review: Marcus reviews every change to `rules/` before it merges, and `s/check-schedule-sources` reports unreviewed updates to the published schedule each night. Decided 2026-12-12.
- R22: v0.1.0, the first release, published as a GitHub Release on 2026-12-12.
- R23: releases are GitHub Releases only, with no binaries, crates.io or npm, while greenbook is a proof of concept. Decided 2026-12-12.
- 2026-12: series accept a list of product classes and name their programme; birth-cohort conditions on series and doses; dated product maps; the release process; the schedule changelog; the documentation pass.
- R16: `greenbook version [--format text|json]`, with `--version`, `-V`, `-v` and `-version` printing the same line.
