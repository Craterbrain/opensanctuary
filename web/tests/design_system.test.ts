// The design-system lint (scripts/design_lint.ts): no hardcoded colors outside tokens.css, no
// var() that points at nothing, none of the removed alias names, and the plugin theme's
// first-paint colors in step with tokens.css. See docs/design/DESIGN_SYSTEM.md.
import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromaticLiterals, lintDesign, tokenValues } from '../scripts/design_lint.ts';

const WEB = join(import.meta.dir, '..');

describe('design system lint', () => {
  test('the web UI passes', () => {
    const findings = lintDesign(WEB).map((f) => `${f.file}:${f.line} [${f.rule}] ${f.message}`);
    expect(findings).toEqual([]);
  });

  test('flags chromatic literals and lets greys, ids and token tints through', () => {
    expect(chromaticLiterals('color: #FF5722;')).toEqual(['#FF5722']);
    expect(chromaticLiterals('background: rgba(46, 125, 50, 0.15);')).toEqual(['rgba(46, 125, 50, 0.15)']);
    expect(chromaticLiterals('border: 1px solid #00e5ff;')).toEqual(['#00e5ff']);
    expect(chromaticLiterals('background: #000; color: #FFFFFF; border-color: #333;')).toEqual([]);
    expect(chromaticLiterals('box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.12);')).toEqual([]);
    expect(chromaticLiterals('background: rgba(var(--os-live-rgb), 0.12);')).toEqual([]);
    expect(chromaticLiterals('#btn-banner-live.is-live {')).toEqual([]);
  });

  test('live and staged keep their broadcast colors on every theme', () => {
    const tokens = tokenValues(readFileSync(join(WEB, 'tokens.css'), 'utf8'));
    expect(tokens.get('--os-live')).toBe('#EF4444');
    expect(tokens.get('--os-staged')).toBe('#22C55E');
  });

  test('every page loads tokens.css, then components.css, before its own styles', () => {
    for (const page of ['index.html', 'remote.html', 'stage.html', 'pairing.html']) {
      const html = readFileSync(join(WEB, page), 'utf8');
      const t = html.indexOf('href="tokens.css');
      const c = html.indexOf('href="components.css');
      expect(t).toBeGreaterThan(-1);
      expect(c).toBeGreaterThan(t);
      const own = Math.max(html.indexOf('href="style.css'), html.indexOf('<style'));
      expect(own).toBeGreaterThan(c);
    }
  });
});
