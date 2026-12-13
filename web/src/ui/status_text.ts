/**
 * Status lines ("Reading file...", "Imported 12 songs", "Error: ...") use one set of colors
 * everywhere: the os-status-text--* classes in components.css. Set them with setStatus rather
 * than writing style.color, so a status reads the same in every dialog and follows the tokens.
 */
export type StatusKind = 'muted' | 'info' | 'success' | 'warning' | 'danger';

const KINDS: readonly StatusKind[] = ['muted', 'info', 'success', 'warning', 'danger'];

/** The class that colors a status of this kind (for markup built as a string). */
export function statusClass(kind: StatusKind): string {
  return `os-status-text--${kind}`;
}

/** Color `el` as a `kind` status and, when given, set its text. */
export function setStatus(el: HTMLElement | null | undefined, kind: StatusKind, text?: string): void {
  if (!el) return;
  for (const k of KINDS) el.classList.toggle(statusClass(k), k === kind);
  el.style.removeProperty('color');
  if (text !== undefined) el.textContent = text;
}
