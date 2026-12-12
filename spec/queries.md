# Open Questions

Questions to answer before the next implementation pass. When a question is answered, record the decision in the spec or roadmap and delete it from this file.

## Releases

1. **How should releases be distributed? (R23)**

   `s/version++` and the release workflows are in place. A release currently publishes a GitHub Release with the changelog section as its notes, and nothing else. The options:

   1. **GitHub Release only.** People build from source with `cargo install --git`. Nothing to maintain beyond what exists. Suits a proof of concept that is not meant for use in care.
   2. **Binaries with cargo-dist, and a Homebrew tap.** As in other house-style Rust CLIs. Makes the CLI easy to try, which also makes it easier to mistake for a finished clinical tool, so the binaries and the tap description would need the same warning as the README.
   3. **crates.io as well.** Publishes the library for other Rust projects. The crate name `greenbook` needs checking, and a published crate is hard to withdraw.
   4. **npm for the JavaScript engine.** `js/package.json` exists, but nothing publishes it.

   A related choice: should the first release be v0.1.0 (R22) before this is settled? A GitHub-only release can be extended later without a new version.

## Schedule data

2. **Who reviews a change to the clinical content of `rules/`, and where is the review recorded?**

   R1 to R7 change the schedule data, and SAFETY.md says the output has not been clinically validated. The nightly runbook forbids the bot from touching that data, but nothing says what a human change needs before it merges. Options: the maintainer's own review recorded in the PR; a second named clinician's approval on the PR; or a field in each schedule file, such as `reviewed_by` and `reviewed_on`, so the review travels with the data. The answer may also need an entry in SAFETY.md.

3. **Is `earliest_age = "11 months"` for the one-year doses deliberate? (R2)**

   The 2026 schedule file lets the one-year doses (MMR, PCV, MenB and Hib/MenC) count from 11 months. Green Book chapter 11 gives them "on or after the child's first birthday" and says an MMR or MMRV dose given before one year should be discounted. If 11 months was a deliberate tolerance, it should be written down with its reason; if not, R2 corrects it to 12 months, and some expected outputs may change. The older schedule files do not use 11 months.
