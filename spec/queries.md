# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## Schedule data

1. **Is `earliest_age = "11 months"` for the one-year doses deliberate? (R2)**

   The 2026 schedule file lets the one-year doses (MMR, PCV, MenB and Hib/MenC) count from 11 months. Green Book chapter 11 gives them "on or after the child's first birthday" and says an MMR or MMRV dose given before one year should be discounted. If 11 months was a deliberate tolerance, it should be written down with its reason; if not, R2 corrects it to 12 months, and some expected outputs may change. The older schedule files do not use 11 months.
