# s/ scripts

One repeated process per script. Simple scripts `exec` the underlying tool and forward `"$@"`.

| Script | What it runs |
| --- | --- |
| `s/test` | Runs the Rust test suite, the JS conformance suite, and checks the demo assets are fresh. |
| `s/lint` | Checks Rust formatting and runs clippy with warnings as errors, as CI does. |
| `s/version++` | Cuts a release: checks, bumps the version, regenerates `CHANGELOG.md` and opens a `release/vX.Y.Z` pull request. See [AGENTS.md](../AGENTS.md#releases). |
| `s/check-release-version` | Checks that every version-bearing file and `CHANGELOG.md` agree with a release tag. Used by `s/version++` and the release workflows. |
| `s/docs` | Serves the Zensical docs site locally with live reload and opens a browser. |
| `s/product-codelists` | Regenerates the `.codelist` files the product maps name, with `sct`. `--check` writes nothing and exits 1 if any would change. Local only. |
| `s/check-snomed` | Checks every antigen code and product map generic product in `rules/` and the synthetic schedules against a SNOMED CT release with `sct` (each must be active and match its fully specified name), and runs `sct codelist validate` on every codelist. Local only; set `SCT_DB` to the newest release. |
| `s/check-schedule-sources` | Reports updates to the published schedule pages in `sources/watched-publications.toml` that have not been reviewed. Exits 1 when there are updates, 2 when a page cannot be read. The nightly agent runs it. |
| `s/check-docs-nav` | Fails when a page under `docs/` is neither in the `nav:` of `mkdocs.yml` nor in `exclude_docs:`, or either names a missing file. CI runs it. |
| `s/demo` | Serves the web demo (`docs/demo/`) on a local port and opens a browser. |
| `s/present` | Serves the reveal.js presentation (`docs/presentation/`) on a local port and opens a browser. |
| `s/up` | Builds the Zensical site and serves it via Docker Compose (nginx) at `http://localhost:8080/`. |
| `s/download-green-book.sh` | Downloads the historical Green Book source PDFs listed in `sources/green-book-schedule-sources.toml` into `pdf/`. |

## Setup

- Rust toolchain: [rustup](https://rustup.rs/). `cargo` and `rustc` follow the committed `rust-toolchain.toml`.
- Docs deps: `pip install -r requirements.txt`.
- Docker (only for `s/up`): install from <https://www.docker.com/>.
- Releases (only for `s/version++`): `cargo install cargo-edit git-cliff --locked`, plus `jq`, `node` and an authenticated [`gh`](https://cli.github.com).
