# Open Questions

Questions to answer before the next implementation pass.

## Historical Versioning

1. **Do product maps need versions?**

   A single UK SNOMED product map can contain current and historical products, and antigen composition is stable per product. But code systems, displays, and available product codes can change. Should product maps stay one append-only file per coding system for now, or should they become versioned alongside schedule files?

   Unresolved. The local `sct` CLI (full SNOMED / CTV3 / ReadV2 interaction) is expected to surface edge cases and unresolved historical coding weirdness that will inform this decision. The standard's [product-map section](./standard.md#product-mapping-file-rulesproduct-map-uk-snomed-dmtoml) currently treats the map as a historical superset; that assumption is revisited once the coding-system audit is further along.