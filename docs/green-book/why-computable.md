# Why a computable version is necessary

A clinician can read the PDF. The hard part is checking one particular child's record against it, and doing that correctly for every child, every time. That needs software, and the software needs the schedule as data.

## The schedule keeps changing

The routine childhood schedule has changed many times:

| Year | Change |
| --- | --- |
| 1992 | Hib vaccine introduced |
| 1999 | MenC vaccine introduced |
| 2006 | Pneumococcal vaccine introduced |
| 2008 | HPV vaccine offered to girls |
| 2013 | Rotavirus vaccine introduced; a teenage MenC booster replaces the MenC dose at four months |
| 2015 | MenB vaccine for babies; MenACWY replaces the teenage MenC booster |
| 2017 | The 6-in-1 vaccine, which adds hepatitis B, replaces the 5-in-1 |
| 2019 | HPV vaccine offered to boys |
| 2020 | Pneumococcal vaccine reduced from three doses to two |
| 2025 | Hib/MenC at one year withdrawn; the second MenB dose moves to 12 weeks and the first pneumococcal dose to 16 weeks |
| 2026 | A new appointment at 18 months; MMRV replaces MMR |

[How the schedule has changed](how-the-schedule-has-changed.md) describes each change since 2006 in more detail, with the document that announced it.

A child born in 1998 was offered a different set of vaccines from a child born in 2010 or 2020. Several of the changes also apply by date of birth rather than by date: the 6-in-1 was for babies born on or after 1 August 2017, and the 18-month appointment is for children born on or after 1 July 2024. A system that applies today's schedule to every child will report the wrong doses as missing.

## It happens in practice

SystmOne Online's patient view of childhood vaccinations has been seen laying the current routine schedule over a patient's whole history, with due dates for vaccines that were not part of the schedule for that child's birth cohort. A fixed table of today's schedule is much easier to build than a check against the schedule in force at each date, so the shortcut is understandable. It is the mistake greenbook is built to avoid.

For a real child on a real date, the questions are: which schedule version applied when each dose fell due, which products were in use then, which doses were due by the date of the check, and whether the record meets the schedule that applied.

## Every version has a date

The schedule is a series of versions, each with the date it took effect. Checking the record of a child born in 2003 needs the schedule as it stood in 2003 and in the years after, not the schedule as it stands today.

greenbook keeps one file per schedule version, named by the date it took effect. The `evaluate-auto` command builds a schedule for one child by taking each expected dose from the version in force when that dose fell due. Product maps, which say what each vaccine product is, are versioned the same way. Thirteen schedule versions are in `rules/` so far, and more are being added from past editions of the Green Book.

## Turning the pipeline round

Today the schedule travels one way: a Word document becomes a PDF, and the PDF becomes code in each supplier's system. If the computable schedule came first, everything else could be generated from it:

```
Experts write the computable schedule
        │
        ├──→  the published PDF and the table by age   (generated)
        ├──→  GOV.UK and other websites                (generated)
        └──→  the rules in every clinical system       (all reading the same data)
```

Immunisation experts would write schedule changes directly in the computable format. The PDF, the websites and the clinical systems would all read the same data, so two systems that disagreed about a child would point to a bug that could be found and fixed.

That is the long-term aim. The [domain model](../concepts/domain-model.md) describes how the schedule is structured, and [getting started](../getting-started.md) shows the engine working on real examples.
