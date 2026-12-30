export type UiLocale = 'zh-CN' | 'en';

export type DiagnosticCode =
  | 'project_locked_read_only'
  | 'stale_revision_conflict'
  | 'idempotent_key_payload_mismatch'
  | 'unknown_newer_format'
  | 'storage_io_error'
  | 'invalid_input'
  | 'timeline_cycle_detected'
  | 'anchor_needs_reanchor'
  | 'stale_preview_rejected'
  | 'conflicting_input_override'
  | 'cannot_erase_published_revision'
  | 'nothing_to_undo'
  | 'nothing_to_redo';

export interface Diagnostic {
  code: DiagnosticCode;
  severity: 'info' | 'warning' | 'error';
  params: Record<string, string>;
}

export interface EngineInfo {
  version: string;
  storageFormat: number;
  bundledManifestCount: number;
}

const MESSAGES = {
  'zh-CN': {
    appTitle: 'Telysta · 架空语言工作台与阅读器',
    offlineBadge: '离线模式',
    localeToggle: 'English',
    engineVersion: '引擎版本',
    storageFormat: '实验存档格式',
    manifestsLoaded: '参考清单',
    diag: {
      project_locked_read_only: '项目正由另一个实例打开，当前以只读或拒绝写入模式保护数据。',
      stale_revision_conflict: '项目已有较新修订（预期 {expected}，当前 {actual}），请先刷新后再提交。',
      idempotent_key_payload_mismatch: '操作 ID 相同但提交内容不一致，已拒绝以防重复或错写。',
      unknown_newer_format: '项目格式版本 {found} 高于当前应用支持版本 {supported}，已拒绝写入。',
      storage_io_error: '存储读写失败（未保存）：请检查磁盘空间、权限或选择另存目录。',
      invalid_input: '输入参数不合法：{detail}',
      timeline_cycle_detected: '检测到跨语言时间悖论或推导闭环，已拒绝进入严格推导。',
      anchor_needs_reanchor: '历史事件已移动或删除，关联词项进入待复核状态，请重新定位锚点。',
      stale_preview_rejected: '候选预览所依赖的基点修订已过期，请重新预览后再采纳。',
      conflicting_input_override: '同一作用域存在冲突的输入覆盖，已暂停严格推导（草稿已安全保留）。',
      cannot_erase_published_revision: '该修订已被出版物或分支引用，不可抹除；请使用补偿新修订。',
      nothing_to_undo: '当前会话没有可撤销的正式操作。',
      nothing_to_redo: '当前会话没有可重做的正式操作。',
    } satisfies Record<DiagnosticCode, string>,
  },
  en: {
    appTitle: 'Telysta · Conlang Studio & Reader',
    offlineBadge: 'Offline',
    localeToggle: '中文',
    engineVersion: 'Engine',
    storageFormat: 'Storage Schema',
    manifestsLoaded: 'Manifests',
    diag: {
      project_locked_read_only: 'Project is open in another instance; writes are blocked to protect data.',
      stale_revision_conflict: 'Project moved to a newer revision (expected {expected}, actual {actual}); refresh before committing.',
      idempotent_key_payload_mismatch: 'Operation ID reused with different payload; rejected to prevent corruption.',
      unknown_newer_format: 'Project format version {found} is newer than supported version {supported}; write refused.',
      storage_io_error: 'Storage write failed (unsaved): check disk space, permissions, or choose another path.',
      invalid_input: 'Invalid input: {detail}',
      timeline_cycle_detected: 'Cross-lect temporal paradox or derivation cycle detected; strict derivation rejected.',
      anchor_needs_reanchor: 'Anchored historical event moved or deleted; affected entries require re-anchoring.',
      stale_preview_rejected: 'Candidate preview is stale against the latest base revision; re-preview before adopting.',
      conflicting_input_override: 'Conflicting input overrides in the same scope; strict derivation paused (draft preserved).',
      cannot_erase_published_revision: 'Revision is referenced by a published edition or fork and cannot be erased; create a compensating revision.',
      nothing_to_undo: 'No formal session operation available to undo.',
      nothing_to_redo: 'No formal session operation available to redo.',
    } satisfies Record<DiagnosticCode, string>,
  },
} as const;

export function t(locale: UiLocale) {
  return MESSAGES[locale];
}

export function formatDiagnostic(locale: UiLocale, diag: Diagnostic): string {
  const template = MESSAGES[locale].diag[diag.code];
  return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (_, key: string) => diag.params[key] ?? `{${key}}`);
}
