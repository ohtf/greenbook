# What the Green Book is

The Green Book, [*Immunisation against infectious disease*](https://www.gov.uk/government/publications/immunisation-schedule-the-green-book-chapter-11), is UKHSA's guidance on vaccines and vaccination in the UK. Chapter 11 holds the routine immunisation schedule: which vaccines a child should have, and at what ages.

UKHSA publishes it on GOV.UK as PDF files. That suits a clinician reading it. It does not suit software, which has to answer the same question for thousands of children and get it right every time.

## Digital paper

There is no official machine-readable version of the schedule. The PDF is the source of truth, so every system that needs the schedule has its rules written by hand from the PDF. That includes GP systems, child health information systems and school immunisation services:

```
Word document  →  PDF on GOV.UK  →  rules written in code, separately, in each supplier's system
```

Each of those translations can contain mistakes, and each is updated on its own timetable when the schedule changes. There is no shared original to check them against, so two systems can disagree about the same child and nobody need notice. We call this digital paper: a document that looks structured but gives a machine nothing it can rely on.

## "Is this child fully vaccinated?"

This is the question the schedule exists to answer, and it is harder than it looks. To answer it you need to know:

1. Which version of the schedule applied to the child when each of their doses fell due.
2. What the child actually received, which is often recorded in more than one system.
3. Whether what they received meets the schedule that applied to them.

"Fully vaccinated" can also mean two different things; see [the status model](../concepts/status-model.md). A 6-month-old who has had every dose so far has not had MMR, because MMR is not due until their first birthday. Calling them "not fully vaccinated" is true, and it is misleading. greenbook's headline answer is whether the child is up to date for their age.

[:octicons-arrow-right-24: Why a computable version is necessary](why-computable.md)
