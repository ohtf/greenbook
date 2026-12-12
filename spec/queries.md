# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## Schedule data

1. **Who reviews a change to the clinical content of `rules/`, and where is the review recorded?**

   R1 to R7 change the schedule data, and SAFETY.md says the output has not been clinically validated. The nightly runbook forbids the bot from touching that data, but nothing says what a human change needs before it merges. Options: the maintainer's own review recorded in the PR; a second named clinician's approval on the PR; or a field in each schedule file, such as `reviewed_by` and `reviewed_on`, so the review travels with the data. The answer may also need an entry in SAFETY.md.

2. **Is `earliest_age = "11 months"` for the one-year doses deliberate? (R2)**

   The 2026 schedule file lets the one-year doses (MMR, PCV, MenB and Hib/MenC) count from 11 months. Green Book chapter 11 gives them "on or after the child's first birthday" and says an MMR or MMRV dose given before one year should be discounted. If 11 months was a deliberate tolerance, it should be written down with its reason; if not, R2 corrects it to 12 months, and some expected outputs may change. The older schedule files do not use 11 months.
