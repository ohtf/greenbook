# Clinical Safety

## What greenbook is

greenbook is a proof-of-concept computable representation of the UK routine childhood immunisation schedule (the Green Book) and an evaluation engine that reads a patient's FHIR R4 immunisation history and reports whether they are up to date for their age, which doses are missing, and (strictly) whether every dose the schedule defines has been given.

It is a read-only evaluation tool. It does not recommend, prescribe, order, withhold, or administer any vaccine. It does not interact with any clinical system that records or delivers care. It consumes a FHIR bundle and emits a report.

## What greenbook is not

- It is not a clinical decision support tool that tells a clinician what to do next.
- It is not authorised for direct clinical use. No part of greenbook is deployed in any NHS setting, integrated with any electronic patient record, or exposed to any clinical workflow.
- It does not verify the correctness of the FHIR data it receives. A malformed, incomplete, or historically coded record can produce a misleading evaluation. The report assumes the input record is a faithful representation of what was administered.
- It is not a substitute for clinical judgement or for the published Green Book, which remains the authoritative human-readable source.

## Intended users and use environment

The intended audience is clinical informaticians, software engineers building vaccination-status features, and researchers evaluating computable schedule representations. The bundled web demo is an educational and explanatory tool, not a clinical device. Any future deployment into a clinical workflow would require a separate clinical safety process, hazard analysis, and governance approval before use.

## Clinical safety owner

Marcus Baw is the current safety owner for this proof-of-concept. A named Clinical Safety Officer would be required before any deployment into a clinical setting.

## Current safety status

Experimental. Not certified, not deployed, not authorised for clinical use. The engine and its outputs have not been independently clinically validated against the published Green Book by a Clinical Safety Officer.

## Known hazards

| ID | Hazard | Cause | Consequence | Mitigation | Status |
| --- | --- | --- | --- | --- | --- |
| H1 | Incorrect vaccination status reported | Bug in the conformance engine, stale schedule data, or a miscurated product map | A patient or clinician acts on a wrong "up to date" / "behind for age" determination | Engine is a POC, not deployed; outputs carry no clinical authority; demo labels outputs as explanatory; conformance suite covers known cases but is not exhaustive | Open |
| H2 | Misleading evaluation from incomplete FHIR input | Missing doses, missing sex or DOB, historically coded products not in the product map | Report understates or misrepresents protection | Evaluator surfaces Unknown status and unmatched-dose flags for missing data; product map is a historical superset but gaps remain; outputs require human review | Open |
| H3 | Schedule data drifts from the published Green Book | Manual curation error in a TOML schedule file | Conformance evaluated against the wrong rules | Schedule files are versioned in git with a source_document and source_url per file; the maintainer reviews every change to schedule data before it merges; `s/check-schedule-sources`, run nightly, reports updates to the published schedule on GOV.UK and nhs.uk that have not been reviewed. No automated comparison of content yet | Open |
| H4 | Historical schedule reconstruction is wrong | Pre-2006 sources are scarce and interpretation is uncertain | A historical patient is judged against rules that did not actually apply | Historical schedule slices cite their source; the verbose report may show schedule-selection rationale; deep-history curation is incomplete | Open |
| H5 | Tool used beyond its stated scope | A consumer treats POC output as clinical advice or integrates it into a live clinical workflow without a safety case | Patient harm from acting on unvalidated output | This SAFETY.md states the scope and limits clearly; any integration requires its own DCB0129/DCB0160 process and Clinical Safety Officer sign-off | Open |

**H3 has occurred.** On 2026-12-10 the schedule files were compared with the published schedule. `rules/schedule-uk-2026-01-01.toml` did not include the changes that took effect on 1 July 2025 and 1 January 2026, and on 2026-12-12 its HPV series was found to have two doses, although HPV has been one dose since 1 September 2023. On 2026-12-17 the file was rewritten from Green Book chapter 11 of 30 March 2026, and `rules/schedule-uk-2025-07-01.toml` was added from the chapter of 28 May 2025 ([roadmap](spec/roadmap.md) R1). On 2026-12-22 `rules/schedule-uk-2023-09-01.toml` was added from UKHSA's complete routine immunisation schedule of 1 September 2023 (R5). The 2014 file ran to 19 September 2016 although MenB and MenACWY began on 1 September 2015; on 2026-12-22 it was ended on 31 August 2015, and versions from 1 September 2015, 1 July 2016, 1 August 2017 and 1 September 2019 were added from PHE's published schedules (R4, R5). The 2010 file ended on 6 May 2013, when a revised chapter 11 was published and then withdrawn, leaving no file until 1 September 2014; on 2026-12-22 it was ended on 31 May 2013 and a version from 1 June 2013 was added from PHE's poster of the routine schedule from that date (R3). On 2026-12-23 a version from 1 January 2020 was added from PHE's schedule of that date and the PCV letter of 20 December 2019, closing the last gap after November 2006 (R5). At the same time HPV courses were made to follow the version in force when a child starts school year 8, and the 2023 file to withdraw a second HPV dose still outstanding on 1 September 2023, as the HPV letter of 29 June 2023 does. The 2006 file ran to 30 November 2010 without HPV, although HPV for girls in school year 8 began in September 2008; on 2026-12-23 it was ended on 31 August 2008 and a version from 1 September 2008 was added from the Chief Medical Officer's letter of 2 May 2008 and Green Book chapter 18a (R30). No schedule file covers dates before November 2006, and `evaluate-auto` stops with an error for any child with a dose due then, which fails safe. The comparison is recorded in [the schedule changelog](docs/green-book/how-the-schedule-has-changed.md), and the corrections are listed in the [roadmap](spec/roadmap.md).

**H2 was likely for any real record until 2026-12-17.** On 2026-12-16 the vaccine codes in NHS England's sandbox records were compared with the product map. Real records code the actual product, such as a particular manufacturer's pre-filled syringe, while the map listed brands and matched codes exactly, so those doses would have been reported as unknown products and the child as behind for age. Since 2026-12-17 ([roadmap](spec/roadmap.md) R24) products are matched through the SNOMED CT hierarchy: actual-product, pack, brand and generic-product codes all match. Two gaps remain. A code SNOMED CT has retired is still reported as unknown (R25), and a vaccine newer than the SNOMED CT release the codelists were generated from is unknown until they are regenerated. Both fail safe: the dose is listed for a person to check, not counted wrongly.

**H4 occurred where a schedule change moved a dose, until 2026-12-22.** `evaluate-auto` took each version's dose slot only if that version was in force on the slot's own date. Where a new version moved a dose and the change date fell between the old and new dates, the child was expected to have the dose twice or not at all. Children born around November 2009 were expected to have no MMR dose and no PCV booster at one year, because the 2006 schedule gives them at 13 months and the December 2010 schedule at 12 months. The same fault would have hit babies around the change of 1 July 2025 once versions covered the months before it. Since 2026-12-22 ([roadmap](spec/roadmap.md) R27) each dose is decided once across versions. The fix also stopped `evaluate-auto` reporting a gap for a dose that belongs to another birth cohort.

## Medical-device applicability

- Intended purpose: read-only evaluation of a FHIR vaccination history against a computable schedule for research, demonstration, and software-engineering purposes. Not intended for diagnosis, prevention, monitoring, treatment, or alleviation of disease in a clinical workflow.
- Decision-maker and role: Marcus Baw, project owner.
- Decision date: 2026-12-07.
- Next review date: before any deployment, integration, or public clinical claim, or 2026-12-07 plus one year, whichever is sooner.
- Evidence considered: the UK Medical Devices Regulations 2002 (as amended), MHRA guidance on [borderline products](https://www.gov.uk/guidance/borderline-products-how-to-tell-if-your-product-is-a-medical-device) and [regulating medical devices in the UK](https://www.gov.uk/guidance/regulating-medical-devices-in-the-uk) (accessed 2026-12-07), and NHS England guidance on [DCB0129 and DCB0160 applicability](https://digital.nhs.uk/services/clinical-safety/applicability-of-dcb-0129-and-dcb-0160/step-by-step-guidance).
- Conclusion: on the current evidence and stated intended purpose, the project does not consider medical-device or IVD obligations currently applicable. A read-only research and demonstration tool that does not drive a clinical decision is outside scope. This conclusion must be revisited the moment the intended purpose, a clinical claim, or a deployment context changes, because any of those can bring it back into scope.
- Actions and owner: Marcus Baw to reassess before any change of intended purpose, clinical claim, integration with a medical device or EPR, or deployment. Record the reassessment here.
- Reassessment triggers: a change to intended purpose or clinical claims; integration with an electronic patient record or any medical device; deployment into an NHS or clinical setting; use to inform a clinical decision about an individual patient; a change to the regulatory framework.

## Safety and implementation stay linked

When a code change affects evaluation behaviour, eligibility logic, schedule data, or the conformance model, update this file in the same change or explain why no safety update is needed. Tests for safety-relevant behaviour should cite the hazard they protect where practical.

This file is a living document. It is not a release-time paperwork exercise.
