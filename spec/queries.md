# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## A change that applies to doses already missed

`evaluate-auto` takes each dose from the schedule version in force when the dose was scheduled. Some changes reach back instead. The [HPV letter of 29 June 2023](https://www.gov.uk/government/publications/hpv-vaccination-programme-changes-from-september-2023-letter/hpv-vaccination-programme-changes-from-september-2023-letter) moved HPV from two doses to one from 1 September 2023, and said that a teenager who had already had one dose is fully vaccinated, and that every catch-up cohort under 25 moves to one dose. Once versions cover the years before September 2023 (R5), a teenager whose second dose was scheduled before then would be shown as behind for it, although the letter says they are not.

How should a schedule file say that its definition of a series replaces earlier versions' doses still outstanding on its start date? One option is a series-level field, say `replaces_outstanding = true`: from the version's start, a dose earlier versions scheduled but the child has not had is no longer expected if this version does not have it. The question has to be settled before the version from 1 January 2020 (two-dose HPV) is added.
