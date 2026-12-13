/**
 * Design-system lint (docs/design/DESIGN_SYSTEM.md, "Keeping it consistent").
 *
 * Checks the web UI's stylesheets, page <style> blocks, inline styles and TypeScript for:
 *  1. Chromatic color literals (#hex, rgb(), hsl() that aren't a grey) outside tokens.css. Greys,
 *     white and black are allowed: they are neutral overlays, shadows and output black. A color
 *     that means something (live, staged, brand, success, a section...) must come from a token.
 *  2. var(--name) uses with no definition anywhere, which silently fall back to nothing.
 *  3. Old alias names that were removed (--bg-darker, --text-main, --accent-cyan...), so they
 *     don't creep back in.
 *  4. The plugin theme's first-paint colors (plugins/_shared/theme.css) drifting from tokens.css.
 *
 * Plugins other than plugins/_shared are dev copies of Craterbrain/opensanctuary-plugins at the
 * commit in packaging/plugins.ref (CI fails if they differ), so they are fixed in that repo, not
 * here, and this lint only reads them for the variables they define.
 *
 * Run: bun run scripts/design_lint.ts   (tests/design_system.test.ts runs it with `bun test`).
 * Out of scope on purpose: the audience output (live.html) and slide/canvas content, which show
 * the user's own colors. A line that must keep a literal can end with the comment
 * `design-lint: allow` and a reason.
 */
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';

export interface Finding {
  file: string;
  line: number;
  rule: 'literal-color' | 'undefined-var' | 'legacy-var' | 'theme-mirror';
  message: string;
}

/** Pages and stylesheets whose colors must come from tokens. */
const STYLED_FILES = ['style.css', 'components.css', 'index.html', 'remote.html', 'stage.html', 'pairing.html'];
/** Where tokens are defined (literals allowed). */
const TOKEN_FILE = 'tokens.css';
const PLUGIN_THEME = 'plugins/_shared/theme.css';

/** Removed alias names. Each maps to its replacement, for the message. */
export const LEGACY_VARS: Record<string, string> = {
  '--bg-darkest': '--os-bg-void', '--bg-menubar': '--os-bg-void', '--bg-darker': '--os-bg-studio',
  '--bg-dark': '--os-bg-panel', '--bg-ribbon': '--os-bg-ribbon', '--bg-surface': '--os-bg-studio',
  '--bg-base': '--os-bg-void', '--bg-card': '--os-bg-panel', '--bg-card-hover': '--os-bg-elevated',
  '--text-main': '--os-text-primary', '--text-dim': '--os-text-secondary', '--text-muted': '--os-text-secondary',
  '--text-italic': '--os-text-secondary', '--accent-orange': '--os-brand-primary', '--accent-amber': '--os-brand-amber',
  '--accent-cyan': '--os-lang-secondary or --os-info-text', '--accent': '--os-brand-primary',
  '--border-color': '--os-border', '--border-subtle': '--os-border-subtle', '--border-highlight': '--os-border-strong',
  '--os-accent': '--os-brand-primary', '--os-bg-surface': '--os-bg-studio', '--os-bg-base': '--os-bg-void',
  '--os-bg-card': '--os-bg-panel', '--os-status-live': '--os-live', '--os-status-staged': '--os-staged',
  '--live-green': '--os-live (live is red)', '--live-green-glow': '--os-live', '--stage-amber': '--os-staged',
  '--stage-amber-glow': '--os-staged', '--blackout-red': '--os-live', '--clear-orange': '--os-warning-text',
  '--logo-amber': '--os-brand-primary',
};

const HEX = /#([0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})\b/g;
const FUNC = /\b(rgba?|hsla?)\(\s*([^)]*)\)/g;

function isGreyHex(hex: string): boolean {
  let h = hex.slice(1);
  if (h.length === 3 || h.length === 4) h = h.slice(0, 3).split('').map((c) => c + c).join('');
  const r = h.slice(0, 2).toLowerCase(), g = h.slice(2, 4).toLowerCase(), b = h.slice(4, 6).toLowerCase();
  return r === g && g === b;
}

function isGreyFunc(name: string, args: string): boolean {
  if (args.includes('var(')) return true; // rgba(var(--x-rgb), a): the color is a token
  const parts = args.split(/[\s,/]+/).filter(Boolean);
  if (name.startsWith('hsl')) {
    const sat = parseFloat(parts[1] ?? '0');
    return sat === 0;
  }
  const [r, g, b] = parts;
  return r !== undefined && r === g && g === b;
}

/** Chromatic color literals in one line of CSS (comments stripped by the caller). */
export function chromaticLiterals(line: string): string[] {
  const out: string[] = [];
  for (const m of line.matchAll(HEX)) {
    // `#id` selectors and `&#...` entities are not colors.
    const before = line.slice(0, m.index);
    if (/[\w-]$/.test(before) || /&$/.test(before)) continue;
    if (!/[:\s,(]$/.test(before)) continue;
    if (!isGreyHex(m[0])) out.push(m[0]);
  }
  for (const m of line.matchAll(FUNC)) {
    if (!isGreyFunc(m[1]!, m[2]!)) out.push(m[0]);
  }
  return out;
}

/** CSS text with comments blanked out (newlines kept so line numbers stay right). */
function stripComments(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, (c) => c.replace(/[^\n]/g, ' '));
}

/** The CSS inside an HTML file: <style> blocks and style="..." attributes, at their line numbers. */
function cssOfHtml(html: string): string {
  const keep = html.split('').map((c) => (c === '\n' ? '\n' : ' '));
  const put = (start: number, text: string) => { for (let i = 0; i < text.length; i++) if (text[i] !== '\n') keep[start + i] = text[i]!; };
  for (const m of html.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)) put(m.index! + m[0].indexOf(m[1]!), m[1]!);
  for (const m of html.matchAll(/\sstyle="([^"]*)"/g)) put(m.index! + m[0].indexOf(m[1]!), ' ' + m[1]! + ';');
  return keep.join('');
}

function walk(dir: string, exts: string[], out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    if (name === 'node_modules' || name === 'dist' || name.startsWith('.')) continue;
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p, exts, out);
    else if (exts.some((e) => name.endsWith(e))) out.push(p);
  }
  return out;
}

function lineOf(text: string, index: number): number {
  let n = 1;
  for (let i = 0; i < index; i++) if (text.charCodeAt(i) === 10) n++;
  return n;
}

/** Custom properties a stylesheet, page or script defines. */
function definitions(text: string, isTs: boolean): Set<string> {
  const defs = new Set<string>();
  const declRe = isTs
    ? /(?:setProperty\(\s*['"`](--[\w-]+)|['"`{;\s](--[\w-]+)\s*:)/g
    : /(--[\w-]+)\s*:/g;
  for (const m of text.matchAll(declRe)) defs.add((m[1] ?? m[2])!);
  return defs;
}

function uses(text: string): { name: string; index: number }[] {
  return [...text.matchAll(/var\(\s*(--[\w-]+)/g)].map((m) => ({ name: m[1]!, index: m.index! }));
}

/** The resolved :root value of each token in tokens.css (first, default-density block only). */
export function tokenValues(tokensCss: string): Map<string, string> {
  const root = stripComments(tokensCss).match(/:root\s*\{([\s\S]*?)\n\}/)?.[1] ?? '';
  const raw = new Map<string, string>();
  for (const m of root.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)) if (!raw.has(m[1]!)) raw.set(m[1]!, m[2]!.trim());
  const resolve = (v: string, depth = 0): string =>
    depth > 8 ? v : v.replace(/var\((--[\w-]+)\)/g, (_, n: string) => resolve(raw.get(n) ?? `var(${n})`, depth + 1));
  const out = new Map<string, string>();
  for (const [k, v] of raw) out.set(k, resolve(v));
  return out;
}

const norm = (v: string) => v.toLowerCase().replace(/\s+/g, '').replace(/,/g, ', ');

export function lintDesign(webDir: string): Finding[] {
  const findings: Finding[] = [];
  const rel = (p: string) => relative(webDir, p);

  // 1. Literal colors.
  for (const name of STYLED_FILES) {
    const path = join(webDir, name);
    const text = readFileSync(path, 'utf8');
    const css = stripComments(name.endsWith('.html') ? cssOfHtml(text) : text);
    const rawLines = text.split('\n');
    css.split('\n').forEach((line, i) => {
      if (rawLines[i]?.includes('design-lint: allow')) return;
      for (const lit of chromaticLiterals(line)) {
        findings.push({ file: name, line: i + 1, rule: 'literal-color', message: `${lit} is a hardcoded color: use a token from tokens.css` });
      }
    });
  }

  // 2 + 3. Undefined and legacy variables.
  const cssFiles = walk(webDir, ['.css', '.html']).filter((p) => !rel(p).startsWith('tests'));
  // Mirrored plugins (see the header) are read for definitions but not checked.
  const mirrored = (p: string) => rel(p).startsWith('plugins/') && !rel(p).startsWith('plugins/_shared/');
  const tsFiles = walk(join(webDir, 'src'), ['.ts']);
  const pluginJs = walk(join(webDir, 'plugins'), ['.js']);
  const defined = new Set<string>();
  for (const p of cssFiles) for (const d of definitions(readFileSync(p, 'utf8'), false)) defined.add(d);
  for (const p of [...tsFiles, ...pluginJs]) for (const d of definitions(readFileSync(p, 'utf8'), true)) defined.add(d);

  for (const p of [...cssFiles, ...tsFiles, ...pluginJs].filter((f) => !mirrored(f))) {
    const text = readFileSync(p, 'utf8');
    const lines = text.split('\n');
    for (const u of uses(text)) {
      const line = lineOf(text, u.index);
      const src = (lines[line - 1] ?? '').trim();
      if (src.startsWith('*') || src.startsWith('//') || src.startsWith('/*')) continue; // a comment
      if (LEGACY_VARS[u.name]) {
        findings.push({ file: rel(p), line, rule: 'legacy-var', message: `${u.name} was removed: use ${LEGACY_VARS[u.name]}` });
      } else if (!defined.has(u.name)) {
        findings.push({ file: rel(p), line, rule: 'undefined-var', message: `${u.name} is not defined anywhere` });
      }
    }
    if (rel(p) !== TOKEN_FILE) {
      for (const d of definitions(text, p.endsWith('.ts') || p.endsWith('.js'))) {
        if (LEGACY_VARS[d]) {
          const idx = text.indexOf(d);
          findings.push({ file: rel(p), line: lineOf(text, idx), rule: 'legacy-var', message: `${d} was removed: use ${LEGACY_VARS[d]}` });
        }
      }
    }
  }

  // 4. Plugin theme first-paint colors match tokens.css.
  const tokens = tokenValues(readFileSync(join(webDir, TOKEN_FILE), 'utf8'));
  const theme = readFileSync(join(webDir, PLUGIN_THEME), 'utf8');
  const themeRoot = theme.match(/:root\s*\{([\s\S]*?)\n\}/)?.[1] ?? '';
  for (const m of themeRoot.matchAll(/(--os-[\w-]+)\s*:\s*([^;]+);/g)) {
    const [name, value] = [m[1]!, m[2]!.trim()];
    const isColor = /#|rgb|hsl/.test(value) || /-rgb$/.test(name);
    const want = tokens.get(name);
    if (!isColor || want === undefined) continue;
    if (norm(want) !== norm(value)) {
      findings.push({
        file: PLUGIN_THEME, line: lineOf(theme, theme.indexOf(m[0])), rule: 'theme-mirror',
        message: `${name} is ${value} here but ${want} in tokens.css`,
      });
    }
  }

  return findings;
}

if (import.meta.main) {
  const findings = lintDesign(join(import.meta.dir, '..'));
  for (const f of findings) console.log(`${f.file}:${f.line}  [${f.rule}]  ${f.message}`);
  console.log(findings.length ? `\n${findings.length} design-system problem(s).` : 'Design system lint: clean.');
  process.exit(findings.length ? 1 : 0);
}
