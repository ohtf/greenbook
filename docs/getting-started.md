# Getting started

greenbook has two implementations of the same [specification](https://github.com/ohtf/greenbook/tree/main/spec). The reference implementation is in Rust and has a command-line tool. The JavaScript implementation is a single file with no dependencies, and it runs the [demo](demo/index.html). A shared [conformance suite](https://github.com/ohtf/greenbook/tree/main/conformance) checks that both give the same answers.

There are no published releases yet, so run it from a clone:

```sh
git clone https://github.com/ohtf/greenbook.git
cd greenbook
```

Run every command below from the root of the repository, so that the data paths (`rules/…`, `conformance/…`) resolve.

## Evaluate a patient

=== ":material-language-rust: Rust"

    With a [Rust toolchain](https://rustup.rs) installed:

    ```sh
    cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
      evaluate \
      rules/schedule-uk-2026-01-01.toml \
      rules/product-map-uk-snomed-dm-2006-11-01.toml \
      conformance/fixtures/six-month-fully-vaccinated.json \
      --evaluated-at 2026-04-29
    ```

    `evaluate <schedule> <product-map> <bundle>` checks a record against one schedule file. `--evaluated-at YYYY-MM-DD` sets the date of the check and defaults to today. `--format report|json|status` chooses the output; the default `report` shows every series.

    To check a record against the schedule versions that applied to that child, use `evaluate-auto <rules-dir> <bundle>`. It takes each expected dose from the schedule version in force when that dose fell due, and uses the product map version in force on the date of the check. `--product-map <file>` overrides the product map.

    List the schedule and product map versions:

    ```sh
    cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
      versions rules --country UK
    ```

    Check a child born in 2006 against the schedules that applied to them:

    ```sh
    cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
      evaluate-auto \
      rules \
      conformance/fixtures/historical-pediacel-2006.json \
      --evaluated-at 2007-01-15 \
      --verbose
    ```

    `evaluate-auto` stops with an error if any of the child's doses fell due in a period no schedule file covers. At present those periods are before November 2006, 7 May 2013 to 31 August 2014, and 1 January 2020 to 31 August 2023, so on today's date it can evaluate children born from about August 2014 to August 2016, or from August 2023, and few others; see [how the schedule has changed](green-book/how-the-schedule-has-changed.md).

=== ":material-language-javascript: JavaScript"

    With [Node](https://nodejs.org), plus `python3` to read the TOML sources, as the demo build does. `greenbook.js` is a single UMD file with no runtime dependencies:

    ```js
    import gb from './js/greenbook.js';     // or: const gb = require('./js/greenbook.js')

    const record = gb.parseFhirBundle(fhirBundleJsonString);   // -> { dob, gender, immunisations[] }
    const status = gb.evaluate(record, schedule, productMap, '2026-04-29');

    console.log(status.status);             // "up_to_date_for_age"
    ```

    `schedule` and `productMap` are the parsed TOML sources, as objects. The result has the same shape as the reference engine's, plus a `by_antigen` coverage view that only the JavaScript engine produces. The quickest way to see it working is the [interactive demo](demo/index.html), which runs this same file in the browser.

## The headline answer, green or red

Most of the time you want the one-line answer, not the JSON. `--format status` prints only the headline, as one coloured line: green for up to date, red for not.

=== ":material-language-rust: Rust"

    ```sh
    cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
      evaluate \
      rules/schedule-uk-2026-01-01.toml \
      rules/product-map-uk-snomed-dm-2006-11-01.toml \
      conformance/fixtures/six-month-fully-vaccinated.json \
      --evaluated-at 2026-04-29 \
      --format status
    ```

    <div class="result" markdown>
    <span style="color:#2e7d32;font-weight:700">Up to date for age</span>
    </div>

    For a child who has missed doses that are due, the line is red:

    ```sh
    # … conformance/fixtures/behind-for-age-toddler.json … --format status
    ```

    <div class="result" markdown>
    <span style="color:#c62828;font-weight:700">Not up to date for age</span>
    </div>

=== ":material-language-javascript: JavaScript / jq"

    To pull out one field yourself, ask for `--format json` and pipe it through [`jq`](https://jqlang.github.io/jq/):

    ```sh
    cargo run --manifest-path rust/Cargo.toml --quiet --bin greenbook -- \
      evaluate \
      rules/schedule-uk-2026-01-01.toml \
      rules/product-map-uk-snomed-dm-2006-11-01.toml \
      conformance/fixtures/six-month-fully-vaccinated.json \
      --evaluated-at 2026-04-29 \
      --format json | jq -r '.status'
    ```

    ```
    up_to_date_for_age
    ```

    The JavaScript engine returns the same field as `status.status`.

!!! note "Colour only in a terminal"
    `--format status` prints colour only when the output is a terminal and `NO_COLOR` is not set. Piped into a file or another command, it gives plain text (`Up to date for age`).

The [walkthrough](walkthrough.md) goes further: which series a record meets, which diseases it covers, and how the engine handles untidy records, using the bundled conformance fixtures.
