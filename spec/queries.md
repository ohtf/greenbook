# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## MenACWY in place of the teenage MenC booster

From autumn 2015 MenACWY replaced the MenC booster given with Td/IPV in school year 9 or 10; the [MenACWY letter of 22 June 2015](https://assets.publishing.service.gov.uk/media/5a815c51ed915d74e33fdc6c/150622_ACWY_bipartite_letter.pdf) calls it "a direct replacement for the MenC vaccination". Teenagers who turned 14 before 1 September 2015 are expected to have the MenC booster, whose series accepts only MenC vaccines, but some in school year 10 in 2015/16 had MenACWY instead. Should a MenACWY dose count for the MenC teenage booster? That would mean adding `MenACWY` to the `accepts` of `menc-teenage-booster` in `schedule-uk-2013-06-01.toml` and `schedule-uk-2014-09-01.toml`.

No evaluation today depends on it: those teenagers were born before November 2006, and their infant doses meet the gap error first. It matters once R7 adds the years before November 2006.
