# Testing the engine

greenbook makes clinical claims, so its tests matter as much as its code. This page explains what is tested, how to run it, and how to check the engine yourself.

## Run everything

From the root of the repository:

```sh
s/test
```

That runs the Rust tests, runs the JavaScript engine against the shared conformance suite, and checks that the demo's generated files are up to date. It needs a Rust toolchain, Node and `python3`. CI runs the same checks on every push, along with formatting, `clippy`, a dependency security audit, licence compliance and a check of the GitHub Actions workflows.

## What is tested

| Where | What it checks |
| --- | --- |
| `rust/src/age.rs`, `rust/src/versions.rs` | Parsing ages such as "3 years 4 months", date arithmetic, and the rules for dated version ranges |
| `rust/tests/evaluate.rs` | The engine's answers for the bundled fixtures, with the date of the check fixed at 2026-04-29 |
| `rust/tests/historical.rs` | Choosing each dose from the schedule version in force when it fell due, and reporting gaps between versions |
| `rust/src/codelist.rs`, `rust/tests/product_maps.rs` | Reading codelists; matching every code in an entry's codelist; choosing the product map version in force on a date; rejecting gaps, overlaps, a code claimed by entries of different classes, and a generic product missing from its codelist |
| `rust/tests/schedule_format.rs` | Strict loading: unknown keys, an empty list of accepted classes and an impossible birth cohort are errors |
| `rust/tests/conformance.rs` and `js/test/conformance.mjs` | Both engines reproduce every expected output in `conformance/expected/` |

## The conformance suite

The conformance suite is what keeps the two engines in step. `conformance/cases.json` lists each case: a FHIR bundle from `conformance/fixtures/`, the schedule and product map to check it against, and the date of the check. The Rust engine is the reference, and it writes the expected output for each case:

```sh
cd rust && cargo run --bin conformance -- --generate
```

Regenerate the expected outputs only when a change to the engine's behaviour is intended, and review the diff of `conformance/expected/` in the same commit.

Most cases use the real UK schedule in `rules/`. A few use synthetic rules in `conformance/rules/`, to test a rule the real data does not use yet, such as one dose counting in two programmes. Their product codes are made up.

## Check it by hand

Run the engine on the 6-month-old fixture:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  evaluate \
  rules/schedule-uk-2026-01-01.toml \
  rules/product-map-uk-snomed-dm-2006-11-01.toml \
  conformance/fixtures/six-month-fully-vaccinated.json \
  --evaluated-at 2026-04-29
```

Add `--format json` for the full result. Without `--evaluated-at` the date of the check is today, so the same fixture gives a different answer once the next dose falls due.

To see that the engine is reading the record and the schedule, copy a fixture, change it, and run it again:

| Change | What should happen |
|---|---|
| Set `birthDate` to 2024-04-29, making the child two | The doses due at one year are now missing, so MMR, Hib/MenC, the third MenB dose and the second pneumococcal dose show as `BEHIND`, and the headline becomes `BEHIND_FOR_AGE` |
| Move the second 6-in-1 dose to 2025-12-29, five days after the first | That dose is marked `OUT-OF-SCHEDULE` because it is less than four weeks after the first, and it does not count |
| Delete the first rotavirus dose | The rotavirus series drops from complete to partial |
| Change a `vaccineCode` to a code that is not in the product map | The dose is listed under `Unmatched doses` as an unknown product code |

## The source documents

The schedule files cite the Green Book editions they were taken from. To download those PDFs for reference:

```sh
s/download-green-book.sh
```

The script skips files it has already downloaded; `--force` downloads them again. The PDFs go in `pdf/`, which is not committed.
