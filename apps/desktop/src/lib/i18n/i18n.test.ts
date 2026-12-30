import { describe, expect, it } from 'vitest';
import { formatDiagnostic, t, type Diagnostic, type DiagnosticCode } from './index';
import { generateId, isDiagnostic } from '../ipc';

const ALL_CODES: DiagnosticCode[] = [
  'project_locked_read_only',
  'stale_revision_conflict',
  'idempotent_key_payload_mismatch',
  'unknown_newer_format',
  'storage_io_error',
  'invalid_input',
  'timeline_cycle_detected',
  'anchor_needs_reanchor',
  'stale_preview_rejected',
  'conflicting_input_override',
  'cannot_erase_published_revision',
  'nothing_to_undo',
  'nothing_to_redo',
];

describe('bilingual diagnostics & ipc helpers', () => {
  it('renders every diagnostic code in both zh-CN and en', () => {
    for (const code of ALL_CODES) {
      const diag: Diagnostic = {
        code,
        severity: 'error',
        params: { expected: 'rev_1', actual: 'rev_2', found: '99', supported: '1', detail: 'bad' },
      };
      expect(isDiagnostic(diag)).toBe(true);
      const zh = formatDiagnostic('zh-CN', diag);
      const en = formatDiagnostic('en', diag);
      expect(zh.length).toBeGreaterThan(4);
      expect(en.length).toBeGreaterThan(4);
      expect(zh).not.toEqual(en);
    }
  });

  it('interpolates parameters accurately without leaving placeholders behind', () => {
    const diag: Diagnostic = {
      code: 'unknown_newer_format',
      severity: 'error',
      params: { found: '42', supported: '1' },
    };
    expect(formatDiagnostic('zh-CN', diag)).toContain('42');
    expect(formatDiagnostic('en', diag)).toContain('42');
    expect(formatDiagnostic('en', diag)).not.toContain('{found}');
  });

  it('provides distinct zh-CN and en UI labels and prefixed IDs', () => {
    expect(t('zh-CN').modeWriter).not.toEqual(t('en').modeWriter);
    expect(t('zh-CN').readerThemeIvory).not.toEqual(t('en').readerThemeIvory);
    const id = generateId('lex');
    expect(id.startsWith('lex_')).toBe(true);
    expect(id.length).toBeGreaterThan(10);
  });
});
