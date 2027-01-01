import { expect, it } from 'vitest';
import { backupName } from './backup';
import { formatDiagnostic } from './i18n';

it('suggests a single timestamped filename even for project names containing paths', () => {
  const date = new Date('2026-02-17T02:03:05.042Z');
  expect(backupName(' 月港🌊 ', date)).toBe('backup-月港🌊-20260217-020305-042Z.telysta');
  expect(backupName('../A\\B:C\n*', date)).not.toMatch(/[\\/:*\n]/);
  expect(new TextEncoder().encode(backupName('🌊'.repeat(300), date)).length).toBeLessThan(255);
});

it('explains recovery without exposing internal backup or probe codes', () => {
  for (const locale of ['zh-CN','en'] as const) {
    for (const detail of ['backup_target_in_use', 'backup_failed','backup_no_space','invalid_project_structure','project_probe_failed']) {
      const text = formatDiagnostic(locale, {code:'storage_io_error',severity:'error',params:{detail}});
      expect(text).not.toContain(detail);
      expect(text).toBeTruthy();
    }
  }
});
