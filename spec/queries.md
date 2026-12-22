# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## A change that applies to doses already missed

`evaluate-auto` takes each dose from the schedule version in force when the dose was scheduled. Some changes reach back instead. The [HPV letter of 29 June 2023](https://www.gov.uk/government/publications/hpv-vaccination-programme-changes-from-september-2023-letter/hpv-vaccination-programme-changes-from-september-2023-letter) moved HPV from two doses to one from 1 September 2023, and said that a teenager who had already had one dose is fully vaccinated, and that every catch-up cohort under 25 moves to one dose. Once versions cover the years before September 2023 (R5), a teenager whose second dose was scheduled before then would be shown as behind for it, although the letter says they are not.

How should a schedule file say that its definition of a series replaces earlier versions' doses still outstanding on its start date? One option is a series-level field, say `replaces_outstanding = true`: from the version's start, a dose earlier versions scheduled but the child has not had is no longer expected if this version does not have it. The question has to be settled before the version from 1 January 2020 (two-dose HPV) is added.

## Doses given by school year

greenbook times every dose by age, but the teenage programmes run by school year: HPV in school year 8, and Td/IPV with the MenC or MenACWY booster in year 9 (year 10 in some areas, and everywhere for the first MenC boosters in 2013/14). `evaluate-auto` takes each dose from the version in force on the date of its `target_age`. The 12th birthday, the target age for the first HPV dose, always falls in school year 7, so a change that starts with a school year reaches its first cohort a version late:

- HPV became two doses from September 2014, for girls in year 8 from then, born on or after 1 September 2001. They turned 12 under the three-dose version. `schedule-uk-2013-06-01.toml` limits its doses 2 and 3 to girls born before that date to get them right.
- HPV for boys from September 2019, born on or after 1 September 2006. They turned 12 under the girls-only version. `evaluate-auto` gets them right because a series takes the eligibility of the latest version it merges.
- MenACWY replaced the MenC booster from September 2015 in year 9 or 10. Teenagers in year 10 in 2015/16 turned 14 before then, so they are expected to have the MenC booster, which accepts only MenC vaccines, although some had MenACWY instead.

In England and Wales the birthday that falls in school year N is the (N + 5)th: the 13th in year 8 and the 14th in year 9. Options:

1. Set the `target_age` of each school-year dose to that birthday: 13 years for the first HPV dose. A data change only, and the two workarounds above would no longer be needed. The rendered schedule would show HPV at 13, the upper end of the published "12 to 13 years", and doses timed from it, such as the second HPV dose, would fall due later.
2. Add a `school_year` field to doses and decide them by school year. Closer to the source, but it needs an engine and spec change, and the cut-off date differs in Scotland and Northern Ireland.

Separately, should a MenACWY dose count for the MenC teenage booster, since the MenACWY letter of 22 June 2015 calls it a direct replacement? That would mean adding `MenACWY` to that series' `accepts` in the 2013 and 2014 files.

No evaluation today gets a wrong answer from this: the girls and teenagers in the first and third cases were born before November 2006 and meet the gap error first, and the boys in the second are handled. It matters once R7 adds the years before November 2006, and for any later change that starts with a school year.
