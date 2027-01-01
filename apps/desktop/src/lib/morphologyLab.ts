import type {
  CellStatus,
  WordFormationKind,
  WordFormationRuleDto,
  InflectionParadigmPreview,
  ParadigmAxis,
  ParadigmAxisValue,
  WordFormCell,
} from './ipc';
import type { UiLocale } from './i18n';

export function formationRule(
  kind: WordFormationKind, pos: string, spelling: string, ipa: string,
  anchor: 'stage_start' | 'stage_end',
): WordFormationRuleDto {
  return {
    id: 'wf_lab_preview',
    kind,
    resultPos: pos.trim() || 'noun',
    affixSegments: kind === 'compound' ? null : parseSpaceSegments(ipa),
    affixSpelling: kind === 'compound' ? '' : spelling.trim(),
    glossTemplateZh: kind === 'compound' ? '{base}·{second}' : '{base}（派生）',
    glossTemplateEn: kind === 'compound' ? '{base}-{second}' : 'derived({base})',
    formationAnchor: { kind: anchor },
  };
}

export interface MatrixColumnDef {
  key: string;
  label: string;
  match: Record<string, string>;
}

export interface MatrixRowDef {
  key: string;
  label: string;
  cells: (WordFormCell | null)[];
}

export interface ParadigmMatrixView {
  rowAxisLabel: string;
  columns: MatrixColumnDef[];
  rows: MatrixRowDef[];
  /** Flat list of cells present in the matrix (guaranteed 1:1 with `preview.cells`). */
  flattenedCells: WordFormCell[];
}

export function axisLabel(axis: ParadigmAxis, locale: UiLocale): string {
  return locale === 'zh-CN' ? axis.labelZh : axis.labelEn;
}

export function axisValueLabel(val: ParadigmAxisValue, locale: UiLocale): string {
  return locale === 'zh-CN' ? val.labelZh : val.labelEn;
}

export function formatFeatureBundle(
  axes: ParadigmAxis[],
  features: Record<string, string>,
  locale: UiLocale,
): string {
  return axes
    .map((axis) => {
      const k = features[axis.featureKey];
      const hit = axis.values.find((v) => v.key === k);
      return hit ? axisValueLabel(hit, locale) : (k ?? '—');
    })
    .join(' · ');
}

/**
 * Project an `InflectionParadigmPreview` into a deterministic 2D matrix while consuming
 * the EXACT SAME `preview.cells` array used by the Slot view (`W3-Preview` single source of truth).
 */
export function buildParadigmMatrix(
  preview: InflectionParadigmPreview,
  locale: UiLocale,
): ParadigmMatrixView {
  if (preview.axes.length === 0) {
    return {
      rowAxisLabel: '',
      columns: [],
      rows: [],
      flattenedCells: [...preview.cells],
    };
  }

  const rowAxis = preview.axes[0];
  const colAxes = preview.axes.slice(1);

  let colCombos: { key: string; label: string; match: Record<string, string> }[] = [
    { key: '__value__', label: locale === 'zh-CN' ? '形式' : 'Form', match: {} },
  ];

  if (colAxes.length > 0) {
    colCombos = [{ key: '', label: '', match: {} }];
    for (const axis of colAxes) {
      const next: { key: string; label: string; match: Record<string, string> }[] = [];
      for (const cur of colCombos) {
        for (const val of axis.values) {
          const piece = `${axis.featureKey}=${val.key}`;
          const lbl = axisValueLabel(val, locale);
          next.push({
            key: cur.key ? `${cur.key}|${piece}` : piece,
            label: cur.label ? `${cur.label} · ${lbl}` : lbl,
            match: { ...cur.match, [axis.featureKey]: val.key },
          });
        }
      }
      colCombos = next;
    }
  }

  const flattenedCells: WordFormCell[] = [];
  const rows: MatrixRowDef[] = rowAxis.values.map((rowVal) => {
    const rowCells = colCombos.map((col) => {
      const expected: Record<string, string> = {
        [rowAxis.featureKey]: rowVal.key,
        ...col.match,
      };
      const found =
        preview.cells.find((cell) =>
          Object.entries(expected).every(([k, v]) => cell.features[k] === v),
        ) ?? null;
      if (found) flattenedCells.push(found);
      return found;
    });
    return {
      key: rowVal.key,
      label: axisValueLabel(rowVal, locale),
      cells: rowCells,
    };
  });

  return {
    rowAxisLabel: axisLabel(rowAxis, locale),
    columns: colCombos,
    rows,
    flattenedCells,
  };
}

export function classifyCellBadgeTone(
  status: CellStatus,
): 'ok' | 'muted' | 'warn' | 'danger' | 'compare' {
  switch (status.kind) {
    case 'realized':
      return status.zero_marked ? 'muted' : 'ok';
    case 'missing_rule':
      return 'warn';
    case 'forbidden_cell':
      return 'muted';
    case 'pending_unknown_input':
      return 'compare';
    case 'priority_conflict':
      return 'danger';
  }
}

export function parseSpaceSegments(raw: string): string[] | null {
  const tokens = raw
    .trim()
    .split(/\s+/)
    .map((s) => s.trim())
    .filter(Boolean);
  return tokens.length > 0 ? tokens : null;
}
