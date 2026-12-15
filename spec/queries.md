# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## Products

1. **Which concept should stand for Prevenar 13?**

   `rules/product-map-uk-snomed-dm-2006-11-01.toml` maps `10582301000001108` to class PCV, with the display "Prevenar 13 (product)". In SNOMED CT that concept is "PREVENAR 13 vaccine prefilled syringe 0.5mL" and has been inactive since 2010. The conformance fixtures that include a PCV dose use the same code. `s/check-snomed` lists it as a known exception until this is decided.

   In the dictionary of medicines and devices, Prevenar 13 has no trade family of its own. Its products sit under the trade family "Prevenar" (`10374501000001104`), which the map already lists for the older seven-valent vaccine. The options:

   1. **Keep the inactive code, and correct its display** to the concept's real name, with a note that records from before 2010 may carry it. Fixtures move to an active code.
   2. **Use the trade family "Prevenar" for both vaccines,** and drop the Prevenar 13 entry. Both are class PCV against pneumococcal disease, so conformance does not change. Fixtures move to `10374501000001104`.
   3. **Map the actual products,** such as "Prevenar 13 vaccine suspension for injection 0.5ml pre-filled syringes (Pfizer Ltd)" (`16649411000001104`), which is closer to the codes real records carry.

   Any option changes fixtures and expected outputs, so it needs a review. Real records usually carry product-level codes rather than trade families, and the map matches codes exactly, so option 3 also raises the wider question of matching by the SNOMED CT hierarchy (see standard.md, "Product Mapping File").
