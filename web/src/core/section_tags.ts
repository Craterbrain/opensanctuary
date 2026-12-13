/**
 * Which song section a slide label names (V1, Chorus, Bridge, Pre-Chorus, Ending, Intro), so
 * every screen colors section tags the same way: the editor filmstrip (.fs-tag-*) and the
 * phone remote (.os-section-tag--*). Colors live in tokens.css (--os-section-*).
 */
export type SectionKind = 'verse' | 'chorus' | 'bridge' | 'ending' | 'prechorus' | 'intro';

export const SECTION_KINDS: readonly SectionKind[] = ['verse', 'chorus', 'bridge', 'ending', 'prechorus', 'intro'];

export function sectionKind(label: string | null | undefined): SectionKind | null {
  if (!label) return null;
  const u = label.trim().toUpperCase();
  if (!u) return null;
  if (u.startsWith('V')) return 'verse';
  if (u.startsWith('C')) return 'chorus';
  if (u.startsWith('B')) return 'bridge';
  if (u.startsWith('E') || u.includes('END') || u.includes('OUTRO')) return 'ending';
  if (u.startsWith('P')) return 'prechorus';
  if (u.startsWith('I')) return 'intro';
  return null;
}

/** The shared section-tag class for a label ('' when it names no known section). */
export function sectionTagClass(label: string | null | undefined): string {
  const kind = sectionKind(label);
  return kind ? `os-section-tag--${kind}` : '';
}
