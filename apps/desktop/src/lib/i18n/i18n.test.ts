import { describe, expect, it } from 'vitest';
import { formatDiagnostic, interpolate, t, type Diagnostic, type DiagnosticCode } from './index';
import { generateId, isDiagnostic, type Occurrence } from '../ipc';
import { findFirstCharSpan, sliceBlockInlineSpans } from '../inlineSpans';
import { buildDslFromVisual, RULE_PRESETS, tokenizeIpaWord } from '../ruleBuilder';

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

function collectKeyPaths(obj: Record<string, unknown>, prefix = ''): string[] {
  const keys: string[] = [];
  for (const [k, v] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${k}` : k;
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      keys.push(...collectKeyPaths(v as Record<string, unknown>, path));
    } else {
      keys.push(path);
    }
  }
  return keys.sort();
}

describe('bilingual i18n parity, diagnostics, and visual rule builder', () => {
  it('maintains 100% identical key structure between zh-CN and en', () => {
    const zhKeys = collectKeyPaths(t('zh-CN') as unknown as Record<string, unknown>);
    const enKeys = collectKeyPaths(t('en') as unknown as Record<string, unknown>);
    expect(zhKeys).toEqual(enKeys);
    expect(zhKeys.length).toBeGreaterThan(80);
  });

  it('renders every diagnostic code in both zh-CN and en without leftover placeholders', () => {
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
      expect(en).not.toMatch(/\{[a-zA-Z0-9_]+\}/);
    }
  });

  it('synthesizes valid DSL strings from every visual rule preset', () => {
    const expected: Record<string, string> = {
      intervocalic_voicing: 'p -> b / V _ V',
      velar_palatalization: 'k -> t͡ʃ / * _ i',
      intervocalic_lenition: 'b -> v / V _ V',
      final_devoicing: 'd -> t / * _ #',
      final_stop_loss: 'p -> 0 / * _ #',
      final_apocope: 'i -> 0 / * _ #',
      diphthong_coalescence: 'a i -> eː / * _ *',
      hiatus_glide: '0 -> j / a _ i',
      nasal_assimilation: 'n -> m / * _ p',
      final_lengthening: 'a -> a a / * _ #',
    };
    for (const preset of RULE_PRESETS) {
      expect(buildDslFromVisual(preset.config)).toBe(expected[preset.id]);
    }
  });

  it('tokenizes spaced and compact IPA strings and generates prefixed IDs', () => {
    expect(tokenizeIpaWord('a p a')).toEqual(['a', 'p', 'a']);
    expect(tokenizeIpaWord('upu')).toEqual(['u', 'p', 'u']);
    expect(interpolate('{lex} lexemes', { lex: 3 })).toBe('3 lexemes');
    expect(generateId('lex').startsWith('lex_')).toBe(true);
  });

  it('slices duplicate inline occurrences accurately by Unicode scalar offsets (A04 / C08)', () => {
    const raw = '从 Apa 出发，Apa 遇见了守门人。';
    expect(findFirstCharSpan(raw, 'Apa')).toEqual([2, 5]);
    const secondOnly: Occurrence[] = [
      {
        id: 'occ_2',
        blockId: 'blk_1',
        surface: 'Apa',
        charStart: 9,
        charEnd: 12,
        spellingConfirmed: true,
        lexemeId: null,
        senseId: null,
        referentId: null,
        needsReview: false,
      },
    ];
    const segs = sliceBlockInlineSpans(raw, secondOnly);
    expect(segs.map((s) => s.text).join('')).toBe(raw);
    expect(segs.filter((s) => s.kind === 'occurrence')).toHaveLength(1);
    expect(segs[1].kind === 'occurrence' && segs[1].occurrence.id).toBe('occ_2');
  });
});
