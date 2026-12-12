# The status model

"Is this child fully vaccinated?" sounds like a yes-or-no question, but it has two reasonable meanings, so greenbook gives two answers. It also reports the parts of a record that do not fit, so that a person can look at them.

## Two answers

=== "Up to date for age (the headline)"

    Every dose due by the date of the check has been given.

    A 6-month-old who has had every dose so far is up to date for age, even though MMR and HPV are still to come, because those are not due yet. This is usually what a clinician wants to know.

    Values: `UpToDateForAge` · `BehindForAge` · `Unvaccinated` · `Unknown`

=== "Fully vaccinated (strict)"

    Every dose in the schedule has been given, at every age.

    The same 6-month-old is not fully vaccinated, which is correct: they have not had the doses that come later. This answer does not depend on age.

[`--format status`](../getting-started.md) reduces the headline to one line, green or red. A green "up to date for age" does not mean "fully vaccinated".

## Records that do not fit

Real records are untidy. greenbook reports two kinds of problem that a simpler tool might drop without a word.

!!! warning "Outside the standard schedule"
    A dose given too early, too late, or too soon after the previous one is recorded as received but does not count towards its series. The report gives the reason. greenbook does not call such a dose "invalid": it was a real vaccination, and the label is there for a person to review.

    A dose dated before the child was born is outside the standard schedule too. It cannot have been given on that date, so the note asks for the record to be checked.

!!! warning "Unmatched dose"
    A dose whose product class no series in the applicable schedule accepts, or whose product code is unknown, is listed separately. A 5-in-1 dose checked against the 2026 schedule is unmatched, for example. The same dose does count when the record is checked against the schedule version that asked for a 5-in-1 course; see [why a computable version is necessary](../green-book/why-computable.md).

## Which dose is which

When a programme has several doses recorded, which is dose 1, dose 2 or dose 3? greenbook takes date order as authoritative. The dose number recorded in FHIR (`protocolApplied`) and the SNOMED procedure code are cross-checks: if either disagrees with the order of the dates, the report flags it for review and the date order still decides.

This is how the two MMR series share their doses. The earlier dose fills the first series and the later one fills the second, with no false "extra dose" or "too early" flags. The [walkthrough](../walkthrough.md) shows this on a real fixture.

## Duplicate records

The same vaccination is often recorded twice, by two systems, sometimes with different dates. Where two records carry the same procedure code, greenbook keeps the earliest and lists the others as likely duplicates, so the dose is not counted twice.
