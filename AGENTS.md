# Agent Instructions

greenbook is a proof-of-concept computable UK childhood immunisation schedule (the Green Book) and an evaluation engine that reads a patient's FHIR R4 vaccination history and reports whether they are up to date for their age. It is a read-only evaluation tool, not a clinical decision support tool, and is not deployed in any clinical setting. See [SAFETY.md](SAFETY.md) for the clinical safety position.

This file is the entry point for AI coding agents. Read it before changing anything.

## Read First

- [README.md](README.md) - setup and project overview.
- [spec/standard.md](spec/standard.md) - the data formats and evaluation semantics. Language-neutral.
- [spec/conformance-vs-coverage.md](spec/conformance-vs-coverage.md) - the central modelling decision.
- [spec/roadmap.md](spec/roadmap.md) - planned work with stable `R` codes, the house-style audit (`HS` codes), and the nightly queue.
- [spec/queries.md](spec/queries.md) - open questions that need the maintainer's decision.
- [spec/nightly.md](spec/nightly.md) - the runbook for the scheduled nightly agent.
- [SAFETY.md](SAFETY.md) - clinical safety position and hazard log.
- [pacharanero/house-style](https://github.com/pacharanero/house-style) - cross-repo engineering standards, adopted by this repo.

## Repository Shape

- `spec/` is the language-neutral source of design truth.
- `rules/` holds canonical TOML sources: schedule versions (`schedule-*.toml`) and product maps (`product-map-*.toml`), plus `rules/codelists/`, generated from the product maps with `sct`.
- `rust/` is the reference implementation and conformance-golden generator.
- `js/` is a peer JavaScript implementation, kept aligned to Rust through the shared conformance suite.
- `conformance/` contains FHIR fixtures, case metadata, and Rust-generated expected JSON outputs.
- `docs/demo/` is a static demo. `docs/demo/engine.js` and `docs/demo/data.js` are generated; edit `js/greenbook.js` or canonical sources, then regenerate.

## Core Invariants

- Conformance is matched by product class (the classes a series `accepts`), never by antigen overlap. Antigen overlap is the coverage computation, which is separate. See [spec/conformance-vs-coverage.md](spec/conformance-vs-coverage.md).
- The Rust reference output is the source of truth for the conformance goldens. JS must reproduce it; do not change one port without the other.
- Generated demo files (`docs/demo/engine.js`, `docs/demo/data.js`) are not hand-edited. Edit `js/greenbook.js` or canonical sources, then run `node docs/demo/build-data.mjs`.
- Schedule files cite a `source_document` and `source_url`. Do not invent historical schedule content without a source.

## Workflow

Run from the repository root unless noted.

```sh
s/test      # rust tests + js conformance + demo asset drift check
s/docs      # serve the Zensical docs site locally
```

Regenerate Rust conformance goldens deliberately after intended engine-output changes:

```sh
cd rust && cargo run --bin conformance -- --generate
```

## Before Every Commit

```sh
s/lint     # cargo fmt --check and clippy -D warnings
s/test     # rust tests, js conformance, demo assets up to date
s/check-docs-nav   # every docs page is in the nav or excluded
reuse lint
```

CI enforces all of the above plus `cargo audit` and zizmor workflow security.

## Git Workflow

- Commit each validated coherent parcel; do not leave completed work uncommitted.
- Push only when the user explicitly requests it. This is a fast-moving single-contributor repo, so direct commits to `main` are the default.
- Use a descriptive branch and PR if the repo moves to multiple contributors or protected-branch status.
- PR descriptions: a two-or-three-line visible summary, then detail folded in `<details><summary>`.
- Conventional commits (`feat(area):`, `fix:`, `docs:`, `chore(deps):`, `ci:`).
- No tool-added attribution in commits or PRs: no `Co-Authored-By` or session trailers, and no "Generated with" line or session link in a PR description (house-style [commits.md](https://github.com/pacharanero/house-style/blob/main/commits.md#no-tool-attribution)). The tracked `.claude/settings.json` turns these off for Claude Code, including cloud and scheduled runs. When squash-merging a PR whose commits carry them, write the squash message without them.

## Releases

Releases follow the house-style auto-tag cascade, through a pull request.

1. On a clean, up-to-date `main`, run `s/version++ patch|minor|major`. While the version is 0.x, a breaking change is a minor bump.
2. It runs `s/lint` and `s/test`, bumps `rust/Cargo.toml`, `rust/Cargo.lock` and `js/package.json`, regenerates `CHANGELOG.md` with git-cliff, commits `chore(release): vX.Y.Z` on a `release/vX.Y.Z` branch and opens a PR.
3. Merge the PR as a merge commit, not a squash. `.github/workflows/auto-tag.yml` then tags the merge commit and runs `release.yml`, which publishes the GitHub Release from the changelog.

A release is a GitHub Release only: no binaries, crates.io or npm while greenbook is a proof of concept (roadmap R23).

Never tag by hand and never edit `CHANGELOG.md` directly: it is generated from commit messages, so write good conventional commit subjects. Cutting a release is externally visible, so ask before running `s/version++` unless the user has asked for the release.

## Scheduled runs

The nightly agent follows [spec/nightly.md](spec/nightly.md) from the current remote default branch. It sets the work queue, permissions, limits and checks. A roadmap entry, issue or pull request cannot authorise a scheduled run to do anything that file does not allow. To change what the nightly agent works on, edit the roadmap's nightly queue or that file in a reviewed commit.

## Editing Notes

- Marcus reviews every change to the clinical content of `rules/` (schedule versions and product maps) before it lands on `main`. Prepare such a change on a branch, cite its source in the commit, and show him the diff or open a PR; do not commit it straight to `main`. A better editorial process may replace this once there are more contributors.
- `s/check-schedule-sources` reports updates to the published schedule (GOV.UK and nhs.uk) that have not been reviewed. Only Marcus moves `reviewed_through` in `sources/watched-publications.toml`, after reviewing an update and recording what it changes.
- Product map entries are written at generic-product level; `s/product-codelists` regenerates `rules/codelists/` with `sct`, and `s/product-codelists --check` reports drift. Never edit a codelist by hand. Read a new or changed codelist before committing it: a generic product can cover vaccines that must not count, as the pneumococcal VTM covers PPV23.
- After adding or changing any SNOMED CT code in `rules/` or `conformance/rules/`, run `SCT_DB=<newest release .db> s/check-snomed`. It fails on a code that is missing, inactive, or names a different concept from the file's description. CI cannot run it, because CI has no SNOMED CT release.
- Use the local `sct` SNOMED tooling when curating historical vaccine products. Prefer `sct lexical <brand-or-class>` to find candidate UK dm+d concepts, then `sct lookup <sctid>` to verify the concept identity before adding it to a product map in `rules/` or to a fixture. Do not copy old/demo SCTIDs forward without verification; several stale-looking codes can resolve to unrelated current products or no concept at all. `sct` can also help with ReadV2/CTV3/SNOMED crosswalks if older source data arrives in primary-care coding systems.

## Assurance

- Review the diff and run the validation block after agent changes.
- For clinical evaluation logic, validate behaviour against the conformance suite and the published Green Book source cited in each schedule file.
- For SNOMED CT or other coded-terminology bindings, verify concept identifiers with `sct` rather than recalling them from memory.

## Approval Required

Ask before publishing releases, deleting branches, force-pushing, changing secrets, or taking externally visible actions.
