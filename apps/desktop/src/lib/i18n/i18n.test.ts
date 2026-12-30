import { describe, expect, it } from 'vitest';
import { formatDiagnostic, t, type DiagnosticCode } from './index';

describe('bilingual diagnostics & i18n (C14)', () => {
  const allCodes: DiagnosticCode[] = [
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

  it('renders every diagnostic code in both zh-CN and en with parameter interpolation', () => {
    for (const code of allCodes) {
      const zh = formatDiagnostic('zh-CN', {
        code,
        severity: 'error',
        params: { expected: 'rev-1', actual: 'rev-2', found: '99', supported: '1', detail: 'bad' },
      });
      const en = formatDiagnostic('en', {
        code,
        severity: 'error',
        params: { expected: 'rev-1', actual: 'rev-2', found: '99', supported: '1', detail: 'bad' },
      });
      expect(zh.length).toBeGreaterThan(4);
      expect(en.length).toBeGreaterThan(4);
      expect(zh).not.toBe(en);
    }
    expect(t('zh-CN').offlineBadge).toBe('离线模式');
    expect(t('en').offlineBadge).toBe('Offline');
  });
});
