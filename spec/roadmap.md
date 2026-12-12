# Roadmap

Where greenbook is and what comes next. It tracks the gap between the [specification](./) and the implementation. Edit it as work lands: when an item is done, tick it, then move it to [Done](#done) as a one-line entry or delete it. Open design questions live in [queries.md](./queries.md).

Legend: [x] done, [~] in progress or partially done, [ ] not started. `R<number>` codes identify work items and `HS-<number>` codes identify house-style audit items. Codes are never renumbered or reused. Items marked **(nightly)** are in the [nightly queue](#nightly-queue).

## Status

The engine parses a FHIR R4 bundle, loads a TOML schedule and a product map, and reports for each series whether the child is up to date, which doses fall outside the schedule, which doses match nothing, and which are duplicates. `evaluate-auto` checks each dose against the schedule version in force when it fell due. Series accept a list of product classes and name their programme, so one dose can count in two programmes, and series and doses can be limited to a birth cohort. Product maps are dated versions. The Rust reference and the JavaScript implementation agree on every case in the shared conformance suite.

The weak point is the schedule data. Four schedule versions exist (2006, 2010, 2014 and a file named for 2026), there are gaps between them, and the 2026 file does not match the published schedule. [SAFETY.md](../SAFETY.md) records this as hazard H3. Fixing the data is the priority.

## Guiding principle

Build the format and engine correctly so that historical versions, at-risk rules and catch-up rules are additions, not rewrites. Judge every design choice against that test.

## Open work

### Schedule data

Clinical content. Each change needs a cited source and a human review before it merges. None of these items are for the nightly queue.

- [ ] **R1 - Bring the current schedule up to date.** `rules/schedule-uk-2026-01-01.toml` describes the schedule from before 1 July 2025. Replace it with versions for 1 July 2025, 1 January 2026 and 1 September 2026, using birth-cohort conditions for the 18-month appointment, the second MMR dose and Hib/MenC, and an MMR series and a varicella series that both accept MMRV. Add the DTaP/IPV pre-school booster, which the file is missing, and the MenACWY teenage booster. Add the MMRV products (ProQuad, Priorix Tetra) and a varicella antigen to a new product map version, with SNOMED concepts checked using `sct`. Sources: the letter of 30 April 2025 and its Annexe A, Green Book chapter 11 of 30 March 2026, and the complete routine immunisation schedule from 1 September 2026, all linked from the [schedule changelog](../docs/green-book/how-the-schedule-has-changed.md).
- [ ] **R2 - Doses at one year are allowed from 11 months.** In the 2026 file, the one-year doses (MMR, PCV, MenB, Hib/MenC) have `earliest_age = "11 months"`. Green Book chapter 11 gives them at "one year old (on or after the child's first birthday)" and says "any dose of MMR or MMRV given below the age of one year should be discounted". Unless the 11 months was deliberate ([queries.md](./queries.md), question 3), correct them to 12 months and regenerate the expected outputs. The older files do not have this problem.
- [ ] **R3 - Fill the gap from 7 May 2013 to 31 August 2014.** No schedule file covers it. Add versions for 1 June 2013 (MenC dose at four months withdrawn, teenage MenC booster added) and 1 July 2013 (rotavirus added).
- [ ] **R4 - End the 2014 version at the right date.** `schedule-uk-2014-09-01.toml` has `valid_to = "2016-09-19"`, but MenB for babies born on or after 1 July 2015 and MenACWY for teenagers started on 1 September 2015. End it on 31 August 2015 and add a version from 1 September 2015.
- [ ] **R5 - Fill the gap from September 2016 to June 2025.** Add versions for the withdrawal of the infant MenC dose during 2016, the 6-in-1 for babies born on or after 1 August 2017, HPV for boys born on or after 1 September 2006 from September 2019, and pneumococcal vaccine in two doses for babies born on or after 1 January 2020.
- [ ] **R6 - Find the 1992 and 1996 Green Book editions** and any earlier schedule documents, through an archive or library search.
- [ ] **R7 - Capture the schedule back to about 1990,** in small reviewed slices, once R6 has found the sources.

### Engine and output

- [ ] **R8 - Antigen coverage in the reference output.** Add `by_antigen` to the Rust engine and the expected outputs. The JavaScript engine computes it for the demo today and drops it before comparison.
- [ ] **R9 - Reconcile the types with the spec (nightly).** `spec/rust-impl.md` describes an `Interval` type and fields that have drifted from `rust/src/schedule.rs`. Make the document match the code, or note where the code should change. Done when every struct in `rust-impl.md` matches the code or carries a note.
- [ ] **R10 - Predicted future schedule.** List the doses a child has not yet reached the age for, with dates, assuming no schedule change.
- [ ] **R11 - Flag a dose dated before birth (nightly).** A recorded dose with a date before the patient's date of birth is a record error. Report it as outside the standard schedule with a clear note, in both engines, with a conformance case. Done when the case passes in both engines.
- [ ] **R12 - Other record-quality checks.** Implausibly spaced doses and other record errors that are distinct from schedule non-conformance.

### Command-line tool

- [ ] **R13 - `validate <schedule>`.** Logical checks beyond what loading already enforces: dose numbers in order (allowing two doses with the same number in different birth cohorts), a minimum interval on every dose after the first, earliest age not after target age.
- [ ] **R14 - `render <schedule>`.** Turn the series-by-series schedule into the published table by age. This is the command that shows the PDF can be generated from the data.
- [ ] **R15 - `diff <a> <b>`.** Compare two schedule versions, for reviewing changes.
- [ ] **R16 - A `version` command (nightly).** Add `greenbook version` with `--format text|json`, and accept `-v` and `-version`, as house-style [rust-cli.md](https://github.com/pacharanero/house-style/blob/main/rust-cli.md#version-reporting) describes. Done when all forms print the version and the JSON form includes `name` and `version`.

### Tests

- [ ] **R17 - HPV fixtures (nightly).** Add conformance cases for a partly vaccinated teenager and for an unvaccinated older child. Done when both cases pass in both engines.
- [ ] **R18 - Unknown sex and HPV (nightly).** Add a conformance case for a patient whose gender is `unknown`, checked against a schedule with a male birth-cohort restriction on HPV, so the `eligibility_uncertain` flag is covered. Done when the case passes in both engines.
- [ ] **R19 - A 5-in-1 dose against its own schedule (nightly).** Add a conformance case that checks `test-data/historical-pediacel-2006.json` against `rules/schedule-uk-2006-11-01.toml`, where the Pediacel dose counts. Done when the case passes in both engines.
- [ ] **R20 - Use the MMR catch-up scenarios (nightly).** Turn the scenarios in [`test-data/mmr-test-scenarios.md`](../test-data/mmr-test-scenarios.md) into tests, or record why a scenario cannot be tested yet. Done when each scenario is a test or has a note.
- [ ] **R21 - A late presenter.** A child who first presents at three with no vaccinations. Catch-up rules are deferred, so the case records what the engine says today.

### Releases

- [ ] **R22 - Cut the first release, v0.1.0.** With `s/version++ minor`. Externally visible, so it needs Marcus's go-ahead.
- [ ] **R23 - Decide how releases are distributed.** Binaries, crates.io, or neither; see [queries.md](./queries.md).

## House-style audit

Audit of 2026-12-07 against [pacharanero/house-style](https://github.com/pacharanero/house-style). HS-1 to HS-15 are done. The open items:

- [ ] **HS-16 - Reset SIGPIPE on Unix in the CLI (nightly).** `greenbook versions rules | head -1` should not panic. See [rust-cli.md](https://github.com/pacharanero/house-style/blob/main/rust-cli.md#shape).
- [ ] **HS-17 - Informative badges in the README (nightly).** CI status, licence and docs-site badges that link to their sources. See [repo-presentation.md](https://github.com/pacharanero/house-style/blob/main/repo-presentation.md).
- [ ] **HS-18 - A hero image in the README.** A screenshot of the demo dashboard near the top. Check it at the README's rendered width.
- [ ] **HS-19 - Check the docs navigation (nightly).** A dependency-free `s/check-docs-nav`, run in CI, that fails when a page under `docs/` is missing from `nav:` in `mkdocs.yml` or the nav names a page that does not exist. See [docs.md](https://github.com/pacharanero/house-style/blob/main/docs.md#documentation-operations).

Not applicable: `tauri-gui.md` and `ui.md` (the demo is a static page, not an application), `library-extraction.md` (one crate, no extracted engine yet) and `mcp.md` (no MCP server).

## Nightly queue

The [nightly runbook](./nightly.md) picks from this list, in this order. Each item is small, needs no clinical judgement, and has a stated test for done. Add an item here only when it meets those conditions.

1. HS-16
2. HS-19
3. R19
4. R18
5. R17
6. R11
7. R16
8. HS-17
9. R9
10. R20

## Deferred

Out of scope for now. The format and engine must not rule them out.

- **At-risk and overriding rules.** A numbered priority on eligibility rules, like DNS MX records: a higher-priority rule that matches replaces the primary one. See [standard.md](./standard.md), "Future extensions".
- **Catch-up schedules.** Different from evaluating against the routine schedule. The engine currently reports incomplete series.
- **Other jurisdictions.** The jurisdiction code is already in each file name, so another country's files can sit beside the UK's in `rules/` with no format change.

## Done

- Baseline, CI, and the first design decisions: conformance by product class, the status model, doses outside the standard schedule, eligibility by sex.
- The current-schedule engine: programmes, dose sequencing by date with cross-checks, duplicate detection, unmatched doses.
- Historical versions: selection by due date, `evaluate-auto`, `versions`, the source corpus, and schedule versions for 2006, 2010 and 2014.
- House-style audit items HS-1 to HS-15: licensing and REUSE, CI hardening, SAFETY.md, Dependabot, docs, scripts and agent instructions.
- 2026-12: series accept a list of product classes and name their programme; birth-cohort conditions on series and doses; dated product maps; the release process; the schedule changelog; the documentation pass.
