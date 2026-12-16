# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## Products

1. **How should product codes in real records be matched? (R24)**

   The product map lists brands ("trade families" in dm+d), such as `9238601000001104` "Cervarix (product)", and the engines match codes exactly. Real records code the actual product. NHS England's sandbox records use, for example, `12238911000001100` "Cervarix vaccine suspension for injection 0.5ml pre-filled syringes (GlaxoSmithKline UK Ltd)". That code is not in the map, so the dose is reported as an unknown product. In SNOMED CT its parents are the brand "Cervarix" and the generic product "Human papillomavirus (type 16, 18) vaccine (adsorbed) suspension for injection 0.5ml pre-filled syringes", so matching through the hierarchy would find it.

   Listing every actual product by hand (option 3 of the earlier Prevenar question) would work today and go stale with each new pack or manufacturer. The recommendation is to keep the map written by a person at a parent level and generate the rest:

   - The map keeps one readable entry per brand or generic product, with its class and antigens.
   - A script runs `sct ecl expand "<< <code>"` for each entry and writes every code beneath it to a generated, committed file. Both engines read that file and still match exactly, so neither needs a terminology server, and the JavaScript demo keeps working offline.
   - The script fails if a code falls under two entries of different classes, and runs again for each SNOMED CT release. `s/check-snomed` checks the authored entries as it does now.

   The choice to make is the level of the entries. Brand entries match how the map reads now. Generic-product entries (the dm+d VMP) follow the vaccine's composition, which is what decides its class, and also catch records coded generically, which some systems do. Both can sit in one map.

   Prevenar 13 is settled either way. It has no brand of its own: its products sit under the brand "Prevenar" (`10374501000001104`), which the map already lists, and under a generic pneumococcal conjugate vaccine. The inactive code `10582301000001108` can go, and the fixtures move to actual-product codes like real records.
