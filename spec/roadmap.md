# Roadmap

Where greenbook is and where it goes next. This tracks the gap between the [specification](./) and the implementation, and sequences the remaining work. It is a living document - edit it as decisions land. The design questions raised during the POC are resolved and recorded in M1 below; new open questions are captured in [queries.md](./queries.md).

Legend: [x] done, [~] in progress or partially done, [ ] not started

## Status at a glance

The v1 POC core is working and covered by the shared conformance suite. The engine parses a FHIR R4 bundle, loads a TOML schedule and product map, and produces the up-to-date-for-age status, per-series breakdown, out-of-schedule flags, unmatched-dose list, duplicate-dose list, and soft dose-sequence flags as a human-readable, status-only, or JSON report. One schedule version (`schedule-uk-2026-01-01.toml`), one product map, and seven conformance fixtures are bundled (see the README [Walkthrough](../README.md#walkthrough)).

What this means: the file format and current-schedule evaluation pipeline are proven end-to-end, and the M1 decisions are implemented in the engine. The remaining work is historical versioning, reference-output antigen coverage, additional CLI commands, schedule-content gaps, and broader test coverage - none of it requires rearchitecting, but historical versioning now needs the most design attention.

The baseline is committed and CI is green (M0 done), the POC design questions are resolved (M1), and M2 is implemented. The next priority is Historical Versioning, because it is the project's highest-value differentiator: retrospectively determining whether a person was correctly vaccinated for their age is not tractable by hand across decades of UK schedule changes, but it becomes deterministic once the schedule history is computable.

The repository is now organised as **peer implementations**: [`rust/`](../rust/) (the reference) and [`js/`](../js/), with canonical sources/spec at the top level and a shared [`conformance/`](../conformance/) suite (Rust-generated golden outputs that every implementation is tested against). New languages (Ruby, Python) join by running the same suite. A richer per-language docs site (e.g. Zensical) with shared/common sections is planned.

## Guiding principle

Build the format and engine correctly for the *current* schedule so that historical versioning, at-risk overrides, and catch-up rules become additive extensions rather than rewrites. Every design choice made now is judged against that test. See the [README](../README.md) §"Scope for v1".

## Milestones

### M0 - Baseline commit and CI

Get the working POC onto a reviewable footing before adding behaviour.

- [x] Initial git commit of the current tree
- [x] `CHANGELOG.md` (referenced by the schedule `change_summary` but absent)
- [x] CI workflow running `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (per [spec/rust-impl.md](./rust-impl.md) §"Build and Tooling Conventions"; confirm latest stable action versions before pinning)

### M1 - Resolve the open design questions

These were decisions, not code - each needed a ruling before the dependent code was worth writing. All are now resolved; the rulings are recorded below and folded into the spec.

- [x] §1 Dose-to-series matching - **resolved**: product-class conformance matching vs antigen coverage, [conformance vs coverage](./conformance-vs-coverage.md). Implemented.
- [x] §3 Suppressing irrelevant invalid doses - **resolved**: falls out of §1; no suppression needed.
- [x] §2 "Fully vaccinated" vs "up-to-date for age" - **resolved**: `UpToDateForAge` (`BehindForAge`/`Unvaccinated`/`Unknown`) is the headline status; a strict `fully_vaccinated` flag is retained alongside. "Fully immunised for life stage" rejected as a moving target. See [spec/standard.md](./standard.md) §"Overall status".
- [x] §5 `latest_age` semantics for late-but-given doses - **resolved**: a dose breaking an age/interval rule (too early *or* too late) is recorded as received but labelled "outside standard schedule" and does not count toward completion. See [spec/standard.md](./standard.md) §"Dose validity".
- [x] §4 HPV sex restriction - settled in the spec (gender `other`/`unknown` → eligible + uncertainty flag). Implemented.
- [x] §6 crate/binary name - `greenbook` for both (verified free on crates.io 2026-06-05).
- [x] §7 schedule directory layout - flat `rules/schedule-uk-<YYYY-MM-DD>.toml` (schedules and product maps share `rules/`, distinguished by filename prefix); jurisdiction code `UK`. See [spec/standard.md](./standard.md) §"Directory structure".

### M2 - Correctness gaps in the engine

The known divergences from [spec/standard.md](./standard.md) §"Evaluation Logic" are closed.

- [x] Product-class conformance matching ([conformance vs coverage](./conformance-vs-coverage.md)) - 6-in-1 doses no longer falsely flagged under booster series.
- [x] **Enforce eligibility.** `population` and `male_born_on_or_after` are now checked: ineligible series are `NotApplicable` and excluded from the overall status, and a `gender = other|unknown` patient on a sex-restricted series is treated as eligible with an `eligibility_uncertain` flag (M1 §4).
- [x] **Adopt the resolved status model (§2).** `OverallStatus` is now the headline age-relative enum `UpToDateForAge`/`BehindForAge`/`Unvaccinated`/`Unknown`, `VaccinationStatus` carries the strict `fully_vaccinated: bool`, and each series carries `doses_due` and `up_to_date_for_age`. See [spec/standard.md](./standard.md) §"Overall status".
- [x] **Out-of-schedule labelling (§5).** `RecordedDose` now uses `within_schedule`/`schedule_notes`; rule-breaking doses (too early or too late) are reported as "outside standard schedule" rather than "invalid".
- [x] **Unmatched-dose reporting.** `VaccinationStatus.unmatched_doses` surfaces both an *unknown* product code and a *known* product whose class matches no series in the loaded schedule (e.g. 5-in-1 vs the 2026 schedule).
- [x] **One product class shared by several series - dose allocation.** *Discovered via the web demo (a child with both MMR doses).* A class that maps to several series (`MMR` → `mmr-primary` + `mmr-second`) is now evaluated as one **programme**: the class's doses are allocated across the series' slots in date order, with interval-from-previous spanning the programme. No more spurious "extra dose" / "too early" flags for an on-time both-MMR record. Fixed in the Rust engine and the JS port, re-validated, with a `mmr-both-doses` fixture. See [spec/standard.md](./standard.md) §"One product class, several series".
- [x] **Dose-sequence cross-check.** Date order is authoritative for allocation; the recorded `protocolApplied.doseNumberPositiveInt` and the SNOMED procedure code (UKCore-VaccinationProcedure extension) are cross-checks that raise a soft `flag` on the `RecordedDose` rather than overriding ([spec/standard.md](./standard.md) §"Dose sequencing"). The FHIR parser now reads the procedure code/display.
- [x] **Duplicate ("echo") detection.** The same physical jab recorded twice from different systems (different dates, same procedure code) is collapsed: earliest kept, the rest reported in `duplicate_doses` ([spec/standard.md](./standard.md) §"Duplicate doses"). Fixture: `duplicate-echo`.

### M3 - Historical Versioning

This is now the priority work. The core product claim is that the engine evaluates whether a person was correctly vaccinated for their age at a point in time, using the schedule that actually applied to them - not merely the current schedule. That is intractable for a human across decades of UK schedule changes and becomes deterministic once the Green Book history is computable. SystmOne Online has been observed taking the naive failure-mode approach - projecting a current-schedule grid onto a historical patient record - which makes this more than a theoretical risk.

The valid-time decision is recorded in [standard.md](./standard.md) §"Historical Versioning": historical evaluation is by dose due date, not by a single DOB-selected snapshot; the default query is "up to date for age on `<date>`" (today by default); schedule-selection rationale appears in verbose output only; provenance is file-level for v1.

- [x] Decide the historical selection rule: dose slots are selected by the schedule version in force when each dose first became due; future not-yet-due slots are projected from the version in force on `evaluated_at`.
- [x] Implement schedule-version discovery over `rules/schedule-<country>-*.toml`, optional `valid_to`, derived effective ranges, gap/overlap errors, and effective-schedule construction with tests.
- [x] Add `evaluate-auto <rules-dir> <product-map> <bundle>` so the caller can select schedules automatically rather than passing one schedule file.
- [x] Add `versions <rules-dir> [--country <code>]` so historical schedule files are inspectable from the CLI.
- [x] Discover and cache the initial historical source corpus: the 2006 whole-book Green Book and GOV.UK-era Chapter 11 PDFs from 2013-2026, recorded in [`sources/green-book-schedule-sources.toml`](../sources/green-book-schedule-sources.toml) and fetched by [`s/download-green-book.sh`](../s/download-green-book.sh).
- [x] Curate the first non-current historical schedule version: [`rules/schedule-uk-2006-11-01.toml`](../rules/schedule-uk-2006-11-01.toml), derived from the 2006 Green Book whole-book PDF, covering the 5-in-1 primary course and bounded before the December 2010 Chapter 11 snapshot.
- [x] Curate the December 2010 schedule slice: [`rules/schedule-uk-2010-12-01.toml`](../rules/schedule-uk-2010-12-01.toml), adding the girls-only three-dose HPV programme while retaining the 5-in-1 infant course.
- [x] Curate the September 2014 schedule slice: [`rules/schedule-uk-2014-09-01.toml`](../rules/schedule-uk-2014-09-01.toml), adding rotavirus, the teenage MenC booster, and the two-dose HPV schedule.
- [x] Add a targeted historical regression test showing a Pediacel 5-in-1 dose conforms under the 2006 schedule but is unmatched under the 2026 schedule.
- [ ] Add a historical conformance fixture where a Pediacel 5-in-1 dose conforms under its historical schedule but is not silently treated as a 6-in-1 dose.
- [ ] Find the 1992 and 1996 printed Green Book editions, plus any predecessor childhood vaccination schedule documents, through targeted archival/library search.
- [ ] Build out the historical UK schedule set in small, reviewed slices (~8-12 versions back to roughly 1990 unless the source audit says otherwise).
- [ ] **Correct the file named `schedule-uk-2026-01-01.toml`.** Its content is the schedule that applied before 1 July 2025. It does not include the changes that took effect on 1 July 2025 or on 1 January 2026, which the published schedule describes. Found on 2026-12-10 while writing the [schedule changelog](../docs/green-book/how-the-schedule-has-changed.md).
- [ ] **Capture the changes of 1 July 2025 and 1 January 2026 as schedule files.** These bring a new appointment at 18 months, a fourth 6-in-1 dose, MMRV in place of MMR, and doses that depend on birth cohort. Blocked by the open question on product classes in [queries.md](./queries.md).
- [ ] **Add general birth-cohort conditions to eligibility.** Decided 2026-12-10: the two conditions `born_on_or_after` and `born_before` can be set on a series and on a single dose. They combine with the existing sex condition, so that a rule can depend on date of birth, on sex, and on anything added later. A dose whose condition does not hold is not expected for that child and is not counted against the series. Needs the rule written into [standard.md](./standard.md), both engines, validation, tests, and regenerated goldens. Unblocks the 2025 and 2026 schedule files.
- [ ] **Version the product map.** Decided 2026-12-10: product maps become dated files, like schedule versions, so that versioning does not have to be added later. Intended shape: `product-map-<jurisdiction>-<coding-system>-<valid_from>.toml`, with `valid_from` and an optional `valid_to` in the header. Each version holds every product known at its date, so a newer version includes the one before it. An evaluation uses one version, the one in force on the evaluation date, and the command line keeps taking the map as an explicit path. Needs the rule written into [standard.md](./standard.md), the discovery and gap checks already used for schedules, and the references to the file updated in the docs, tests, and demo build.
- [ ] **Fill the gap from 20 September 2016 to 31 December 2025.** No schedule file covers this period. The changes in it are known and dated: the last baby dose of MenC withdrawn during 2016, the 6-in-1 from autumn 2017, HPV for boys from September 2019, and pneumococcal vaccine in two doses from 1 January 2020.
- [ ] **Add the MenACWY teenage booster.** It replaced the teenage MenC booster from 1 September 2015 and is in no schedule file.

### M4 - Output completeness

Bring the output up to the specced shape.

- [ ] **Reference antigen-coverage view** (`by_antigen` / `AntigenStatus`) - the "what diseases is this child protected against?" computation, deliberately deferred when [conformance vs coverage](./conformance-vs-coverage.md) split conformance from coverage. JS computes this for the demo today; Rust/reference output and conformance goldens do not yet include it.
- [ ] Reconcile types with the spec where they have drifted (e.g. `AgeOffset` vs a separate `Interval`; whether `AgeOffset` needs `Ord` or a dedicated sort key - `render` will require sorting by age).
- [ ] **Predicted future schedule** (consumer need 3 from M1 §2). Project the doses a patient has not yet reached the age for, as a forward-looking "what's next and when" list (assuming no schedule change). Useful to parents and planners.
- [ ] **Broader record-error detection** (consumer need 4 from M1 §2). Duplicate echoes are already detected; remaining record-quality checks include implausibly spaced administrations beyond schedule-window checks, doses before birth, and other record errors distinct from schedule non-conformance.

### M5 - The rest of the CLI

Only `evaluate` exists (`report`, `json`, and `status` output). The other commands are specced in [spec/rust-impl.md](./rust-impl.md) §"CLI"; `versions` is tracked under Historical Versioning because it directly supports curation and schedule selection.

- [ ] `validate <schedule>` - structural + referential + logical-consistency checks (sequential dose numbers, interval present where dose > 1). Natural next command; reuses existing validation.
- [ ] `render <schedule> [--format table|markdown|html]` - series-centric → age-centric pivot. **This is the command that demonstrates the core thesis: the publication PDF generated from the data, not the reverse.**
- [ ] `diff <a> <b> [--format table|json]` - compare two schedule versions for PR review.

### M6 - Test coverage

Seven conformance fixtures are now bundled and covered by integration tests: `six-month-fully-vaccinated`, `behind-for-age-toddler`, `out-of-schedule-doses`, `unmatched-doses`, `mmr-both-doses`, `duplicate-echo`, and `dose-number-mismatch`. Remaining fixtures from the spec's list - several deliberately exercise structures that historical versioning and catch-up features will lean on:

- [ ] `partial_hpv` and an explicit `unvaccinated` older child
- [ ] `sex_unknown_hpv` - exercises the M2 `eligibility_uncertain` flag
- [ ] `product_5in1_to_6in1` - historical Pediacel dose vs current 6-in-1 schedule
- [ ] `product_mmrv_to_mmr` - lossy substitution in the opposite direction; **requires adding the MMRV product and a `varicella` antigen** to the registry/map ([spec/standard.md](./standard.md) §"Product Mapping File")
- [ ] `catch_up_age_3` - late presenter; exercises the eligibility structure against the catch-up case ahead of M-future
- [ ] Fold the [test-data/](../test-data/) MMR catch-up scenarios into integration tests

### Demonstration and documentation

* [x] Reveal.js presentation of the entire 'thought chain' of the project - explaining to a general clinical/technical audience the chain from the current Green Book state of affairs through the concepts of schedule, products, antigens, and coverage/conformance, using our ubiquitous language throughout. Built with the revealjs skill: [docs/presentation/](../docs/presentation/).
* [x] Web-based demo ([docs/demo/](../docs/demo/)). Dashboard and timeline views are static-site ready and run on the JavaScript port of the engine. Presets cover the conformance fixtures, the demo shows recorded doses, product classes, antigens, conformance by series, antigen coverage, the headline status, duplicate echoes, and sequence flags. The custom patient builder is implemented: set DOB/evaluation date/sex, select scheduled doses, add off-schedule or unknown doses, and see the report update live.

### M7 - Schedule content gaps

Gaps in the *data* (not the engine) found under programmatic scrutiny. The Green Book has never been machine-checked like this, so expect more.

- [ ] **Pre-school booster missing.** The render example in [spec/rust-impl.md](./rust-impl.md) lists a "4-in-1 pre-school booster" (DTaP/IPV) at 3y4m, but no such series exists in `rules/schedule-uk-2026-01-01.toml` - only MMR dose 2. Add the series, the `4-in-1` product class, and the pre-school booster product(s).

## House-Style Audit

Audit date: 2026-12-07. Standards reviewed: [agents.md](https://github.com/pacharanero/house-style/blob/main/agents.md), [ci.md](https://github.com/pacharanero/house-style/blob/main/ci.md), [clinical-safety.md](https://github.com/pacharanero/house-style/blob/main/clinical-safety.md), [commits.md](https://github.com/pacharanero/house-style/blob/main/commits.md), [dependencies.md](https://github.com/pacharanero/house-style/blob/main/dependencies.md), [docs.md](https://github.com/pacharanero/house-style/blob/main/docs.md), [licensing.md](https://github.com/pacharanero/house-style/blob/main/licensing.md), [repo-presentation.md](https://github.com/pacharanero/house-style/blob/main/repo-presentation.md), [rust-cli.md](https://github.com/pacharanero/house-style/blob/main/rust-cli.md), [scripts.md](https://github.com/pacharanero/house-style/blob/main/scripts.md), [specs.md](https://github.com/pacharanero/house-style/blob/main/specs.md), [writing.md](https://github.com/pacharanero/house-style/blob/main/writing.md).

The repository's strongest compliant patterns: peer Rust and JS implementations validated by a shared conformance suite; SHA-pinned GitHub Actions with `persist-credentials: false`; a Zensical docs site deployed via the artifact-based Pages pattern; a spec-led design with a living roadmap carrying stable milestone codes; sensible `.gitignore` hygiene including the `.private/` convention; `s/` scripts for repeated processes.

### P1 - Safety, Supply Chain, Release, And CI

- [x] **HS-1 - Remove `dtolnay/rust-toolchain` Action; use plain rustup with a committed `rust-toolchain.toml`.** `.github/workflows/ci.yml` installs the toolchain via `dtolnay/rust-toolchain@e97e2d8... # v1`, which house style [ci.md](https://github.com/pacharanero/house-style/blob/main/ci.md) explicitly prohibits: `@v1` is a floating alias and SHA-pinning it pins a moving target. Commit a `rust-toolchain.toml` at the repo root (`channel = "1.95.0"`, `profile = "minimal"`, `components = ["clippy", "rustfmt"]`) and replace the Action step with `rustup toolchain install --no-self-update`. Done when no workflow uses `dtolnay/rust-toolchain` and `rust-toolchain.toml` exists and pins the local toolchain.
- [x] **HS-2 - Add a `cargo audit` CI job.** [ci.md](https://github.com/pacharanero/house-style/blob/main/ci.md) requires `cargo audit` as a distinct blocking job so a RustSec advisory fails the build. Currently absent from `.github/workflows/ci.yml`. Install the prebuilt binary via `taiki-e/install-action` (already used for zizmor) with `fallback: none`, run `cargo audit` in a standalone job. Done when the audit job runs on push and PR and a vulnerable crate fails CI.
- [x] **HS-3 - Add REUSE compliance to CI.** [ci.md](https://github.com/pacharanero/house-style/blob/main/ci.md) and [licensing.md](https://github.com/pacharanero/house-style/blob/main/licensing.md) require `fsfe/reuse-action` in CI. Currently absent. Blocked by HS-4 and HS-5 (no LICENSE, no REUSE.toml, no SPDX headers); enable the check once those land. Done when `reuse lint` passes in CI.
- [x] **HS-4 - Add a root LICENSE file.** `Cargo.toml` and `js/package.json` declare `AGPL-3.0` but no `LICENSE` file exists at the repo root. [licensing.md](https://github.com/pacharanero/house-style/blob/main/licensing.md) requires a root licence file before publishing code. Add the AGPL-3.0 full text. Done when `LICENSE` exists and matches the declared SPDX identifier.
- [x] **HS-5 - Add SPDX headers to Rust source and a REUSE.toml for data/docs.** 0 of 9 Rust source files carry an SPDX header. [licensing.md](https://github.com/pacharanero/house-style/blob/main/licensing.md) requires a two-line `// SPDX-FileCopyrightText` / `// SPDX-License-Identifier` header on every source file, and a root `REUSE.toml` covering files that cannot take an inline header (Markdown, TOML rules, JSON fixtures, generated demo assets). Confirm the copyright holder with the project owner: house style lists `Marcus Baw and Baw Medical Ltd` for Baw Medical repos, but this repo's `Cargo.toml` points at `bawmedical/greenbook` while the remote is `pacharanero/greenbook`; reconcile first (HS-6). Done when every `.rs`/`.js` file has an SPDX header and `REUSE.toml` covers the rest.
- [x] **HS-6 - Reconcile `Cargo.toml` repository URL with the actual remote.** `rust/Cargo.toml` declares `repository = "https://github.com/bawmedical/greenbook"` but `git remote -v` shows `git@github.com:pacharanero/greenbook.git`. This mismatch will break crates.io links and REUSE provenance. Decide which org owns the repo and update `Cargo.toml` (and any docs links) to match. Done when the `repository` field resolves to the actual GitHub remote.
- [x] **HS-7 - Add a root `SAFETY.md`.** [clinical-safety.md](https://github.com/pacharanero/house-style/blob/main/clinical-safety.md) requires a root `SAFETY.md` for any clinical or health-informatics repo that can affect care, once it moves beyond a toy. greenbook evaluates vaccination status from FHIR records and is being pitched at a clinical tech conference, so it has crossed that line. Cover: what the product does and does not do, intended users, clinical safety owner, current safety status, known hazards, and a medical-device applicability assessment. Done when `SAFETY.md` exists at the repo root and links to a hazard log (even a short one).

### P2 - Documentation, Dependencies, And Workflow

- [x] **HS-8 - De-AI the prose and remove emdashes across spec and docs.** [writing.md](https://github.com/pacharanero/house-style/blob/main/writing.md) requires hyphens not emdashes and lists machine-drafted patterns to remove. Current state: the emdash character appears 27 times in `spec/roadmap.md`, 8 in `spec/ubiquitous-language.md`, 7 in `spec/README.md`, 6 in `spec/conformance-vs-coverage.md`, 5 in `docs/testing.md`, 3 in `spec/standard.md`; ` - ` is used as an emdash surrogate throughout the README and AGENTS.md. AI tics found: "honestly" in `docs/index.md:7` and `docs/walkthrough.md:65`; "not just X but Y" in `spec/roadmap.md:56`; promotional framing in the README "What is the long-term potential of getting this right?" section. Replace emdashes with hyphens, commas, brackets, or full stops; rewrite the flagged tics; sweep all prose for the full [writing.md](https://github.com/pacharanero/house-style/blob/main/writing.md) avoid-list. Done when no emdash remains in spec or docs prose and the avoid-list patterns are gone.
- [x] **HS-9 - Confirm and bump the Zensical pin in `requirements.txt`.** `requirements.txt` pins `zensical==0.0.45`. [docs.md](https://github.com/pacharanero/house-style/blob/main/docs.md) says to confirm the latest before writing and keep the pin current. Check the latest Zensical release and bump if stale. Done when the pin matches a current Zensical release and `s/docs` still builds.
- [x] **HS-10 - Drop Material-only `theme.features` and `palette` from `mkdocs.yml`.** `mkdocs.yml` carries `theme.features: [content.code.copy, content.action.edit, content.action.view]` and a full `palette:` block with light/dark toggle, `scheme`, `primary`, `accent`. [docs.md](https://github.com/pacharanero/house-style/blob/main/docs.md) says not to carry forward Material-only `palette:` blocks or `theme.features:` unless Zensical has gained support and the build has proved it. Verify which of these Zensical supports, drop the rest, and keep `theme.variant: modern` plus `content.action.edit`/`view` only if they render. Done when `mkdocs.yml` has no unsupported Material config and `s/docs` builds clean.
- [x] **HS-11 - Add path filters and `workflow_dispatch` to the docs workflow.** `.github/workflows/docs.yml` fires on every push to `main` with no path filter, so a Rust-only commit rebuilds and redeploys the docs site. [docs.md](https://github.com/pacharanero/house-style/blob/main/docs.md) requires path filters so the workflow only fires when `docs/`, `mkdocs.yml`, `requirements.txt`, or the workflow file itself changes, plus `workflow_dispatch` for manual runs. Done when `paths:` and `workflow_dispatch:` are present.
- [x] **HS-12 - Add `.github/dependabot.yml`.** No Dependabot config exists. [ci.md](https://github.com/pacharanero/house-style/blob/main/ci.md) requires version updates for every ecosystem present: `cargo` (root, directory `/`), `github-actions` (root), `npm` (`js/`), and `pip` (root). Use the house-style baseline with cooldown (`semver-patch-days: 3`, `semver-minor-days: 7`, `semver-major-days: 14`) and grouped minor/patch PRs. Done when Dependabot opens its first batched PR per ecosystem.
- [x] **HS-13 - Review and bump direct dependencies.** `rust/Cargo.toml` and `js/package.json` pins may be stale after an absence. Audit `cargo update` and `npm update` output, bump direct dependencies to current compatible versions, commit lockfiles as `chore(deps):`. Pair with HS-12 so future bumps are automated. Done when `cargo test`, `cargo clippy`, and `npm test` pass on bumped lockfiles.
- [x] **HS-14 - Ship `s/README.md`.** `s/` contains six scripts (`test`, `docs`, `demo`, `present`, `up`, `download-green-book.sh`) but no `s/README.md`. [scripts.md](https://github.com/pacharanero/house-style/blob/main/scripts.md) says ship one once there are more than three. Document each script as one repeated process. Done when `s/README.md` lists every script and what it runs.
- [x] **HS-15 - Bring `AGENTS.md` closer to the house-style template.** The current `AGENTS.md` is substantive and reasonable, but lacks an explicit "Before every commit" validation block (the commands are listed but not framed as the commit gate), a Git workflow section stating push policy, and a read-first order. [agents.md](https://github.com/pacharanero/house-style/blob/main/agents.md) requires these. Add the missing sections without duplicating the README. Done when `AGENTS.md` carries the required-content sections from the template.

### P3 - Polish And Consistency

- [ ] **HS-16 - Reset SIGPIPE on Unix in the CLI.** `rust/src/bin/greenbook.rs` does not reset SIGPIPE. [rust-cli.md](https://github.com/pacharanero/house-style/blob/main/rust-cli.md) requires resetting SIGPIPE at startup so output pipes cleanly into `head`/`less`. Add the standard `unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) }` (or the `sigpipe` crate) at the top of `main`. Done when `greenbook evaluate ... | head -1` does not panic.
- [ ] **HS-17 - Add informative badges to the README.** [repo-presentation.md](https://github.com/pacharanero/house-style/blob/main/repo-presentation.md) says use only informative badges. The README has none. A CI status badge and a crates.io/license badge would be informative once HS-4 lands. Done when badges are present, accurate, and link to their sources.
- [ ] **HS-18 - Add a hero visual to the README.** [repo-presentation.md](https://github.com/pacharanero/house-style/blob/main/repo-presentation.md) leads with a one-liner and a hero visual. The README jumps straight into prose. A screenshot of the demo dashboard or the schedule render would work. Done when a visual sits near the top of the README.
- [ ] **HS-19 - Add `s/check-docs-nav` for nav-orphan detection.** [docs.md](https://github.com/pacharanero/house-style/blob/main/docs.md) notes that Zensical renders orphaned pages without warning, so every docs site with an explicit `nav:` should carry a nav-orphan check wired into CI. `mkdocs.yml` has an explicit `nav:`. Add a dependency-free check that matches `nav:` paths against `docs/**/*.md`. Done when the check runs in CI and fails on a missing or orphaned page.

### Deliberate exceptions and non-applicable standards

- **tauri-gui.md / ui.md**: not applicable. The demo is a static HTML/JS sub-app under `docs/demo/`, not a Tauri or React frontend application. A future rich UI surface would bring these into scope.
- **presentations.md**: partially applicable. The Reveal.js presentation under `docs/presentation/` already exists and is linked from the nav. The optional work-digest pattern is not needed for this audit.
- **library-extraction.md**: not yet applicable. There is one Rust crate and one JS module; no engine crate has been extracted to a separate repo. Revisit if the engine becomes a shared library consumed by other tools.
- **mcp.md**: not applicable. No MCP server in this repo.

## Deferred

These are still out of scope for the immediate historical-versioning push, but the format and engine must not preclude them.

- **At-risk / overriding rules.** DNS-MX-style numerical priority on eligibility rules; higher-priority matching rule overrides the primary schedule. [spec/standard.md](./standard.md) §"Future extensions".
- **Catch-up schedules.** Distinct from primary-schedule evaluation; v1 only flags incomplete series.
- **Multi-jurisdiction.** Schedules and product maps are currently flat in `rules/` (`schedule-uk-<date>.toml`, `product-map-uk-<coding-system>.toml`); the jurisdiction code is already in each filename, so a second jurisdiction is added by dropping its files alongside, with no format change. Per-country subdirectories remain an option if a single jurisdiction's history grows large. No non-UK data yet.

## Suggested near-term order

~~M0 (commit + CI)~~ -> ~~M1 (design questions resolved)~~ -> ~~M2 (current-schedule correctness)~~ -> **M3 Historical Versioning in progress** (next: curate first historical Green Book version and fixture) -> M5 `validate`/`diff` to support curation -> M4 reference antigen coverage and predicted-next output -> M5 `render` -> backfill M6 fixtures alongside.
