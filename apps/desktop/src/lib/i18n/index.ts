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
    modeWriter: '写作者视角（故事与阅读）',
    modeLinguist: '造语师视角（词典与草稿）',
    readerThemeDark: '暗石墨画布',
    readerThemeIvory: '山茶暖象牙画布',
    statusNoProject: '未打开项目',
    statusSavedDisk: '已确认写盘',
    statusUnsaved: '未保存更改',
    statusWebPreview: '仅浏览器界面预览（无桌面落盘）',
    projectSection: '项目会话（.telysta）',
    projectPathLabel: '项目文件路径',
    projectNameLabel: '项目名称',
    createProjectBtn: '新建项目',
    openProjectBtn: '打开项目',
    closeProjectBtn: '封存关闭',
    backupPathLabel: '独立备份路径',
    exportBackupBtn: '导出独立备份',
    undoBtn: '正式撤销',
    redoBtn: '正式重做',
    publishBtn: '发布出版物 E1',
    writerHeading: '正文与名录画布',
    addBlockHeading: '新增正文或名录块（保留原始 Unicode / IPA）',
    blockKindParagraph: '正文段落',
    blockKindGazetteer: '名录行块',
    blockTextLabel: '内容（支持中文、NFC/NFD 组合符号与 IPA）',
    undecidedSurfaceLabel: '可选：待考地名/词形（仅确认拼写，不虚构读音）',
    commitBlockBtn: '提交到正式修订',
    linguistHeading: '词典与双语义项',
    addLexemeHeading: '新增词条与双语释义',
    spellingLabel: '词头拼写',
    ipaLabel: '底层 IPA（可留空）',
    glossZhLabel: '中文释义',
    glossEnLabel: '英文释义',
    commitLexemeBtn: '提交词条',
    draftHeading: '工作草稿本（与正式撤销隔离）',
    draftLabel: '试写规则或笔记草稿',
    saveDraftBtn: '保存工作草稿',
    revisionLabel: '当前正式修订',
    editionsHeading: '已固定出版物',
    emptyBlocks: '尚无正文或名录块。先新建/打开项目并提交第一段内容。',
    emptyLexemes: '尚无词条。',
    pronunciationUnknown: '读音待考',
    spellingConfirmedTag: '拼写已定',
    backupSucceeded: '独立备份校验通过',
    publishedSucceeded: '已固定出版物快照（不可撤销抹除）',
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
    modeWriter: 'Writer View (Story & Reader)',
    modeLinguist: 'Linguist View (Lexicon & Drafts)',
    readerThemeDark: 'Dark Graphite Canvas',
    readerThemeIvory: 'Camellia Ivory Canvas',
    statusNoProject: 'No Project Open',
    statusSavedDisk: 'Disk Confirmed',
    statusUnsaved: 'Unsaved Changes',
    statusWebPreview: 'Browser Preview Only (No Disk I/O)',
    projectSection: 'Project Session (.telysta)',
    projectPathLabel: 'Project File Path',
    projectNameLabel: 'Project Name',
    createProjectBtn: 'Create Project',
    openProjectBtn: 'Open Project',
    closeProjectBtn: 'Seal & Close',
    backupPathLabel: 'Standalone Backup Path',
    exportBackupBtn: 'Export Backup',
    undoBtn: 'Formal Undo',
    redoBtn: 'Formal Redo',
    publishBtn: 'Publish Edition E1',
    writerHeading: 'Story & Gazetteer Canvas',
    addBlockHeading: 'Add Paragraph or Gazetteer Row (Preserves Raw Unicode / IPA)',
    blockKindParagraph: 'Paragraph',
    blockKindGazetteer: 'Gazetteer Row',
    blockTextLabel: 'Content (Chinese, NFC/NFD combining marks & IPA preserved verbatim)',
    undecidedSurfaceLabel: 'Optional: Undecided Surface Form (confirm spelling without fabricating IPA)',
    commitBlockBtn: 'Commit Formal Revision',
    linguistHeading: 'Lexicon & Bilingual Senses',
    addLexemeHeading: 'Add Lexeme & Bilingual Gloss',
    spellingLabel: 'Citation Spelling',
    ipaLabel: 'Underlying IPA (optional)',
    glossZhLabel: 'Chinese Gloss (zh-CN)',
    glossEnLabel: 'English Gloss (en)',
    commitLexemeBtn: 'Commit Lexeme',
    draftHeading: 'Working Draft Pad (Isolated from Formal Undo)',
    draftLabel: 'Draft rule or working notes',
    saveDraftBtn: 'Save Working Draft',
    revisionLabel: 'Formal Revision',
    editionsHeading: 'Published Editions',
    emptyBlocks: 'No story or gazetteer blocks yet. Create or open a project to begin.',
    emptyLexemes: 'No lexemes recorded yet.',
    pronunciationUnknown: 'IPA Unknown',
    spellingConfirmedTag: 'Spelling Confirmed',
    backupSucceeded: 'Standalone backup verified',
    publishedSucceeded: 'Published edition pinned (protected from undo erasure)',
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
