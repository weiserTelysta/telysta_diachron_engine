import { expect, it } from 'vitest';
import { reviewOrder } from './evolutionOrder';

it('surfaces changes from later pages, then unresolved rows without changing the project order', () => {
  const stable = Array.from({ length: 26 }, (_, i) => ({ id: i, status: 'unchanged' as const, differsAVsB: false }));
  const missing = { id: 26, status: 'missing_ipa' as const, differsAVsB: false };
  const changed = { id: 27, status: 'changed' as const, differsAVsB: true };
  const blocked = { id: 28, status: 'needs_anchor_review' as const, differsAVsB: false };
  const alsoChanged = { ...changed, id: 29 };
  const rows = Object.freeze([...stable, missing, changed, blocked, alsoChanged]);
  expect(reviewOrder(rows)).toEqual([changed, alsoChanged, missing, blocked, ...stable]);
  expect(rows[0]).toBe(stable[0]);
});

it('keeps an exceptional changed row once and preserves order when there are no changes', () => {
  const exceptional = { status: 'needs_anchor_review' as const, differsAVsB: true };
  const issue = { status: 'eval_error' as const, differsAVsB: false };
  expect(reviewOrder([issue, exceptional])).toEqual([exceptional, issue]);
  expect(reviewOrder([issue])).toEqual([issue]);
  expect(reviewOrder([])).toEqual([]);
});
