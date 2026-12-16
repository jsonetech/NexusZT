// Regenerates the Paged Media document goldens from the Atelier Angular source.
//
// This is a development oracle, not part of the Rust test run: it extracts the
// pure method bodies out of `design-system-resources.ts` with string slicing and
// evaluates them in Node, so the goldens are produced by the real TypeScript
// templates without needing the Angular app, `node_modules`, or a browser.
//
// It writes the three full-document goldens (editorial, interactive, pattern)
// plus one pattern-markup golden per named pattern and the generic diagram
// fallback (P1-8b).
//
// Usage, from the repository root:
//   node crates/atelier-core/tests/fixtures/system-doc/oracle.mjs
//
// Requires Node 18+ and the `tmp/Atelier-Digital` migration oracle checkout.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const fixtureDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(fixtureDir, '../../../../..');
const tsPath = path.join(
  repoRoot,
  'tmp/Atelier-Digital/src/app/services/design-system-resources.ts',
);
const productsPath = path.join(fixtureDir, '../atelier-angular/products.json');

const src = fs.readFileSync(tsPath, 'utf8');

function extractMethod(name) {
  const marker = `  ${name}(`;
  const privateMarker = `  private ${name}(`;
  let start = src.indexOf(privateMarker);
  if (start < 0) start = src.indexOf(marker);
  if (start < 0) throw new Error(`method not found: ${name}`);
  const brace = src.indexOf('{', start);
  const end = src.indexOf('\r\n  }\r\n', brace);
  if (end < 0) throw new Error(`method end not found: ${name}`);
  return src.slice(brace + 1, end);
}

const names = [
  'buildSystemDocHtml',
  'buildEditorialDocBody',
  'buildInteractiveModeBody',
  'buildPatternModeBody',
  'buildPatternMarkup',
  'buildGenericDiagramPattern',
  'sanitizeSnippetHtml',
  'esc',
];

const bodies = Object.fromEntries(names.map((n) => [n, extractMethod(n)]));

const service = {
  esc: new Function('str', bodies.esc),
  sanitizeSnippetHtml: new Function('html', bodies.sanitizeSnippetHtml),
  buildGenericDiagramPattern: new Function('patternId', 'input', bodies.buildGenericDiagramPattern),
  buildPatternMarkup: new Function('patternId', 'input', bodies.buildPatternMarkup),
  buildEditorialDocBody: new Function('input', 'patternMarkup', 'snippetHtml', bodies.buildEditorialDocBody),
  buildInteractiveModeBody: new Function('input', 'snippetHtml', 'patternMarkup', bodies.buildInteractiveModeBody),
  buildPatternModeBody: new Function('input', 'patternMarkup', bodies.buildPatternModeBody),
  buildSystemDocHtml: new Function('input', bodies.buildSystemDocHtml),
};

const input = JSON.parse(fs.readFileSync(path.join(fixtureDir, 'input.json'), 'utf8'));
const products = JSON.parse(fs.readFileSync(productsPath, 'utf8'));
input.product = products.INFOPRODUCT_CATALOG[0];

const variants = {
  editorial: { subMode: 'editorial-doc', paper: 'A4' },
  interactive: { subMode: 'interactive-css', paper: 'Letter' },
  pattern: { subMode: 'pattern-showcase', paper: 'landscape' },
};

for (const [name, overrides] of Object.entries(variants)) {
  const html = service.buildSystemDocHtml({ ...input, ...overrides });
  fs.writeFileSync(path.join(fixtureDir, `${name}.html`), html);
  console.log(`${name}: ${html.length} chars`);
}

// Pattern markup goldens: every named pattern plus the generic fallback.
const patternIds = [
  'split',
  'mondrian',
  'golden-grid',
  'isometric',
  'comic-panels',
  'print-marks',
  'talmudic',
  'telemetry',
  'tokamak',
  'chessboard',
  'ticker-tape',
  'vertical-cjk',
  'spectrum-band',
  'metaballs',
  'peirce',
  'radial-yantra',
];
for (const id of patternIds) {
  const markup = service.buildPatternMarkup(id, input);
  fs.writeFileSync(path.join(fixtureDir, `pattern-${id}.html`), markup);
  console.log(`pattern-${id}: ${markup.length} chars`);
}
const generic = service.buildPatternMarkup('constellation-generic', input);
fs.writeFileSync(path.join(fixtureDir, 'pattern-generic.html'), generic);
console.log(`pattern-generic: ${generic.length} chars`);

// Sanitizer goldens, including JavaScript-specific whitespace and case folding.
const samples = [
  '<div class="ok">hola</div>',
  '<script>alert(1)</script><p>keep</p>',
  '<SCRIPT type="text/javascript">x</SCRIPT><p>keep</p>',
  '<script>unterminated <p>keep',
  '<script>a<script>b</script>tail',
  '<div onclick="alert(1)">x</div>',
  "<div ONCLICK='alert(1)' data-x=\"1\">x</div>",
  '<div onmouseover=alert(1)>x</div>',
  '<div onclick="unterminated>x</div>',
  '<div data-onclick="keep">x</div>',
  '<div title=" onclick=\'gone\' keep">x</div>',
  '<div\tonkeyup = "a b" >x</div>',
  '<div onx=>x</div>',
  '<p>one</p >\n<script src="x"></script>\n<p>two</p>',
  '<img src=x onerror=alert(1)//>',
  '<a href="#onclick=x">y</a>',
  '<div on\u00adclick="x">y</div>',
  '<div\u00a0onclick="x">y</div>',
  '<div\uFEFFonclick="x">y</div>',
  '<div\fonclick="x">y</div>',
  '<div\u2028onclick="x">y</div>',
  '<div on\u017F="x">y</div>',
  '<div on\u212A="x">y</div>',
  '<div onclick="a\nb">x</div>',
  "<div onclick='a b' data-y=\"1\">x</div>",
];
const sanitizerGoldens = samples.map((sample) => ({
  input: sample,
  expected: service.sanitizeSnippetHtml(sample),
}));
fs.writeFileSync(
  path.join(fixtureDir, 'sanitizer-goldens.json'),
  `${JSON.stringify(sanitizerGoldens, null, 2)}\n`,
);
console.log(`sanitizer cases: ${sanitizerGoldens.length}`);
