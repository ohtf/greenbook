# Open Questions

Questions to answer before the next implementation pass.

## Historical Versioning

1. **Should a series accept more than one product class?**

   From 1 January 2026 the routine schedule offers MMRV in place of MMR. greenbook matches a dose to a series by product class, and the MMR series accept the class `MMR` only. [conformance-vs-coverage.md](./conformance-vs-coverage.md) deferred multi-class acceptance as an additive extension, and it is now needed.

   Every option needs the same preparation. The product map needs entries for the two MMRV vaccines, ProQuad and Priorix Tetra, with their SNOMED concepts verified using `sct`. The antigen registry needs varicella. The Green Book must also be checked for whether a child who cannot have a varicella vaccine is offered MMR instead, because that decides whether MMR should still conform in a 2026 schedule.

   The options:

   1. **A series lists every product class it accepts.** Each series has a list of accepted classes in place of its single class, for example `accepts = ["MMR", "MMRV"]`. The schedule file for each period decides the list: files before 1 January 2026 accept `MMR` only, and files from that date can accept both. An MMRV dose and an MMR dose both conform to the MMR series. Coverage is unaffected, because it uses each product's own antigens, so an MMRV dose counts towards varicella as well. This needs a format change to every series in every schedule file, a change to the matching rule in both engines, and regenerated goldens.

   2. **A separate MMRV series from 1 January 2026.** The matching rule does not change. The schedule file for 1 January 2026 has new series whose class is `MMRV`, in place of the MMR series. An MMRV dose conforms. An MMR dose given from that date conforms to nothing in that schedule and is reported as unmatched. A child with one MMR dose and one MMRV dose is not handled unless the MMR series are kept as well, which brings back the need to accept more than one class. This needs no engine change.

   3. **Record MMRV products under the existing `MMR` class.** Neither the schedule format nor the engine changes. The entries for the two MMRV vaccines in the product map carry the class `MMR` and list varicella among their antigens. An MMRV dose conforms in every schedule version, including years in which the UK schedule did not offer it. Conformance cannot tell an MMRV dose from an MMR dose. This is the smallest change.
