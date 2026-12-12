# Conformance and coverage

greenbook answers two different clinical questions, and each needs its own matching rule. Using shared antigens to answer both was the original bug.

<div class="grid" markdown>

!!! note "Conformance"
    *"Did the child have the doses the Green Book names, at the right ages?"*

    - A dose counts towards a series that accepts its product class
    - Answered for each series

!!! info "Coverage"
    *"Which diseases is the child protected against?"*

    - Worked out from the antigens of every product the child received
    - Answered for each antigen

</div>

## The 6-in-1 problem

A 6-in-1 dose protects against Hib, tetanus, diphtheria and polio. Those antigens turn up again in later boosters: Hib in the Hib/MenC booster at one year, and tetanus, diphtheria and polio in the Td/IPV teenage booster. So what should happen to a child's 6-in-1 doses when the engine checks those boosters?

=== "Match by antigen (wrong)"

    The 6-in-1 dose shares antigens with the Hib/MenC and Td/IPV boosters, so it is pulled into those series and flagged as given too early.

    That makes no clinical sense. It was a primary dose, not a booster given at the wrong time, so the problem the engine reports does not exist.

=== "Match by product class (right)"

    A 6-in-1 dose is class `6-in-1`, and only the 6-in-1 series accepts that class. The Hib/MenC and Td/IPV boosters accept other classes, so the dose never counts towards them.

    The child is still protected against Hib. That is the coverage question, and it is answered separately.

## Two questions, two answers

For a child who has finished the 6-in-1 primary course but is not yet old enough for the boosters:

- Hib coverage: yes. The child has had a vaccine that contains Hib.
- Hib/MenC booster conformance: not yet. No `Hib/MenC` dose is recorded.

Both answers are right. They answer different questions, and a tool that gives only one of them cannot show this.

## One dose, two requirements

Some products meet two requirements at once. From 1 January 2026 the routine schedule gives MMRV, which protects against varicella (chickenpox) as well as measles, mumps and rubella. The Green Book counts an MMRV dose towards the MMR doses, and it is also a dose of varicella vaccine.

So a series can accept more than one product class, and one dose counts once in each programme that accepts it. When the 2026 schedule is captured, its MMR series and its varicella series will each accept MMRV. A child who has MMR at one year and MMRV at 18 months then has both MMR doses and one of two varicella doses.

??? quote "From the project's ubiquitous-language dialogue"
    **Dev:** "A child got one Infanrix Hexa dose. That product covers Hib, so does it count toward the Hib/MenC booster series?"

    **Clinical informaticist:** "No. For conformance we match by product class, not antigen. Infanrix Hexa is class `6-in-1`, so it only counts toward the `6in1-primary` series. The Hib/MenC booster accepts class `Hib/MenC`, so only a Menitorix dose conforms there."

    **Dev:** "But the child is protected against Hib after that dose?"

    **Clinical informaticist:** "Yes, and that's coverage, a separate question answered over antigens. Hib coverage is satisfied; Hib/MenC booster conformance is not. Two questions, two answers."

The full decision record, including the 2026 amendment for series that accept several classes, is in [`spec/conformance-vs-coverage.md`](https://github.com/ohtf/greenbook/blob/main/spec/conformance-vs-coverage.md).
