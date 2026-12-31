import { describe, expect, it } from 'vitest';
import {
  buildScratchpadAdoptionPayload,
  isConceptCovered,
  isScratchpadReportCurrent,
  parseSeedInput,
} from './forgeHelpers';
import type { CoreConcept, ScratchpadPreviewReport, Sense } from './ipc';

function makeReport(overrides: Partial<ScratchpadPreviewReport> = {}): ScratchpadPreviewReport {
  return {
    inputRaw: 'aki',
    inputMode: 'spelling',
    phonologyRev: 'rev_1',
    inputSegments: ['a', 'k', 'i'],
    unregisteredSegments: [],
    activeRuleSource: 'k -> g / V _ V',
    activeRuleChain: ['k -> g / V _ V'],
    ruleActive: true,
    ruleError: null,
    step: null,
    steps: [],
    predictedFormalSegments: ['a', 'g', 'i'],
    ...overrides,
  };
}

describe('Phase 3B05 & 3B06 Forge & Scratchpad invariants', () => {
  it('3B06: parseSeedInput preserves explicit seed 0 and falls back only on empty/invalid/negative', () => {
    expect(parseSeedInput('0')).toBe(0);
    expect(parseSeedInput('  0  ')).toBe(0);
    expect(parseSeedInput('42')).toBe(42);
    expect(parseSeedInput('12345')).toBe(12345);
    expect(parseSeedInput('')).toBe(42);
    expect(parseSeedInput('   ')).toBe(42);
    expect(parseSeedInput('abc')).toBe(42);
    expect(parseSeedInput('-7')).toBe(42);
  });

  it('3B05: stale scratchpad report (aki) is rejected when input changed to mora, mode changed, or rev changed', () => {
    const staleAki = makeReport({ inputRaw: 'aki', inputMode: 'spelling', phonologyRev: 'rev_1' });

    expect(isScratchpadReportCurrent(staleAki, 'aki', 'spelling', 'rev_1')).toBe(true);
    expect(isScratchpadReportCurrent(staleAki, 'mora', 'spelling', 'rev_1')).toBe(false);
    expect(isScratchpadReportCurrent(staleAki, 'aki', 'ipa', 'rev_1')).toBe(false);
    expect(isScratchpadReportCurrent(staleAki, 'aki', 'spelling', 'rev_2')).toBe(false);
    expect(isScratchpadReportCurrent(null, 'aki', 'spelling', 'rev_1')).toBe(false);

    // Normal adoption with stale report MUST be blocked (never attaches /a k i/ to mora!).
    expect(buildScratchpadAdoptionPayload('mora', 'spelling', 'rev_1', staleAki, false)).toBeNull();
    // Normal adoption with null report (e.g. IPC failure) MUST be blocked (never saves raw spelling as IPA!).
    expect(buildScratchpadAdoptionPayload('neve', 'spelling', 'rev_1', null, false)).toBeNull();
  });

  it('3B05: explicit spelling-only adoption always sets ipa = null even when preview failed or is stale', () => {
    const payload = buildScratchpadAdoptionPayload('neve', 'spelling', 'rev_1', null, true);
    expect(payload).toEqual({ spelling: 'neve', ipa: null });

    const freshAki = makeReport({ inputRaw: 'aki', inputMode: 'spelling', phonologyRev: 'rev_1' });
    expect(buildScratchpadAdoptionPayload('aki', 'spelling', 'rev_1', freshAki, false)).toEqual({
      spelling: 'aki',
      ipa: 'a k i',
    });
  });

  it('3B06: isConceptCovered matches Chinese-only and English-only active senses while ignoring retired senses', () => {
    const conceptI: CoreConcept = { id: 1, en: 'I', zh: '我', pos: 'pronoun' };
    const zhOnlySense: Sense = {
      id: 'sns_1',
      lexemeId: 'lex_1',
      glosses: { 'zh-CN': '我' },
      register: null,
      semanticNote: null,
      retired: false,
    };
    const retiredSense: Sense = {
      id: 'sns_2',
      lexemeId: 'lex_2',
      glosses: { en: 'I', 'zh-CN': '我' },
      register: null,
      semanticNote: null,
      retired: true,
    };

    expect(isConceptCovered(conceptI, [zhOnlySense])).toBe(true);
    expect(isConceptCovered(conceptI, [retiredSense])).toBe(false);
    expect(isConceptCovered(conceptI, [])).toBe(false);
  });
});
