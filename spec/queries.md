# Open Questions

Questions to answer before the next implementation pass.

## Historical Versioning

1. **Do product maps need versions?**

   A single UK SNOMED product map can contain current and historical products, and antigen composition is stable per product. But code systems, displays, and available product codes can change. Should product maps stay one append-only file per coding system for now, or should they become versioned alongside schedule files?

   Unresolved. The local `sct` CLI (full SNOMED / CTV3 / ReadV2 interaction) is expected to surface edge cases and unresolved historical coding weirdness that will inform this decision. The standard's [product-map section](./standard.md#product-mapping-file-rulesproduct-map-uk-snomed-dmtoml) currently treats the map as a historical superset; that assumption is revisited once the coding-system audit is further along.

2. **How should one schedule version describe doses that depend on a birth cohort?**

   From 1 July 2025 and 1 January 2026, rows of the published schedule depend on the child's date of birth as well as on age. The appointment at 18 months (a fourth 6-in-1 dose and the second MMR dose) is for children born on or after 1 July 2024 only. Children born on or before 30 June 2024 keep the second MMR dose at three years and four months. The Hib/MenC vaccine at one year is withdrawn for children born on or after 1 July 2024.

   The engine selects each dose slot by the schedule version in force when the dose fell due. The format's only birth-cohort predicate is `male_born_on_or_after`, used for HPV. Neither document says how a dose that is offered to one birth cohort and not to another, inside one published schedule, is represented or selected. This needs a ruling before the 2025 and 2026 changes can be captured as schedule files.

   Candidate interpretations:

   - A general birth-cohort predicate on series or dose eligibility, such as `born_on_or_after` and `born_before`.
   - A catch-up rule with priority over the primary schedule, as described for future extensions in [standard.md](./standard.md).
   - One series per cohort.

   Sources: the letter of 30 April 2025 and its Annexe A, linked from [the schedule changelog](../docs/green-book/how-the-schedule-has-changed.md).

3. **Should a series accept more than one product class?**

   From 1 January 2026 the routine schedule offers MMRV in place of MMR. greenbook matches a dose to a series by product class, and the MMR series accept the class `MMR` only. [conformance-vs-coverage.md](./conformance-vs-coverage.md) deferred multi-class acceptance as an additive extension, and it is now needed.

   Candidate interpretations:

   - A list of accepted product classes on a series.
   - A separate MMRV series in each schedule version from 1 January 2026.
   - Recording MMRV products under the existing `MMR` class.

   Any answer also needs the MMRV products and a varicella antigen in the product map, with SNOMED concepts verified using `sct`.