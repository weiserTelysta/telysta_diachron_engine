# ADR-0001 · Telysta SQLite v3 → v4 迁移与兼容契约

**修订 R1 · Proposed，待负责人书面决定。** 本文完成 1201 的设计修订，不授予 1202–1205 实施权限。基线 `v2/open-core @ c24cde3`，当前可写格式仍为 3。这里的 v4 是实验存档版本，产品包、仓库规划及 Gate 3 对外格式版本另计。

[施工计划](phase-3b-step-12/README.md) · [逐卡验收](phase-3b-step-12/CARDS.md) · [验收矩阵](phase-3b-step-12/ACCEPTANCE.md) · [任务台账](TASKS.md) · [技术边界](ARCHITECTURE.md)

> 用户故事　作者用旧项目继续造语时，可以先查看影响，确认后得到一份新版工作档。古词、晚借词、未完草稿、候选和旧出版物均可核对。新规则获准后读音与核对结果一致。失败时仍能打开原来的作品。

## 当前代码与迁移提案的边界

[生产流程复验](phase-3b-step-12/evidence/PRODUCTION_V3.md) 更新了现行 v3 打开和手工备份。手工导出遇到同名项会要求用户更名。下文的迁移备份需自动选择独占名称、记录来源并验证跨版本恢复。迁移入口不得用普通打开替代，现行 v1/v2 打开仍会升级到 v3。R1 整体仍为提案。

## 审阅补充 · v3 同版本写入风险

原设计起点为 `c24cde3`。在 [`fc785b9` 补测](phase-3b-step-12/evidence/GATE1_REVIEW.md) 中，`8873a49` 能打开新版 v3 工程，但保存旧音系会丢失 `wordShapeV2`。版本号相同不能证明可以双向编辑。

1201-R 应补充三项验收。先用冻结旧客户端保存独立合成副本，比较启用状态、固定序列、音段边界和权重。再验证 v4 转换后每个字段及旧卷的保留。最后验证不理解扩展的写入者安全拒绝或完整保留扩展。旧程序无法通过新代码逆向加固，已有新配方的工程需独立备份，并明确旧版回存风险。回退代码不得宣传为恢复数据。

## 1　决定及替代方案

| 决定 | 本次选定 | 放弃或后移的代价 |
|---|---|---|
| 发布时机 | 1202 在 v3 完成只读探测和备份。1203、1204 前段仅测隔离副本。仅 1204 最后一张卡统一启用完整读写 | 避免已有版本号、缺必需表的半成品。测试实现与生产入口分离 |
| 交付方式 | 首版使用独立旧版备份 + 并列 v4 新档，用户确认打开新档。原项目保留 | 多占磁盘，启动器必须标注两个版本且记住选择。原路径替换延期至单独 ADR 与三端证据齐备 |
| 兼容性 | v4 固定 `application_id=0x544C5953`（TLYS，1414289747，项目约定）。新必需语义必须提高 `user_version`，扩展表补充检查 | 放弃 16 位能力位图和同版本未知必需扩展的只读承诺。提升格式版本需新迁移测试，换取旧读者确定拒绝 |
| 历史 | 事件身份、规则身份、顺序和规则修订分开。暂停保位，删除留墓碑。缺失锚点可诊断 | 不猜替代事件。复制、替换或身份冲突需显式命令 |
| 候选 | 一次审阅对应一份完整的拟生效历史及锚点。单步替换是构建该历史的操作。确认凭据只存在当前会话 | 迁移和重开均需重新核对。保留候选内容，无需把短期凭据写入档案 |
| 出版 | 所有旧卷保留原字节，新增目录列，正文按需取。新形态使用 `folioVersion=2` | 旧版不补音。新旧卷共存，旧查看器通过格式门禁隔离 |
| 跨格式撤销 | 单独生成边界修订 M，禁跨格式撤销，保留旧修订链及成功回执 | 需要回到旧版时从备份另址恢复，v4 后续工作独立保留 |

**实施边界。** 1201–1205 不建设多步编辑器、概率抽样、规则库、批量导入、跨方言传播或公开导出。后续作者选择、概率历史等改变语义的能力按本决策升格式后再写入。迁移不推断缺失 IPA、词源或设定，不对任何作者实档作试验。

## 2　放行不变量与真实反例

1. **写入至多一次。** 事务提交后丢回执，重复发送同一请求返回原修订。异载荷同键拒绝。刷新快照成功不能证明该操作成功。重放不因候选已删除或修订已前进而报错。
2. **采纳即已核对的结果。** V={a,u,i}，正式链 [k→g, d→t] 均限元音间。把第一步改成 k→d，完整候选与正式重开均得 /ati/。旧版曾预览 /adi/ 却写成 /ati/。如果当前编辑器无法表达完整链，必须禁止直采。
3. **语法合法不保证可用。** 129 个 a 经 `a -> a a / * _ *` 产生 258 个音段，超过本基线预算。服务直接调用、桌面调用都须拒绝，保留 B，不写正式状态或成功回执。缺读音和普通关注另计。
4. **来源与当前基点分开。** 迁移前有效候选可重新核对，原本过期的保持过期。对旧档中的多步歧义不猜首条，不默删后继规则。
5. **封卷可复验。** 同形 /aki/ 的古词受 k→g 得 /agi/，晚借词从该事件后进入仍为 /aki/。重排、暂停、恢复、撤销、封卷后逐 ID 检查。旧卷从不开现行规则补算。
6. **失败可退出。** 未知格式、身份无法确认、WAL 不可读、来源变化或空余空间不足，停止写入。迁移成功前后均无须删除或换走原项目及日志。发布中断后，已验证备份可独立恢复。

## 3　格式判定与兼容矩阵

### 3.1　先判定再可写打开

- 以原始字节只读读取 SQLite 签名、页大小及同一已提交页 1 上的 `user_version`（偏移 60）与 `application_id`（偏移 68，32 位有符号大端）。校验长度、合法范围与魔数。固定 ID 为内部提议，外发前核查标识冲突。禁止把文件后缀、路径、系统时钟或 UI 区域设置当成格式证据。
- 有 WAL 时流式验证文件头、盐、长度、页大小、累计校验及各提交界限。页 1 可以不是提交帧。使用最后有效提交范围内最近的页 1，同时读取两字段。已证明未提交的尾部不参与。区分文件确实不存在、无已提交覆盖、权限/读取失败、无法证明有效边界和并发变化。后三者拒绝或稳定后重试，不能像旧版 `schema.rs` 将读取失败折为 `None`。不得据可疑旧头启用写入。
- 对已判为未知新版立即拒绝，优先于魔数判断。对其他可能支持的格式，在源目录外的私有暂存区对静止的文件组副本校验真实 SQLite 视图、Telysta 结构指纹及扩展表。对疑似待恢复回滚日志、混合日志、活动写入者、缺失实际文件身份、无法得到一致视图等明确报错。不得为探测调用源库可写连接、创建源旁文件或指定会忽略 WAL 的读取模式。
- **零改动的范围**包括原主文件字节、原有 WAL/SHM/journal/锁字节及源目录条目，不含访问时间。未支持、异常和探测拒绝时，连 `.lock` 也不创建。隔离沙盒用私有权限，成功或失败均清理由本次创建的确定对象。无法创建沙盒时返回检查不可用，不回落到对原库写打开。
- 对已验证可支持项目，获取同路径写者互斥并二次核对文件身份、主档/WAL 变化、格式和扩展。迁移保持到新档发布并重验。已存在的同约定锁不能替代排除外部写入。优先使用已存在的项目锁或不落在源目录的协调手段。若需为**已确认支持**的项目创建应用锁，须记录创建归属和并发语义，禁止按路径删除在用锁。并发改变导致二检不一致时中止并说明，不能声称先前已支持的来源在竞态期间从未创建协调锁。
- 首版只承诺本地、单写者、能证明静止的项目。拒绝活跃外部连接、无法证明隔离、符号链接/硬链接别名造成身份歧义、网络同步竞争。先通过 SQLite 官方一致性备份方式获取副本，或完成静止性证明后在私有副本执行 `VACUUM INTO`。不得对活动主库和 WAL 边写边拷。无法可靠判断时保留现场并提示关闭其他程序或用旧版导出独立备份。

### 3.2　读写者矩阵

| 档案 | 旧版 c24cde3 | v4 首版 | 可观察结果 |
|---|---|---|---|
| 空文件、截断、非 Telysta、错误应用 ID | 不依赖旧版行为 | 现有档案入口拒绝，创建必须显式新路径 | 无源改动，区分未初始化、损坏及错误格式 |
| v1/v2 | 对独立副本可顺升至 v3 | 不在源上迁移。备份保留真实原版本，工作副本顺升至 v3 再到 v4 | 旧版验证时再复制一份，不能升级唯一备份 |
| v3，含历史卷/脏草稿/候选 | 正常打开合法 v3 | 先显示来源、目标、容量、备份、候选和撤销提示，用户确认后另存 | 旧档仍为旧版，不把新路径与旧路径视为同一个活动会话 |
| v4，固定 ID 与完整结构 | 纯只读探测后拒新格式 | 正常打开，无重复迁移与备份 | 新建库和迁入库同构，来源标记有别 |
| v4 标记成立但缺必需结构或迁移记录 | 拒开 | 拒开并保留现场 | 不自动修表或降级，不一律重跑 DDL |
| v4 含未知必需项、已知项版本过高或声明自相矛盾 | 拒开 | 源写打开前拒绝，包括仅要求写者理解的项 | `UnsupportedRequiredExtension` 或格式损坏，无旁文件 |
| v4 仅含未知可选旁表 | 拒开 | 保留数据与声明后允许编辑 | 编辑、撤销、备份后原可选数据等价 |
| v5 以上含 v99，版本仅在已提交 WAL 中也适用 | 拒开 | `UnknownNewerFormat` | 只读目录、无 WAL、检查点前后与未提交尾帧均留证 |

旧版保证以实际二进制对合法测试样本的结果为限。零改动不能从编译或版本常量推定。旧版遇到不可读 WAL 等自身缺陷应单列，不承诺新代码能修复已分发的旧二进制。

## 4　持久模型与迁移约束

以下 SQL 为**评审用目标结构**，非可直接执行的迁移脚本。必须先建立影子表、校验回填，再在独立副本的一次最终事务内切换表、写 M 和完成标记。保留现有 `project_meta`、`revisions`、`operation_receipts`、`working_drafts` 及其他表。新建 v4 的 schema 与迁入后的最终 schema 一致。迁移过程中不得取消必需约束掩盖脏数据。

### 4.1　稳定事件与锚点

```sql
CREATE TABLE stage_rules_v4 (
    rule_id TEXT NOT NULL PRIMARY KEY,
    event_id TEXT NOT NULL UNIQUE,
    stage_id TEXT NOT NULL,
    step_order INTEGER NOT NULL CHECK(step_order >= 0),
    rule_revision INTEGER NOT NULL CHECK(rule_revision >= 1),
    label TEXT NOT NULL,
    rule_source TEXT NOT NULL,
    vowels_json TEXT NOT NULL,
    active INTEGER NOT NULL CHECK(active IN (0,1)),
    migration_origin TEXT NOT NULL CHECK(migration_origin IN ('authored','migrated_v3_id_order')),
    UNIQUE(stage_id, step_order)
);
CREATE TABLE historical_event_tombstones (
    event_id TEXT NOT NULL PRIMARY KEY,
    rule_id TEXT NOT NULL,
    stage_id TEXT NOT NULL,
    last_rule_revision INTEGER NOT NULL CHECK(last_rule_revision >= 1),
    last_label TEXT NOT NULL,
    last_rule_source TEXT NOT NULL,
    last_vowels_json TEXT NOT NULL,
    last_active INTEGER NOT NULL CHECK(last_active IN (0,1)),
    last_step_order INTEGER NOT NULL CHECK(last_step_order >= 0),
    deleted_in_revision TEXT NOT NULL REFERENCES revisions(revision_id)
);
CREATE TABLE lexeme_anchors (
    lexeme_id TEXT NOT NULL REFERENCES lexemes(id) ON DELETE RESTRICT,
    stage_id TEXT NOT NULL,
    anchor_kind TEXT NOT NULL CHECK(anchor_kind IN ('stage_start','before_event','after_event','stage_end')),
    event_id TEXT,
    anchor_source TEXT NOT NULL CHECK(anchor_source='explicit_author'),
    PRIMARY KEY(lexeme_id, stage_id),
    CHECK((anchor_kind IN ('stage_start','stage_end') AND event_id IS NULL)
       OR (anchor_kind IN ('before_event','after_event') AND event_id IS NOT NULL))
);
```

- 精确使用旧读取器 `SELECT id,label,rule_source,vowels_json,active FROM stage_rules ORDER BY id ASC`。保留暂停、原文、标签与原 RuleId。stage_id=stg_main，step_order 从零连续递增，rule_revision=1，来源 migrated_v3_id_order。迁移 EventId 保留原提案算法 `evt_m4_` + SHA-256(UTF-8("telysta-v4-evt") || 0x00 || UTF-8(project_id) || 0x00 || UTF-8(rule_id)) 小写十六进制前 16 字符。输入禁止 NUL，检测重复、与墓碑冲突和标识解析失败，失败停止，严禁随机补号。不同路径、时区、语言、平台重跑结果相同。影子表最终名 `stage_rules`。
- 语义编辑含规则、音类或启停变化，保留 event_id 和 rule_id，递增 rule_revision。纯重排不改 rule_revision，改变完整链依赖摘要。标签单独持久化并纳入候选写入摘要。复制、新增、明确替换分配新身份。旧事件发生替换或删除时写墓碑，变更命令带作者意图。重排使用事务内按阶段清空、整链重插及核对，或正偏移保留区，禁止负临时序与非负约束冲突。
- 活跃表和墓碑身份集合必须互斥，暂停仍有位置。删除不级联至锚点。迁入旧词缺行即默认起点，显式起点有独立行。每个非空事件引用只能指向同阶段事件或可解释的墓碑，未知事件保留诊断并禁止自动推导。对新增非法跨阶段引用直接拒绝。不得通过词形、标题或示例工程检测器补造锚点。
- 删除事件可作为显式结构编辑并留待核状态，不得由候选自动带过未解决的依赖。A/B 任一侧失锚主状态为 `NeedsAnchorReview`，缺 IPA 另列原因，无虚构读音。只有 B 有新事件时，可先取得作者对 A/B 两侧各自等价定位的明确确认，作为本次比较的覆盖，采纳仅固化 B 侧。首版无此入口时，先独立采纳不依赖该失锚引用的链，再让作者设形成点，不允许暗改 A。
- `AuthoritativeState`、正式撤销/重做、备份、冻结读音均包括事件、墓碑与锚点。恢复时先处理依赖者再替换父项，最后重建锚点。审计现有全表清空重建逻辑对锚点和可选数据的影响。正式撤销为单会话最近 50 组，草稿与候选不混入。

### 4.2　候选与完整核对

```sql
CREATE TABLE temp_candidates_v4 (
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    id TEXT NOT NULL UNIQUE,
    label TEXT NOT NULL,
    origin_base_revision TEXT NOT NULL,
    base_revision TEXT,
    chain_version INTEGER NOT NULL CHECK(chain_version=1),
    steps_json TEXT NOT NULL,
    candidate_anchors_json TEXT NOT NULL DEFAULT '[]',
    dependency_digest TEXT NOT NULL,
    migration_state TEXT NOT NULL CHECK(migration_state IN ('ready','stale','needs_mapping')),
    legacy_input_json TEXT,
    CHECK(migration_state <> 'ready' OR base_revision IS NOT NULL)
);
```

**序列化。** `steps_json` 按数组顺序包含 stageId、ruleId、eventId、ruleRevision、label、ruleSource、vowels、active。空数组明确表示空链，与无候选分开。候选锚点按 (stageId,lexemeId) 唯一排序，明确 set 或 clear，未出现项沿用正式值。运行前校验版本、类型、唯一性、事件作用域及引用。影子表最终名 `temp_candidates`。仅在有效映射建立后允许 `ready`，它只表示可重新核对。`legacy_input_json` 完整保留原候选字段和原始 vowels_json，不能作为可执行规则旁路。

| 迁移前情况 | 迁移策略 | 作者能做什么 |
|---|---|---|
| 无 B | 仍无 B | 自由新建 |
| 唯一规则就是 rul_primary，B 基点等于迁移前当前修订 R，正式结果逐项相等 | 同身份更新，保留旧 ID、原基点 R，新的 base_revision=M。若语义变化才增步骤修订 | 重新全量核对后采纳 |
| 空正式链，原 B 新鲜 | 按显式新增构造一项，身份从项目和候选 ID 以独立域 `telysta-v4-candidate-rule`、`telysta-v4-candidate-event` 与上节同一分隔/截取算法派生，前缀 rul_m4_、evt_m4_ | 显示“新增第一步”，确认后采纳 |
| 多条规则、单条非主规则、替换目标不明 | 原 B 原样留存，`needs_mapping`，base_revision=NULL。草稿展示旧意图，不预选首条 | 选择目标并保留其他步骤，或显式替换整链。无入口则只读保留，允许复制、明确放弃 |
| 原本已过期，或基点缺失 | `stale`，保留历史来源，base_revision=NULL。兼有歧义先处理 stale，再进入 needs_mapping | 显示旧/现行差异，显式重建，绝不静默刷新基点 |
| 语法未完成或不能可靠执行 | 能读取的草稿和原 B 字段保留，报告阻断。原始记录不可无损恢复则终止迁移 | 修正、复制或明确放弃 |

**核对到采纳。**

1. 以当前正式链、明确操作及候选锚点生成唯一拟生效链。预览、同音、关注、设定、封卷共享同一求值内核。V3 仅允许空链新增或唯一主规则更新的旧单步入口，其他项目保留只读试算并阻止直采。V4 替换一步保留其余步骤和身份，整链替换要求单独确认删除清单。
2. 全范围报告绑定 projectId、服务会话、baseRevision、candidateId、步骤与暂停、完整音系/音类、锚点、已生效作者选择、设定、目标范围、数据和求值语义版本。使用有版本的确定性编码，保留步骤顺序，集合按约定排序去重。路径、时钟、UI 语言不入语义摘要。会话 ID 仅作请求隔离。暂存内容、依赖、确认决策分别绑定，避免同结果不同写入内容被混用。
3. 纯预览不写正式表或档案凭据。完整报告在服务会话登记不可变的 reportId 和摘要。显式采纳携带 operationId、expectedRevision、candidateId、candidateDigest、reviewedReportId、被确认的问题标识及决策。切换项目、重开、改链或改依赖后重新核对。R1 取消持久 `review_receipt_digest`，正式操作回执仍持久保存。
4. 先在正确项目核验同键同载荷回放，再检查未完成的新请求。首次提交由服务从可信数据重算或验证同会话完整报告，拒绝客户端自报计数。先在锁外执行昂贵计算，`BEGIN IMMEDIATE` 后再次校验回执、项目、修订、候选及实际依赖摘要。任何变化全部回滚。将整链、锚点、墓碑、修订、成功回执和消耗 B 放在同一事务。禁止桌面通用 `commit_operation` 直接发送规则或锚点变更绕过校验。旧成功请求同载荷回放不得再次写入或消费新候选。
5. `changed + unchanged + missingOnly + evalError + needsAnchorReview + unchecked = activeTotal`。取消、过期、范围不足、截断、当前求值错误、未解决失锚、硬约束未决或输入覆盖冲突均阻断。缺音单独披露，一般关注和同音提醒不自动阻断。当前 v3 的 Canon 没有硬度字段，偏差或未知要求看见明细后显式确认，保持原约束；有硬度语义后未裁决硬冲突不得确认绕过。接受后正式逐词结果须等于被核对 B，不能再执行一遍未审规则。


### 4.3　卷目录、扩展与边界

```sql
ALTER TABLE published_editions ADD COLUMN folio_version INTEGER;
ALTER TABLE published_editions ADD COLUMN payload_bytes INTEGER CHECK(payload_bytes >= 0);
ALTER TABLE published_editions ADD COLUMN payload_sha256 TEXT;
ALTER TABLE published_editions ADD COLUMN lexeme_count INTEGER CHECK(lexeme_count >= 0);
ALTER TABLE published_editions ADD COLUMN block_count INTEGER CHECK(block_count >= 0);
ALTER TABLE published_editions ADD COLUMN created_seq INTEGER;
CREATE TABLE format_extensions (
    ext_key TEXT NOT NULL PRIMARY KEY,
    min_version INTEGER NOT NULL CHECK(min_version > 0),
    requirement TEXT NOT NULL CHECK(requirement IN ('required_read_write','required_write','optional')),
    activated_in_revision TEXT,
    description TEXT NOT NULL DEFAULT ''
);
ALTER TABLE project_meta ADD COLUMN migration_boundary_revision TEXT REFERENCES revisions(revision_id);
CREATE TABLE format_origin (
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    kind TEXT NOT NULL CHECK(kind IN ('new','migrated')),
    contract_version INTEGER NOT NULL CHECK(contract_version=1)
);
CREATE TABLE migration_history (
    migration_id TEXT NOT NULL PRIMARY KEY,
    from_version INTEGER NOT NULL CHECK(from_version IN (1,2,3)),
    to_version INTEGER NOT NULL CHECK(to_version=4),
    source_revision TEXT NOT NULL,
    boundary_revision TEXT NOT NULL UNIQUE REFERENCES revisions(revision_id),
    backup_filename TEXT NOT NULL,
    backup_sha256 TEXT NOT NULL,
    completed_at_utc TEXT NOT NULL
);
```

- 读 `CAST(snapshot_json AS BLOB)` 按 EditionId 核对原始字节长度和 SHA-256，逐卷处理，不重序列化写回。识别旧快照、V1 和 V2。旧快照无正式读音标注“此卷未保存固化时正式读音”。未知格式可保留原字节与版本，入口只提示不可解读，未知计数为 NULL。损坏或摘要不符单列诊断，不能展示为零词或成功解码。迁移结束每卷长度和摘要必须非空。旧出版顺序缺可靠证据则 created_seq=NULL，稳定按 ID 展示并说明顺序未知。新卷递增出版序号，不拿隐式 rowid 充当史实。
- `ProjectSnapshot` 普通 IPC 传目录，`list_edition_catalog` 不取正文，`load_edition_folio` 按项目会话和卷 ID 取一卷、核对长度和摘要。单独留兼容适配器给旧内部调用，禁止日常刷新后台先取全卷再删字段。测试打开、搜索、保存、预览、撤销与普通列表的 SQL 和 IPC 负载，切项目后丢弃旧响应。
- 新卷 V2 存底层值、逐词正式结果或明确未决原因、当时有效规则身份、顺序、形成点和必要解释依据，不嵌套卷、草稿、候选或操作回执。正式未决时显示问题清单并要求作者确认按未决状态封卷。读取卷不调用现行求值。内部出版与公开白名单导出独立。
- v4.0 无额外必需扩展。新必需读写/写入语义须提升格式号并有独立迁移与旧版拒绝测试。可选扩展只允许在明确隔离、不会被基础表重建级联误删的旁表保存；影响求值、选择、引用完整性或回放的字段禁止标 optional。对未知可选数据必须证明 round-trip，无法保留时拒写并提示。后续版本若需位图，须另立 ADR。
- 迁移前当前修订 R 保留。新增 M 的 parent_revision_id=R，operation_id 使用独立迁移 ID，current_revision 和 migration_boundary_revision 均为 M。保留既有回执及旧摘要版本的回放能力。`format_origin=migrated` 要求对应唯一完整记录并验证边界在当前祖先链；新建为 new、边界空、无迁移记录。预期结构、来源、必需数据和两个 PRAGMA 一并验证，拒开不完整档案。迁移成功后把 M 纳入历史但不压入可撤销栈。到达 M 时优先检查已出版保护，再报 `CannotUndoAcrossFormatMigration`，不能被空栈遮住。重开后非边界且无会话栈仍是正常空栈提示。

## 5　迁移与恢复操作协议

### 5.1　作者流程与持久化顺序

1. **只读检查。** 打开旧项目先确认版本、来源稳定性和支持范围。显示旧档只保留、新档位置、独立备份、需重新核对的 B、预计可用空间和撤销边界。取消不生成迁移文件。识别备份默认“从备份恢复到新位置”，所有旧档都不得自动原地升级。
2. **冻结来源。** 收齐当前项目所有草稿/写入回执或阻止离开，释放自有 SQLite 连接。按 3.1 获取互斥和二检。建立 `migration_id` 与来源清单，包括项目身份、源版本、修订、稳定视图摘要、预定目标和阶段。临时目录按任务独占，恢复记录仅属本地操作状态，不写旧项目。
3. **发布独立旧版备份。** 同目录默认 `<stem>.pre-v4-backup-<YYYYMMDD-HHMMSS>[-NN].telysta`，以本地时区便于寻找，日志附 UTC。目标同名或同名旁文件存在即让号。备份可改到有权限的本地目录，临时文件必须在目标同一文件系统。静止副本经一致性备份或 `VACUUM INTO` 生成独立旧版单文件。禁止先删目标、用覆盖式 rename、或把硬链接当工作副本。刷盘、关闭、无旧旁文件异址重开验证，再用非覆盖发布原语，确认目录项持久化，复读最终文件。无法保证时停止。v1/v2 旧版语义核验另用一次性副本。
4. **迁移独立工作副本。** 从校验过的备份真正复制。旧版先在副本顺升至 v3。以未变更前的旧读取器语义快照为基准，只在最终工作副本执行一次 `BEGIN IMMEDIATE` → 全部影子表/数据回填/业务检查 → 边界、来源与完成记录 → 两字段 → COMMIT。不得先启动普通 v3 写打开路径。工作副本使用能闭合的独立单文件模式，不把未折叠 WAL 当成可发布单文件。
5. **核验与发布。** 所有连接关闭，复制该单文件到异址空目录独立复读。验证 5.2、核对源身份和已提交状态未变，再以不覆盖方式发布 `<stem>.v4[-NN].telysta`。不得命中现有文件或旁文件，遇竞争重新让号。目标路径与备份、源文件及各自真实文件身份必须互异。刷盘并验证目录持久化能力、重开最终新档，通过后才更新最近项目和启动器。原档及原 WAL 留在原位，不拼接或删除。
6. **切换作者会话。** 提供“打开新版”“显示旧版备份”“稍后再打开”。A 与 B 的项目 ID 可相同，文件实例、会话令牌和缓存必须不同。未决写入不能跨文件重放。若原档或新版随后各自被编辑，提示分叉，禁止覆盖或自动合并。
7. **恢复。** 重启时依据任务 ID、源身份与阶段记录定位临时对象，重新验证真实文件状态。新档已发布且含匹配迁移记录时优先续接，保留既有备份。若用户继续编辑过新版，核对迁移来源与边界，不能以全文件已变化为由覆盖它。证据不够时保留两端、禁止自动清理。用户明确发起另一轮迁移时分配新任务和新名字，不覆盖前次产物。

### 5.2　验收对账

| 检查 | 备份与来源 | 新版与来源 |
|---|---|---|
| SQLite | 真实旧版本、独立重开、`integrity_check=ok`、`foreign_key_check` 零行 | 新建与迁入必需表列、索引、约束、来源和版本一致，两项检查同样通过 |
| 语义 | projectId、当前修订、回执、原始内容与关键集合逐 ID 对齐 | 仅允许 M、显式映射、目录元数据和格式升级差异。既有修订/绑定/词条/义项/文本/规则原文/私注不变 |
| 创作状态 | 全部草稿键、文本及序号、B 内容和基点 | 旧 B 来源可追，核对凭据失效，旧草稿不静默覆盖；旧项目切回可继续恢复 |
| 语言与卷 | 核对有音、缺音、暂停、未决、词项集合及各卷原字节 | 正式有效历史逐词结果、原因、同音对、关注和约束一致；逐卷 ID、pinned_revision、原字节长度及摘要相同 |

摘要只用于等价校验。对失败项输出合成样本的最小 ID 和原因，禁止将用户正文、私注或本地路径写入公开产物。迁移备份保留私人数据，不能当公开导出。

### 5.3　故障注入和回退

| 点位 | 注入时刻 | 重启后的硬要求 |
|---|---|---|
| F1 | 创建备份前或过程中，权限不足、ENOSPC、取消 | 无正式半截备份，原来源可读，报告失败阶段 |
| F2 | 备份非覆盖发布并重验后 | 备份完整可独立开，续接按身份复用或另取新名，永不覆盖 |
| F3 | 最终事务回填中段或提交失败 | 半成品不可见，保留备份；恢复只处理该任务的暂存副本 |
| F4 | 新档已发布并持久化、第一次正常打开返回前 | 重开识别已完成任务，仅一个 M，不重复迁移或发布 |
| F5 | 新档闭合核验后、发布前，另测源改变和目标抢占 | 原路径无变化。源改变停止，有竞争的目标零覆盖，用户可继续使用旧版 |
| F6 | 非覆盖发布系统调用后、目录持久化确认前 | 允许完整新档存在或缺失。先查实文件和任务 ID，再继续或重试。缺证据时保留现场 |

沿用原四点编号。并列发布下 F5/F6 覆盖新的发布边界。每点记录文件清单与字节摘要、旁文件、草稿、卷、实际退出和二次重启结果。进程中止验证不等于物理断电。`#[cfg(test)]` 仅用于库内单测，跨进程集成故障使用独立测试宿主，发布包不含测试指令。

**旧版恢复。** 关闭新版，保留 v4 主档与所需日志，列出 M 后的修订、工作稿、B 和新增卷。优先打开未改动的原版，或把已验证的备份复制到独立空目录，用固定旧版二进制验证旧格式和内容。v1/v2 只允许旧版升级恢复副本。保留新版增量供手工转移。禁止降级 SQL、覆盖原件或把 Git 回退当成数据库恢复。

## 6　实施影响与退出

| 范围 | 单写者负责的契约和回归 |
|---|---|
| core | `entity.rs`、`history.rs`、`choices.rs`、`diagnostic.rs`，事件/锚点、纯求值、冻结 V2、结构化错误。v3 旧 DTO 与旧卷用独立读取适配，不能解出假 ID |
| storage | `schema.rs`、`lock.rs`、`store.rs`、拟拆 `backup.rs`、`migration.rs`、`editions.rs`。保留原备份接口既有语义，迁移采用独立非覆盖策略。先纯拆分，后改行为 |
| app 与桌面 | `AppSession`、预览/采纳、操作核对、`src-tauri/src/main.rs`、`ipc.ts`、`App.svelte`、RuleBuilder、Writer、Lexicon、Forge、Editions、启动器、诊断与双语手册。新旧 DTO 的升级须同一可构建切片交付 |
| 验收 | 见 [R01–R18](phase-3b-step-12/ACCEPTANCE.md)。C01/C02/C04/C08/C10/C12–C24/C34 按卡登记实际覆盖。1205 结束暂停，A08、F08、复验乙分别签收。任何未完 P0、必要平台证据缺失或升级不可恢复均不得宣告通过 |

依据包括 SQLite [WAL 生命周期](https://www.sqlite.org/wal.html)、[文件格式与帧校验](https://www.sqlite.org/fileformat2.html#walformat)、[文件错配风险](https://www.sqlite.org/howtocorrupt.html)、[VACUUM](https://www.sqlite.org/lang_vacuum.html)、[应用标识](https://www.sqlite.org/pragma.html#pragma_application_id) 和 [外键核查](https://www.sqlite.org/pragma.html#pragma_foreign_key_check)。操作系统的非覆盖与持久化保证仍须由目标平台实测。
