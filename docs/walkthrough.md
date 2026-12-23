# Walkthrough

The [headline answer](getting-started.md) is where to start, not where to stop. This walkthrough looks behind it using the conformance fixtures: small FHIR bundles, each built to show one behaviour, that every implementation is tested against.

Every command runs from the root of the repository and uses the Rust command-line tool. The JavaScript engine and the [interactive demo](demo/index.html) give the same results.

| Fixture | What it shows |
|---------|---------------|
| `six-month-fully-vaccinated` | A baby who has had every dose so far: up to date for age, not yet fully vaccinated |
| `behind-for-age-toddler` | Infant doses given, one-year and 18-month appointments missed: behind for age |
| `out-of-schedule-doses` | Doses given too early and too late: recorded, not counted |
| `unmatched-doses` | A 5-in-1 dose and an unknown product code: listed, not dropped |
| `mmr-both-doses` | Two MMR series sharing their doses by date |
| `duplicate-echo` | The same vaccination recorded twice: duplicate detected |
| `dose-number-mismatch` | A wrong recorded dose number: date order wins, and the mismatch is flagged |
| `dose-dated-before-birth` | A dose keyed with the wrong year, before the child was born: outside the schedule, with a note to check the record |
| `one-year-doses-before-first-birthday` | The one-year doses given five days before the first birthday |
| `current-schedule-18-month-old` | Every dose of the 2025 and 2026 schedule on time, including MMRV at one year and 18 months: up to date |
| `mmrv-transition-born-late-2024` | A child born in late 2024 with MMR at one year and MMRV at 18 months: MMR complete, one of two varicella doses |
| `hpv-cervarix-product-pack-and-generic` | One vaccine coded three ways, as actual product, pack and generic product: all three count |
| `historical-pediacel-2006` | A 5-in-1 dose from 2007, checked against the 2006 schedule it was given under |
| `mmrv-counts-in-two-programmes` | One MMRV dose counting towards MMR and towards varicella (synthetic rules) |
| `cohort-born-before-july-2024`, `cohort-born-after-july-2024` | Doses that depend on date of birth (synthetic rules) |
| `sex-unknown-hpv` | Sex recorded as unknown: series that depend on sex are applied, and marked uncertain (synthetic rules) |
| `male-born-before-hpv-cohort` | A boy born before the HPV cut-off for boys: that series does not apply to him (synthetic rules) |

## Which series are met

Without `--format status`, the default report shows conformance for each series. For the 6-month-old:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  evaluate rules/schedule-uk-2026-01-01.toml rules/product-map-uk-snomed-dm-2006-11-01.toml \
  conformance/fixtures/six-month-fully-vaccinated.json --evaluated-at 2026-04-29
```

```text
Up-to-date status: UP_TO_DATE_FOR_AGE
Fully vaccinated:  no (strict: every eligible series complete)

By series:
---------
  [PARTIAL    ] 6-in-1 (3/3 due, 4 total) - up to date
      - ok              2025-12-24  dose 1  (1mo 3w 4d)  [Infanrix Hexa vaccine powder and suspension for suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)]
      - ok              2026-01-21  dose 2  (2mo 3w 2d)  [Infanrix Hexa vaccine powder and suspension for suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)]
      - ok              2026-02-18  dose 3  (3mo 2w 6d)  [Infanrix Hexa vaccine powder and suspension for suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)]
  [COMPLETE   ] Rotavirus (2/2 due, 2 total) - up to date
      - ok              2025-12-24  dose 1  (1mo 3w 4d)  [Rotarix vaccine live oral suspension 1.5ml tube (GlaxoSmithKline UK Ltd)]
      - ok              2026-01-21  dose 2  (2mo 3w 2d)  [Rotarix vaccine live oral suspension 1.5ml tube (GlaxoSmithKline UK Ltd)]
  [PARTIAL    ] MenB (2/2 due, 3 total) - up to date
```

The doses are recorded as real records code them: the actual product a manufacturer makes, here Infanrix Hexa and Rotarix. The [product map](concepts/domain-model.md#matching-the-codes-in-real-records) matches such codes, and packs, brands and generic products too, through codelists generated from SNOMED CT. Read the counts as valid doses out of those due, then the series total. The 6-in-1 and MenB are `PARTIAL` but still up to date: the fourth 6-in-1 dose is due at 18 months and the third MenB dose at one year, so neither is held against a 6-month-old. The Hib/MenC and Td/IPV boosters show no doses and no false flags, because a dose counts only towards a series that accepts its [product class](concepts/conformance-vs-coverage.md). A 6-in-1 dose is never pulled into a booster series because of shared antigens.

## Behind for age

A toddler with the same infant doses who missed the one-year appointment:

```sh
# … conformance/fixtures/behind-for-age-toddler.json …
```

```text
Up-to-date status: BEHIND_FOR_AGE
  [PARTIAL    ] 6-in-1 (3/4 due, 4 total) - BEHIND
  [PARTIAL    ] MenB (2/3 due, 3 total) - BEHIND
  [PARTIAL    ] PCV (pneumococcal) (1/2 due, 2 total) - BEHIND
  [NONE       ] MMR (first dose) (0/1 due, 1 total) - BEHIND
  [NONE       ] MMR (second dose) (0/1 due, 1 total) - BEHIND
  [NONE       ] Varicella (chickenpox) (0/1 due, 2 total) - BEHIND
```

The toddler had the infant doses but missed the one-year appointment, and is checked on the day they turn 18 months, so the 18-month doses are due as well. The headline turns to `BEHIND_FOR_AGE`, and the series marked `BEHIND` are the list of doses to catch up. Born after 1 July 2024, the toddler has no Hib/MenC dose to miss, and has a fourth 6-in-1 dose and the second MMR dose at 18 months instead.

## Outside the standard schedule

`out-of-schedule-doses` has a second 6-in-1 dose given a week too early and a rotavirus dose given after its cut-off. Both are recorded, neither counts, and each carries its reason:

```text
      - OUT-OF-SCHEDULE  2025-12-31  dose 2  (2mo 2d)  [Infanrix Hexa vaccine powder and suspension for suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)]
          ! given before earliest_age 10 weeks (2026-01-07) - outside standard schedule
      - OUT-OF-SCHEDULE  2026-03-01  dose 1  (4mo 1d)  [Rotarix vaccine live oral suspension 1.5ml tube (GlaxoSmithKline UK Ltd)]
          ! given after latest_age 14 weeks 6 days (2026-02-10) - outside standard schedule
```

The engine does not call these doses invalid or leave them out. They were real vaccinations, so they are [labelled](concepts/status-model.md) as outside the standard schedule for a person to review.

## Unmatched doses

`unmatched-doses` has a Pediacel 5-in-1 dose, which the 2026 schedule no longer uses, and a product code the product map does not know. Both are listed:

```text
Unmatched doses:
---------------
  - 2026-01-21  [Pediacel vaccine (product)]  (product class "5-in-1" has no series in this schedule version)
  - 2026-01-21  [Unknown investigational vaccine]  (unknown product code (not in the product map))
```

The 5-in-1 dose is unmatched against today's schedule. Checked against the schedule version that asked for a 5-in-1 course, it counts; the next section shows this.

## The schedule that applied at the time

`rules/` holds several schedule versions and product map versions. List them with:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  versions rules --country UK
```

```text
Schedule versions:
2006-11-01  effective_to=2008-09-01  rules/schedule-uk-2006-11-01.toml  Immunisation against infectious disease 2006, Chapter 11, Table 11.1
2008-09-01  effective_to=2010-12-01  rules/schedule-uk-2008-09-01.toml  PL/CMO/2008/4, Introduction of human papillomavirus vaccine into the national immunisation programme, 2 May 2008
2010-12-01  effective_to=2013-06-01  rules/schedule-uk-2010-12-01.toml  Green Book Chapter 11, December 2010, Table 11.1
2013-06-01  effective_to=2014-09-01  rules/schedule-uk-2013-06-01.toml  Routine childhood immunisations from June 2013, Public Health England
2014-09-01  effective_to=2015-09-01  rules/schedule-uk-2014-09-01.toml  Green Book Chapter 11, April 2014, Table 11.1
2015-09-01  effective_to=2016-07-01  rules/schedule-uk-2015-09-01.toml  The routine immunisation schedule from summer 2015, Public Health England
2016-07-01  effective_to=2017-08-01  rules/schedule-uk-2016-07-01.toml  The routine immunisation schedule from summer 2016, Public Health England
2017-08-01  effective_to=2019-09-01  rules/schedule-uk-2017-08-01.toml  The routine immunisation schedule from autumn 2017, Public Health England
2019-09-01  effective_to=2020-01-01  rules/schedule-uk-2019-09-01.toml  The routine immunisation schedule from autumn 2019, Public Health England
2020-01-01  effective_to=2023-09-01  rules/schedule-uk-2020-01-01.toml  The routine immunisation schedule from January 2020, Public Health England
2023-09-01  effective_to=2025-07-01  rules/schedule-uk-2023-09-01.toml  Complete routine immunisation schedule from 1 September 2023, UKHSA (published 8 September 2023)
2025-07-01  effective_to=2026-01-01  rules/schedule-uk-2025-07-01.toml  Green Book chapter 11, 28 May 2025 (published 3 June 2025), Table 11.1
2026-01-01  effective_to=open  rules/schedule-uk-2026-01-01.toml  Green Book chapter 11, 30 March 2026, Table 1

Product map versions (snomed-uk-dm):
2006-11-01  effective_to=open  rules/product-map-uk-snomed-dm-2006-11-01.toml
```

(The full output also prints each version's summary of changes.) The versions cover every date from November 2006. Nothing earlier is covered yet, and [how the schedule has changed](green-book/how-the-schedule-has-changed.md) lists what is missing.

`evaluate-auto` builds a schedule for one child by taking each expected dose from the schedule version in force when that dose fell due. This is what makes it practical to review an older record.

The bundled example is a child born in November 2006 with one Pediacel 5-in-1 dose at two months:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  evaluate-auto rules \
  conformance/fixtures/historical-pediacel-2006.json \
  --evaluated-at 2007-01-15 --verbose
```

```text
Schedule version:  2006-11-01
Product map:       rules/product-map-uk-snomed-dm-2006-11-01.toml (valid from 2006-11-01)
Schedule rule:     each dose (series and dose number) is taken from the schedule version in force on the earliest date any version scheduled it before that version ended, by target age or, for a series offered in a school year, the start of that year; not-yet-due doses are projected from the version in force on evaluated_at; a later version that replaces outstanding doses withdraws those it does not have unless a valid dose fills them
Schedule versions:
  - 2006-11-01 to 2008-09-01  Immunisation against infectious disease 2006, Chapter 11, Table 11.1
Up-to-date status: BEHIND_FOR_AGE
Fully vaccinated:  no (strict: every eligible series complete)

By series:
---------
  [PARTIAL    ] 5-in-1 (1/1 due, 3 total) - up to date
      - ok              2007-01-01  dose 1  (2mo)  [Pediacel (product)]
  [NONE       ] PCV (pneumococcal) (0/1 due, 3 total) - BEHIND
```

The child is behind overall, because a pneumococcal dose was also due by the date of the check. The Pediacel dose itself counts towards the 2006 5-in-1 series.

Check the same record against the 2026 schedule instead, and you get the mistake that greenbook exists to avoid:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  evaluate rules/schedule-uk-2026-01-01.toml rules/product-map-uk-snomed-dm-2006-11-01.toml \
  conformance/fixtures/historical-pediacel-2006.json --evaluated-at 2007-01-15
```

```text
Unmatched doses:
---------------
  - 2007-01-01  [Pediacel (product)]  (product class "5-in-1" has no series in this schedule version)
```

That is the difference between laying today's schedule over an old record and checking the record against the schedule that existed at the time.

## Checking a schedule file against its source

The schedule files are written series by series, but the Green Book publishes a table by age. `render` turns one into the other, so a schedule file can be read side by side with the table in its source document:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  render rules/schedule-uk-2014-09-01.toml
```

Each row is an age, with each dose due then, the diseases it protects against, the window in which it counts when that differs from the target age, and who it is for. `--format markdown` gives a Markdown table and `--format json` the rows.

## Shared doses and duplicate records

Two cases that catch out simpler tools:

- `mmr-both-doses`: the first- and second-dose MMR series are in one programme, so the recorded doses are shared between them by date. Both land in the right series, with no "extra dose" or "too early" flag.
- `duplicate-echo`: the same vaccination recorded twice, by two systems. The shared SNOMED procedure code identifies the duplicate; the earliest record is kept and the other listed:

```text
Duplicate doses:
---------------
  - 2026-01-10  [Infanrix Hexa vaccine powder and suspension for suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)]  (likely duplicate of 2025-12-24; same procedure code)
```

`dose-number-mismatch` is a related case: a dose recorded as "dose 2" that the dates show is dose 1. Date order decides, and the recorded number is a cross-check that raises a flag.

## Rules the real data does not use yet

Two rules the 2025 and 2026 schedule changes need are built and tested, but are not in the UK schedule files yet. Their fixtures use synthetic rules in `conformance/rules/`, with made-up product codes.

One dose can count in two programmes. A child who has MMR at one year and MMRV at 18 months, checked against a schedule whose MMR series and varicella series both accept MMRV:

```sh
cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
  evaluate conformance/rules/schedule-test-programmes.toml conformance/rules/product-map-test.toml \
  conformance/fixtures/mmrv-counts-in-two-programmes.json --evaluated-at 2025-08-01
```

```text
  [COMPLETE   ] MMR (first dose) (1/1 due, 1 total) - up to date
      - ok              2025-01-10  dose 1  (1y)  [Synthetic MMR vaccine]
  [COMPLETE   ] MMR (second dose) (1/1 due, 1 total) - up to date
      - ok              2025-07-10  dose 2  (1y 6mo)  [Synthetic MMRV vaccine]
  [PARTIAL    ] Varicella (1/2 due, 2 total) - BEHIND
      - ok              2025-07-10  dose 1  (1y 6mo)  [Synthetic MMRV vaccine]
```

The MMRV dose is the second MMR dose and the first varicella dose. The child has had both MMR doses but is one varicella dose short.

A series or a dose can apply by date of birth. The cohort fixtures follow the change of 1 July 2024. A child born after that date has their second MMR dose and a fourth 6-in-1 dose at 18 months, and Hib/MenC does not apply to them:

```text
  [COMPLETE   ] MMR (second dose) (1/1 due, 1 total) - up to date
      - ok              2026-02-01  dose 2  (1y 6mo)  [Synthetic MMR vaccine]
  [N/A        ] Hib/MenC (0/1 due, 1 total) - not applicable
      note: born on 2024-08-01 - outside the birth cohort for this series (born before 2024-07-01)
  [COMPLETE   ] 6-in-1 (fourth dose) (1/1 due, 1 total) - up to date
```

## Coverage: which diseases are covered

Conformance asks whether the child had the doses the schedule names. Coverage asks which diseases the child is protected against, worked out from the [antigens](concepts/domain-model.md) of every product received. The reference engine reports conformance. The JavaScript engine and the [interactive demo](demo/index.html) add a coverage view.

The demo shows both side by side for each fixture above, or for a patient you build yourself: recorded doses, conformance by series, coverage by antigen, and the headline status.

[:octicons-arrow-right-24: Open the interactive demo](demo/index.html){ .md-button }
[:octicons-arrow-right-24: See the presentation](presentation/presentation.html){ .md-button }
