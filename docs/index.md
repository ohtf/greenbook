# greenbook

greenbook is the UK routine childhood immunisation schedule written as data, with every past version kept, and an engine that checks a child's FHIR vaccination record against it.

The schedule is chapter 11 of the [Green Book](https://www.gov.uk/government/publications/immunisation-schedule-the-green-book-chapter-11). UKHSA publishes it as a PDF, and there is no official machine-readable version. So every system that needs to know whether a child is up to date has its own copy of the rules, written by hand from the PDF. greenbook tries it the other way round: one copy of the schedule, as data, that every system could read.

It is a proof of concept. It is not used in care, and its output has not been clinically validated. [SAFETY.md](https://github.com/ohtf/greenbook/blob/main/SAFETY.md) sets out what that means and the known hazards.

[:octicons-arrow-right-24: What the Green Book is](green-book/what-it-is.md) ·
[:octicons-arrow-right-24: Why a computable version](green-book/why-computable.md) ·
[:octicons-arrow-right-24: Getting started](getting-started.md)

## See it run

Pick an example patient to see what the engine makes of them: whether they are up to date for their age, and how each series stands. This is a cut-down, read-only version of the [interactive demo](demo/index.html).

<div class="gb-mini" id="gb-mini-demo" data-demo-base="demo/">
  <div class="gb-mini__bar" role="group" aria-label="Example patients"></div>
  <div class="gb-mini__body">
    <div class="gb-mini__head"></div>
    <div class="gb-mini__series" aria-label="Conformance by series"></div>
  </div>
  <p class="gb-mini__foot"><a href="demo/index.html">Open the full interactive demo, where you can build your own patient or switch to the timeline view &rarr;</a></p>
</div>

<div class="grid cards" markdown>

-   :material-book-open-variant:{ .lg .middle } __The Green Book today__

    ---

    What the schedule is, how often it changes, and why "is this child
    fully vaccinated?" is harder to answer than it looks.

    [:octicons-arrow-right-24: Read on](green-book/what-it-is.md)

-   :material-sitemap:{ .lg .middle } __The concepts__

    ---

    Schedule, series and dose; product class and antigen; and the two ideas
    the engine depends on, conformance versus coverage and the status model.

    [:octicons-arrow-right-24: The domain model](concepts/domain-model.md)

-   :material-console:{ .lg .middle } __Getting started__

    ---

    Run the engine. The reference implementation is in Rust, with a
    JavaScript implementation alongside it, and both are checked against
    the same conformance suite.

    [:octicons-arrow-right-24: Run it](getting-started.md)

-   :material-flask:{ .lg .middle } __Try it live__

    ---

    The [interactive demo](demo/index.html) evaluates example patients, or
    one you build yourself. The [presentation](presentation/presentation.html)
    explains the project from the beginning.

    [:octicons-arrow-right-24: Walkthrough](walkthrough.md)

</div>

## Where this is going

If the computable schedule were the source of truth, the PDF, the GOV.UK pages and the rules inside clinical systems could all be generated from it, and they would agree with each other. Today each supplier works the rules out from the PDF separately, and nobody outside can check whether their versions agree.

greenbook holds the current schedule and some earlier versions in the same format. Each version is a dated file, and the engine checks each dose against the version that was in force when that dose fell due. The data is not complete yet: [how the schedule has changed](green-book/how-the-schedule-has-changed.md) lists every change since 2006 and says which ones greenbook has captured.
