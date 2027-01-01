import { expect, it } from 'vitest';
import { nextEdition } from './editionFolio';

it('publishes the same number as the caption without reusing sparse or legacy editions', () => {
  expect(nextEdition([])).toEqual({ id: 'ed_e1', label: 'E1' });
  expect(nextEdition([{ id: 'ed_e1_gate_a', label: 'E1 · 初始正式卷' }])).toEqual({ id: 'ed_e2', label: 'E2' });
  expect(nextEdition([
    { id: 'ed_e10', label: 'Archive' },
    { id: 'other', label: 'E3' },
    { id: 'ed_e4', label: 'E2' },
  ])).toEqual({ id: 'ed_e11', label: 'E11' });
});
