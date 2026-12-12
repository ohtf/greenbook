# Changelog

All notable changes to greenbook are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). The file is generated from commit messages by `git-cliff`; edit commit messages, not this file.

Changes to schedule content are also described in each schedule file's `change_summary` and in the [schedule changelog](https://ohtf.github.io/greenbook/green-book/how-the-schedule-has-changed/).

## [0.1.0] - 2026-12-12

### Added

- **sources**: Check nightly for updates to the published schedule ([aee78f1](https://github.com/ohtf/greenbook/commit/aee78f15236040b9776e270df80646e44f5f84b2))
- **products**: Version product maps by date and select them like schedules **[breaking]** ([e50f970](https://github.com/ohtf/greenbook/commit/e50f9705ed85413f4a08406d04d9d7b2d2efda0b))
- **schedule**: Birth-cohort conditions on series and doses ([40d6585](https://github.com/ohtf/greenbook/commit/40d658529375503c1ff838c00651cf84650ae777))
- **schedule**: Series accept a list of product classes and name their programme ([1e88ab5](https://github.com/ohtf/greenbook/commit/1e88ab5293e77cb708bfc8ab81950c5d1b318431))
- **cli**: Add shell completions ([ad72caa](https://github.com/ohtf/greenbook/commit/ad72caa4a9d024f058ce187d7f3c944e59b34f98))

### Dependencies

- **deps**: Bump actions/setup-node from 6.4.0 to 7.1.0 ([#8](https://github.com/ohtf/greenbook/issues/8)) ([6728063](https://github.com/ohtf/greenbook/commit/6728063d55f876dad3e83f4ad523e3ec0f7f9079))
- **deps**: Bump actions/setup-python from 6.2.0 to 7.1.0 ([#7](https://github.com/ohtf/greenbook/issues/7)) ([1eb7d38](https://github.com/ohtf/greenbook/commit/1eb7d38928da6c4157be3fe872e396960e13929b))
- **deps**: Bump actions/cache from 5.0.5 to 6.1.0 ([#6](https://github.com/ohtf/greenbook/issues/6)) ([0a6f65d](https://github.com/ohtf/greenbook/commit/0a6f65dedc7083871810e4fc64a231469f50f81f))
- **deps**: Bump the github-actions-minor-and-patch group with 4 updates ([#5](https://github.com/ohtf/greenbook/issues/5)) ([a79500e](https://github.com/ohtf/greenbook/commit/a79500eeb7c8a76585c3ce4db1f411a2861c45bc))
- **deps**: Bump zensical ([#4](https://github.com/ohtf/greenbook/issues/4)) ([e15552f](https://github.com/ohtf/greenbook/commit/e15552f92893989dd3417e31a429571fd7a3b1f3))

### Documentation

- **spec**: Decide that the one-year doses follow the Green Book (R2) ([7750cb6](https://github.com/ohtf/greenbook/commit/7750cb60449fad8d59551dc13d030999ff20bd8f))
- **release**: Record GitHub Releases as the only distribution for now ([ac2a209](https://github.com/ohtf/greenbook/commit/ac2a20973198ea51e224a7012bffd8b60852758d))
- **schedule**: Record the 2023 move of HPV to one dose ([12aaa16](https://github.com/ohtf/greenbook/commit/12aaa16f9ce8b0c0639f129eb51607219fcb392a))
- **spec**: Restructure the roadmap and add the nightly runbook ([cd36342](https://github.com/ohtf/greenbook/commit/cd3634271749a28033269ecd5577eecf29693c1e))
- Bring the documentation site and README up to date and plain ([743bec7](https://github.com/ohtf/greenbook/commit/743bec75eba65072f075166976e3ffc34aafa300))
- **spec**: Record two schedule-format decisions and set out the product-class options ([3de8d79](https://github.com/ohtf/greenbook/commit/3de8d79b8b3dcbb3f19c4ddd934bfdb3eb963897))
- Add the schedule changelog and record the gaps it revealed ([f952941](https://github.com/ohtf/greenbook/commit/f9529411bd8d2b225fd70d54c561ef0bacbcd7c8))
- **roadmap**: Mark HS-1 to HS-15 house-style audit items complete ([9218542](https://github.com/ohtf/greenbook/commit/921854229cce7c363f83e1201888b90b87161646))
- **agents**: Align AGENTS.md with house-style template; ship s/README.md ([12707f6](https://github.com/ohtf/greenbook/commit/12707f6982f1b8b878fe66b221b23e9c4eb385b6))
- De-AI prose and replace emdashes with hyphens ([959f147](https://github.com/ohtf/greenbook/commit/959f1476c84f8ce84b72a6e2627ed76b20a8a5e4))
- **ci**: Bump Zensical pin to 0.1.4 and add path filters to docs workflow ([74aad1f](https://github.com/ohtf/greenbook/commit/74aad1ff2990a63ab6ffd7c292591d98746648b9))
- **safety**: Add root SAFETY.md with medical-device applicability assessment ([4862d88](https://github.com/ohtf/greenbook/commit/4862d88834b9a936f4287c449a0e2d9ab4fcf6dc))
- **roadmap**: Add house-style audit (HS-1 to HS-19) ([e8daec1](https://github.com/ohtf/greenbook/commit/e8daec156ee13df7c4bf2da11c2cda900f4f2bed))
- **spec**: Resolve open historical-versioning questions ([d4ef05f](https://github.com/ohtf/greenbook/commit/d4ef05fdea97814039bf98a2ec747af8bdea6a28))

### Fixed

- **engine**: Count age at dose in whole months from the date of birth ([1fab40a](https://github.com/ohtf/greenbook/commit/1fab40aeaf729f3d4398fafc73d70278854f8329))
- **engine**: Report a dose dated before birth as a record error ([cd630b9](https://github.com/ohtf/greenbook/commit/cd630b94722964d52821c5a3588d205a30efb343))
- **cli**: Reset SIGPIPE so piped output ends quietly ([fced088](https://github.com/ohtf/greenbook/commit/fced088b85cebd71092f763be3661c4921d13943))

## [0.0.1] - Before generated releases

The proof of concept as it stood before releases were cut from commit messages. Version 0.0.1 was never tagged.

- A FHIR R4 bundle parser, TOML schedule and product map loaders, age arithmetic, and an engine that reports each series and an overall status.
- The `evaluate` command, with report, status and JSON output; `evaluate-auto`, which picks the schedule version in force when each dose fell due; `versions`; and shell completions.
- Conformance matched by product class rather than by shared antigens, kept separate from antigen coverage.
- The status model: up to date for age as the headline, a strict fully-vaccinated flag beside it, and doses outside the standard schedule labelled rather than called invalid.
- Series that share a product class evaluated as one programme, with doses allocated by date; dose numbers and procedure codes as cross-checks; duplicate records detected by shared procedure code.
- Peer Rust and JavaScript implementations kept in step by a shared conformance suite.
- Schedule versions from 2006, 2010, 2014 and 2026, and a UK SNOMED product map.
- A documentation site, an interactive demo and a presentation.
