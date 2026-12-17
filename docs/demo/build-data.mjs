#!/usr/bin/env node
/**
 * Build the demo's self-contained assets from the project's canonical data, so
 * the demo needs no network fetch at runtime and never drifts from the engine.
 *
 *   node docs/demo/build-data.mjs
 *
 * It reads:
 *   - rules/schedule-uk-2026-01-01.toml     (the schedule)
 *   - rules/product-map-uk-snomed-dm-2006-11-01.toml   (the product -> class/antigens map)
 *   - conformance/fixtures/*.json           (the FHIR demo patients = our presets)
 *
 * and writes two generated files (both git-ignored):
 *   - data.js     the schedule, product map, and parsed patient records
 *   - engine.js   a vendored copy of js/greenbook.js (so the static demo, served
 *                 from docs/ only, can load the engine without reaching outside)
 *
 * TOML is converted to JSON via Python's stdlib `tomllib` (zero npm deps), and
 * the FHIR bundles are parsed with the js/ engine's own parseFhirBundle - the
 * same parser the engine ships - so the demo and the implementation can't diverge.
 *
 * Re-run this whenever the schedule, product map, fixtures, or engine change.
 */

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, copyFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join, basename } from 'node:path';
import { createRequire } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '..', '..');
const require = createRequire(import.meta.url);
const gb = require('../../js/greenbook.js'); // the shared engine (incl. parseFhirBundle)

const SCHEDULE = join(repo, 'rules', 'schedule-uk-2026-01-01.toml');
const PRODUCTS = join(repo, 'rules', 'product-map-uk-snomed-dm-2006-11-01.toml');
const FIXTURES_DIR = join(repo, 'conformance', 'fixtures');
const ENGINE_SRC = join(repo, 'js', 'greenbook.js');

// Convert a TOML file to a JS object using Python's tomllib (dates -> strings).
function tomlToObject(path) {
  const py = 'import tomllib,json,sys; print(json.dumps(tomllib.load(open(sys.argv[1],"rb")), default=str))';
  const out = execFileSync('python3', ['-c', py, path], { encoding: 'utf8' });
  return JSON.parse(out);
}

// Friendly labels for the preset list (fall back to a title-cased filename).
const LABELS = {
  'six-month-fully-vaccinated': 'On-schedule 6-month-old',
  'behind-for-age-toddler': 'Behind-for-age toddler',
  'out-of-schedule-doses': 'Doses outside the schedule',
  'unmatched-doses': 'Unknown & superseded products',
  'mmr-both-doses': 'Both MMR doses',
  'duplicate-echo': 'Duplicate "echo" dose',
  'dose-number-mismatch': 'Mis-keyed dose number',
  'dose-dated-before-birth': 'Dose dated before birth',
  'one-year-doses-before-first-birthday': 'One-year doses five days early',
  'current-schedule-18-month-old': 'On-schedule 18-month-old',
  'mmrv-transition-born-late-2024': 'MMR then MMRV, born late 2024',
};

// Presets are the conformance cases evaluated against the demo's schedule, each
// at its case's own evaluation date, so the demo shows exactly what the
// conformance suite checks. Cases that use synthetic test rules
// (conformance/rules/) are left out.
function buildFixtures() {
  const cases = JSON.parse(readFileSync(join(repo, 'conformance', 'cases.json'), 'utf8'));
  return cases
    .filter((c) => join(repo, c.schedule) === SCHEDULE)
    .sort((a, b) => a.fixture.localeCompare(b.fixture))
    .map((c) => {
      const id = basename(c.fixture, '.json');
      const bundle = JSON.parse(readFileSync(join(FIXTURES_DIR, c.fixture), 'utf8'));
      return {
        id,
        label: LABELS[id] || id.replace(/-/g, ' ').replace(/\b\w/g, (ch) => ch.toUpperCase()),
        description: bundle.comment || null,
        evaluatedAt: c.evaluated_at,
        record: gb.parseFhirBundle(bundle),
      };
    });
}

const schedule = tomlToObject(SCHEDULE);
const fixtures = buildFixtures();

// The product map, with each entry's codelist attached so the demo matches codes
// exactly as the engines do. Each entry also gets an example code for the
// custom patient builder: a code the presets already use, so the example is a
// product in current use, or else the actual product (a member named with its
// manufacturer) with the shortest name, which picks a product over its packs.
const products = gb.attachCodelists(tomlToObject(PRODUCTS), (p) => readFileSync(join(dirname(PRODUCTS), p), 'utf8'));
const presetCodes = new Set(fixtures.flatMap((f) => f.record.immunisations.map((i) => i.vaccine_code)));
for (const p of products.product) {
  const named = p.members.filter((m) => m.term.endsWith(')')).sort((a, b) => a.term.length - b.term.length || a.code.localeCompare(b.code));
  const example = named.find((m) => presetCodes.has(m.code)) || p.members.find((m) => presetCodes.has(m.code)) || named[0] || p.members[0];
  p.code = example.code;
  p.display = example.term;
}


const payload = { schedule, products, fixtures };

// A few asserts so a broken parse fails loudly rather than shipping bad data.
if (!schedule.series?.length) throw new Error('no series parsed from schedule');
if (!products.product?.length) throw new Error('no products parsed');
if (!fixtures.length) throw new Error('no fixtures found');

const banner = `// Generated by docs/demo/build-data.mjs - do not edit by hand.
// Source of truth: rules/schedule-uk-2026-01-01.toml, rules/product-map-uk-snomed-dm-2006-11-01.toml, conformance/fixtures/*.json
// Re-run: node docs/demo/build-data.mjs
`;
const out = `${banner}window.GREENBOOK = ${JSON.stringify(payload, null, 2)};\n`;
writeFileSync(join(here, 'data.js'), out);

// Vendor the engine into the demo so the static site (served from docs/ only)
// can load it. The single source remains js/greenbook.js.
copyFileSync(ENGINE_SRC, join(here, 'engine.js'));

console.log(
  `Wrote data.js (${schedule.series.length} series, ${schedule.antigen.length} antigens, ` +
  `${products.product.length} products, ${fixtures.length} presets) and vendored engine.js.`
);
