# s/ scripts

One process per script. Each script `exec`s the underlying tool and forwards `"$@"`.

| Script | What it runs |
| --- | --- |
| `s/test` | Runs the Rust test suite, the JS conformance suite, and checks the demo assets are fresh. |
| `s/docs` | Serves the Zensical docs site locally with live reload and opens a browser. |
| `s/demo` | Serves the web demo (`docs/demo/`) on a local port and opens a browser. |
| `s/present` | Serves the reveal.js presentation (`docs/presentation/`) on a local port and opens a browser. |
| `s/up` | Builds the Zensical site and serves it via Docker Compose (nginx) at `http://localhost:8080/`. |
| `s/download-green-book.sh` | Downloads the historical Green Book source PDFs listed in `sources/green-book-schedule-sources.toml` into `pdf/`. |

## Setup

- Rust toolchain: [rustup](https://rustup.rs/). `cargo` and `rustc` follow the committed `rust-toolchain.toml`.
- Docs deps: `pip install -r requirements.txt`.
- Docker (only for `s/up`): install from <https://www.docker.com/>.
