# Ubiquitous Language

The shared vocabulary of greenbook. Terms are **bold** on first use elsewhere in the docs. Where the team has used several words for one concept, the canonical term is given and the rejected ones listed as aliases to avoid.

## The schedule

| Term | Definition | Aliases to avoid |
| --- | --- | --- |
| **Schedule** | A versioned, computable set of recommended immunisations for one jurisdiction, effective from a given date. | programme set |
| **Schedule version** | A single dated snapshot of a schedule, stored as one file named for its `valid_from` date. | edition, revision |
| **Series** | One vaccination programme within a schedule (e.g. 6-in-1 primary, MMR second dose), comprising an ordered set of doses. | programme, course |
| **Dose** | A single *expected* administration within a series, carrying target / earliest / latest age and a minimum interval. | appointment, jab |
| **Eligibility** | The conditions deciding whether a patient is in scope for a series or a single dose: birth cohort, sex, and the male birth cohort for HPV. All must hold. | applicability |
| **Birth cohort** | The children born in a date range, `born_on_or_after` to `born_before`. Used when a schedule change applies by date of birth. | age group |
| **School year** | The year group a child is in at school. In England and Wales year N starts on 1 September of the school year in which the child turns N + 5. A series offered in a school year, such as HPV in year 8, names it in `school_year`. | year group |
| **Withdrawn dose** | A dose an earlier schedule version scheduled for a child that a later version, whose series applies to doses already missed (`replaces_outstanding`), no longer has. It is expected only if a valid dose was given. | cancelled dose |
| **Jurisdiction** | The country and authority whose schedule this is (e.g. UK / UKHSA). The UK code is the ISO 3166 exceptionally-reserved `UK`, used over the primary alpha-2 `GB` so the UK-wide scope (incl. Northern Ireland) is unambiguous. | region, locale |

## Products and antigens

| Term | Definition | Aliases to avoid |
| --- | --- | --- |
| **Antigen** | A disease target that vaccination protects against (diphtheria, Hib, measles). | disease, pathogen, vaccine target |
| **Product** | A specific marketed vaccine identified by a SNOMED code (e.g. Infanrix Hexa). | vaccine, brand, jab |
| **Product class** | The conformance unit the Green Book names (e.g. "6-in-1", "MMR", "Td/IPV"), grouping interchangeable products. | vaccine type, category |
| **Generic product** | A vaccine regardless of who makes it: the dm+d VTM (any form) or VMP (one form), e.g. "Measles + Mumps + Rubella vaccine". Product map entries are written at this level. | generic, VTM/VMP when the form does not matter |
| **Product map** | The file that sorts products into product classes. Each entry names a product class, its antigens and its generic products, and a codelist of every code that counts as the entry. | product table, vaccine mapping |
| **Codelist** | A `.codelist` file, in sct's plain-text format, listing every code that counts as one product map entry: its generic products, the actual products and packs beneath them, and their brands. Generated with `sct`, never edited by hand. | code set, value set (for this file) |
| **Antigen registry** | The set of antigens a schedule defines, referenced by its series. | antigen list |

## Evaluation

| Term | Definition | Aliases to avoid |
| --- | --- | --- |
| **Conformance** | Whether a patient received the doses the Green Book named, at valid ages and intervals; matched by **product class**. | compliance, adherence |
| **Accepts** | The product classes whose doses conform to a series, e.g. `["MMR", "MMRV"]`. | allowed products |
| **Coverage** | Which diseases a patient is protected against, computed across the **antigens** of every product received. | protection, immunity |
| **Matching** | Assigning a recorded dose to a series because the series **accepts** its **product class**. | antigen overlap (this *was* the matching rule; it is now coverage-only) |
| **Recorded dose** | A vaccination event present in the patient's record. | administered dose, given dose |
| **Valid dose** | A recorded dose that falls within the standard schedule for its assigned series (on or after `earliest_age`, interval met, not past `latest_age`). Counts toward completion. | counted dose |
| **Outside standard schedule** | A recorded dose that was given but breaks an age or interval rule - too early *or* too late. Recorded as received; does not count toward completion. Preferred over "invalid", because the dose is a real clinical event. | invalid dose |
| **Unmatched dose** | A recorded dose whose product class fits no series in the applicable schedule, or whose code is unknown. | orphan dose |
| **Dose sequencing** | Determining which dose number a recorded dose represents. **Date order is authoritative**; the recorded dose number and procedure code are cross-checks that **flag** disagreement, not override. | dose numbering |
| **Procedure code** | The SNOMED *procedure* code (UKCore-VaccinationProcedure extension) recorded at administration, which can name the dose ("...second dose..."). Distinct from the dm+d **product** code. Human-entered. | vaccination procedure |
| **Duplicate dose / echo** | The same physical vaccination recorded twice from different systems, often with different dates. Detected by a shared **procedure code**; the earliest is kept, the rest reported as duplicates, not counted. | repeat dose |
| **Flag** | A soft cross-check warning on a recorded dose (e.g. recorded dose number disagrees with date order). Does *not* affect validity; surfaced for human review. | error, warning |
| **Programme** | The series that name the same `programme` (e.g. the two MMR series in programme `mmr`), evaluated together so their doses are allocated across the series' slots by date, one dose per slot. A dose counts once in each programme that accepts its class. | course |
| **Due / not-yet-due** | Whether an expected dose's age has been reached by the evaluation date. The split that makes "up-to-date for age" computable. | overdue |
| **Series completion status** | A series' standing: `Complete`, `Partial`, `None`, or `NotApplicable`. | series result |
| **Up-to-date for age** | The **headline** status: every dose *due by the evaluation date* has been received and is valid; not-yet-due doses are not held against the patient. | on track |
| **Fully vaccinated** | A strict, age-independent flag: every applicable series is `Complete` (every dose at every age received and valid). Distinct from up-to-date-for-age; reported as an explicit flag, not the headline term. | fully immunised for life stage |
| **Overall status** | The headline age-relative determination: `UpToDateForAge`, `BehindForAge`, `Unvaccinated`, or `Unknown` - reported alongside the strict `fully_vaccinated` flag. | summary |

## Patient input

| Term | Definition | Aliases to avoid |
| --- | --- | --- |
| **Patient** | The individual being evaluated; source of date of birth and sex. | subject |
| **Immunisation** | A single vaccination event in the record (en-GB spelling; FHIR's resource is `Immunization`). | shot |
| **Vaccination record** | A patient together with their immunisations, parsed from a FHIR bundle. | patient record, history |
| **FHIR bundle** | The input document carrying one Patient and zero or more Immunizations. | input file |

## Publication and lifecycle (some deferred)

| Term | Definition | Aliases to avoid |
| --- | --- | --- |
| **Green Book** | The authoritative UK immunisation schedule publication (Chapter 11). | the guidance |
| **Source of truth** | The authoritative upstream artefact; the project's goal is for the computable schedule to be this, with the PDF generated *from* it. | master copy |
| **Render** | Pivoting a schedule from series-centric (authoring) to age-centric (publication) form. | export |
| **Historical versioning** | Selecting the schedule version that applied when each expected dose first became due (valid-time evaluation). | back-dating |
| **Catch-up schedule** | The alternative schedule for a patient presenting late. | late schedule |
| **At-risk rules** | Higher-priority series overriding the primary schedule for special clinical groups. | special cases |

## Relationships

- A **Schedule** contains many **Series**; each **Series** has an ordered set of **Doses**.
- A **Series** references exactly one **Product class** (for conformance) and one or more **Antigens** (for coverage).
- A **Product class** groups one or more **Products**; a **Product** covers one or more **Antigens**.
- A **Product class** may serve more than one **Series** - e.g. `MMR` maps to both the MMR first-dose and MMR second-dose series.
- A **Recorded dose** is matched to at most one **Series** by **Product class**; if none matches, it is an **Unmatched dose**.
- **Conformance** is determined per **Series**; **Coverage** is determined per **Antigen**.
- In historical evaluation, each expected **Dose** is selected from the **Schedule version** in force when that dose was scheduled for the **Patient**. A dose that versions schedule at different ages is decided once, on the earliest date a version still in force then scheduled it, so the child has it exactly once. Future not-yet-due doses are projected from the version in force on the evaluation date.

## Example dialogue

> **Dev:** "A child got one Infanrix Hexa dose. That product covers Hib, so does it count toward the Hib/MenC booster **series**?"

> **Clinical informaticist:** "No. For **conformance** we match by **product class**, not **antigen**. Infanrix Hexa is class `6-in-1`, so it only counts toward the `6in1-primary` series. The Hib/MenC booster is class `Hib/MenC` - only a Menitorix dose conforms there."

> **Dev:** "But the child *is* protected against Hib after that dose?"

> **Clinical informaticist:** "Right - that's **coverage**, a separate question answered over **antigens**. Hib coverage is satisfied; Hib/MenC booster conformance is not. Two questions, two answers."

> **Dev:** "And if they were given a 5-in-1 dose, which has no class in the 2026 schedule?"

> **Clinical informaticist:** "Against that **schedule version** it's an **unmatched dose** - it conforms to nothing here. Under **historical versioning** it would conform if the dose slot it filled was due under a schedule version that asked for 5-in-1."

> **Dev:** "Last one - `MMR` is one **product class** but there are two MMR **series**, first and second dose?"

> **Clinical informaticist:** "Yes. Both series are in the `mmr` **programme**, so they share the MMR doses in date order. From 2026 they also **accept** MMRV, and an MMRV dose counts in the `varicella` programme too. Series is the authoring unit; product class is the conformance key - don't conflate them."

## Flagged ambiguities

- **"coverage"** was originally used broadly ("comparing coverage… two different levels"). It is now reserved strictly for the **antigen / disease** view. The schedule-adherence sense is **Conformance**. See [conformance vs coverage](./conformance-vs-coverage.md).
- **"matching"** meant *antigen overlap* in the POC; it now means **product-class** matching for conformance. Antigen overlap is retained but only feeds **Coverage** - do not call it "matching".
- **"fully vaccinated"** was overloaded: "all applicable series `Complete`" versus "up-to-date for age". **Resolved**: the two senses are reported separately. **Up-to-date for age** is the headline age-relative status (`OverallStatus`); **Fully vaccinated** is retained as a strict, age-independent flag. A "fully immunised for life stage" status was considered and rejected as an unstable moving target. The loose clinical phrase "fully vaccinated" is therefore never the headline term here.
- **"dose"** spans *expected* dose (defined in a series) and *recorded* dose (administered, in the record). Qualify which is meant; use **Recorded dose** / **Valid dose** for the administered side.
- **Series vs product class** were 1:1 in the early GB data, which invites conflation. They are distinct: a series is the authoring unit and belongs to a **programme**; a product class is the conformance key. `MMR` (one class, two series) is the canonical disambiguator.
- **"Immunisation" vs "Immunization"** - en-GB is the domain spelling and used in our own types; the American `Immunization` is a FHIR wire-format resource name only.
