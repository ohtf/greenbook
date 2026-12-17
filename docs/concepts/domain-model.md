# The domain model

The engine depends on a small set of terms, and on keeping them apart. The full glossary is in [`spec/ubiquitous-language.md`](https://github.com/ohtf/greenbook/blob/main/spec/ubiquitous-language.md).

## Schedule, series and dose

- **Schedule**: one dated version of the recommended immunisations for one jurisdiction.
- **Series**: one vaccination within a schedule, such as the 6-in-1 primary course or the second MMR dose. It is an ordered set of doses.
- **Dose**: one expected vaccination, with a target age, and optionally an earliest age, a latest age and a minimum interval since the previous dose.
- **Programme**: the series that share their doses. The first- and second-dose MMR series are both in programme `mmr`, so a child's earlier MMR dose fills the first and the later one fills the second.

The schedule is written series by series, because that is how you reason about one vaccine. The familiar table by age, "at 8 weeks give X, Y and Z", is meant to be generated from it for publication rather than written by hand.

## Eligibility

A series, or a single dose, can apply to some children and not to others:

- by sex, for programmes that were at first offered to one sex only, such as HPV;
- by birth cohort, for changes that apply by date of birth. From 1 January 2026, children born on or after 1 July 2024 have their second MMR dose at 18 months, and children born before that date have it at three years and four months.

A series a child is not eligible for is shown as not applicable and does not affect their status.

## Products and antigens

- **Antigen**: a disease that vaccination protects against, such as diphtheria, Hib or measles.
- **Product**: a specific vaccine, identified by a SNOMED code, such as Infanrix Hexa.

A product protects against one or more antigens. The product map records which:

> 6-in-1 vaccine (Infanrix Hexa, Vaxelis): diphtheria, tetanus, pertussis, polio, Hib and hepatitis B

## Matching the codes in real records

Records code the same vaccine in different ways: the actual product a manufacturer makes ("Infanrix Hexa vaccine powder and suspension for suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)"), its pack, its brand ("Infanrix Hexa"), or the generic product. SNOMED CT ties all of these to one generic product.

So the product map is written at the level of the generic product, and for each entry a codelist, generated with [sct](https://github.com/pacharanero/sct), lists every code that counts as it. A dose recorded at any of those levels matches. A code in none of the codelists is reported as an unknown product for a person to check.

## Product class

The Green Book names classes of vaccine, not brands: "6-in-1", "MMR", "Td/IPV".

- A product class groups products that can be used interchangeably. Infanrix Hexa and Vaxelis are both `6-in-1`.
- A series lists the product classes it accepts. A recorded dose counts towards a series if its product's class is one of them. From 2026 the MMR series accept both `MMR` and `MMRV`.
- A dose counts once in each programme that accepts its class, so an MMRV dose counts towards MMR and towards varicella.

!!! tip "Match by product class, not by antigen"
    A series and a product class are different things, and matching on shared antigens instead of on product class was the original bug. It pulled a 6-in-1 primary dose into the Hib/MenC booster, because both contain Hib. See [conformance and coverage](conformance-vs-coverage.md).

## How they fit together

```
Schedule (jurisdiction, valid_from)
└── Series "6-in-1 primary"    programme: 6-in-1    accepts: 6-in-1
    ├── Dose 1   target 8 weeks,  earliest 8 weeks
    ├── Dose 2   target 12 weeks, earliest 10 weeks, at least 4 weeks after dose 1
    └── Dose 3   target 16 weeks, earliest 14 weeks, at least 4 weeks after dose 2

Product map (coding system, valid_from)
└── 6-in-1 vaccine    class: 6-in-1    antigens: diphtheria, tetanus, pertussis, polio, Hib, hepatitis B
    ├── generic product: Diphtheria + Tetanus + Pertussis + Hepatitis B + Poliomyelitis + Hib vaccine
    └── codelist: 11 codes, including Infanrix Hexa and Vaxelis, their packs and their brands
```

A recorded dose of Infanrix Hexa, coded at any of those levels, is class `6-in-1`, so it counts towards the 6-in-1 primary series. It also protects against Hib, but that is the separate question of coverage.
