---
document_type: capability-plan
decision_status: not-applicable
implementation_status: in-progress
normative_scope: target
last_verified: 2026-11-03
owner: unassigned
reviewers: []
---

# Telysta 专业语言模拟器实施总计划

- 定位：长期领域能力参考；不是当前执行计划或首版功能清单。
- Rust 唯一生产权威见 [ADR-006](./adr/ADR-006-rust-native-core-python-research-bridge.md)。
- 社区驱动模型仍为分阶段 Proposed；[ADR-005](./adr/ADR-005-community-driven-language-simulation.md)
  提供研究背景，不是第一句语言的前置。
- 2026-10-17 当前交付范围与顺序已收敛到[执行计划](./PRODUCT_DEVELOPMENT_PLAN.md)。

## 1. 文档职责

本文件保留领域概念、研究需求和旧工作包到目标能力的映射，不维护 Next、Ready
或全局开工门。首次交付先做受限的 Rust 语言预览、句子与说明，再接音变、正式
存储和基本读音。长期能力并不需要全部进入第一 profile 或 1.0。

Accepted ADR/当前合同继续决定身份、writer、migration、replay 等语义。
下文旧 R0–R7/Gate 约束只解释相应完整目标的验收，不能反向阻断无正式状态写入
的 D1–D2；D3 的必要持久化决定仍需按执行计划收口并独立接受。
历史证据不改成 passed；独立 AI 审阅不冒充人类专家、实证验证或作者使用证据。

### 1.1 交付方式

当前工作只从[执行计划 §22](./PRODUCT_DEVELOPMENT_PLAN.md#22-当前执行队列)领取。
本文件不再镜像 R2A–R2F 的顺序或状态；相应历史任务在[Git 历史恢复入口](./governance/AUTHORITY_ORDER.md#历史正文恢复)。

## 2. 产品完成定义

以下是长期愿景，不是当前 1.0 的全量前置。1.0 的有限完成定义见执行计划。
目标系统是本地优先的语言历史模拟和创作工作台，逐步扩展至：

1. 根据明确的审美、类型学和社会历史约束编译一门内部一致的祖语；
2. 模拟使用、创新、社会扩散、音系重组、语法化、语义变化和类推；
3. 通过迁徙、隔离、接触、征服和标准化产生可追溯的语言家族；
4. 根据交际任务和语料缺口扩充词汇与构式，而不是固定次数注词；
5. 生成词典、参考语法、形态范式、词源、同源词表和逐词分析语料；
6. 支持用户声明式规则包，并在启用前完成校验、冲突分析和 dry-run；
7. 对每个结果提供来源、规则版本、置信度和历史解释；
8. 从 `SceneFacts → InteractionContext → CommunicativeIntent → PropositionGraph → LanguageSpecificObligations → Grammar Realization` 的分层表示生成文本，并行记录 `PragmaticCommitments`；源文本缺失而目标语言强制表达的信息必须形成可解决义务；
9. 输出正字法、音位、窄式语音表示和可验证的语音；
10. 通过确定性、类型学、历时对应、语料覆盖和专家评审质量门。
11. 支持 Language-first 与 Canon-first，共用同一 Blueprint 和正式状态；
12. 将姓名、台词和作品片段保存为版本化 CanonCorpus，变更必须先报告影响；
13. 无法表达时返回 typed ExpressionGap，禁止随机 fallback 或静默丢失意义；
14. 由未参与开发的创作者只使用工作台和导出文档完成新场景、新名字与修订任务。

“语言学家找不到任何争议”不是可验证目标。产品目标是：不出现基础结构矛盾，所有罕见或争议性结果均有证据、模型来源或明确的创作选择，并且能够完整复现和审计。

## 3. 当前基线与主要缺口

以下是 2026-07 的 Python legacy 审计背景，不是当前 Rust 产品状态；
实际能力只见 [CURRENT](./architecture/CURRENT.md)。当时已确认：

- 相同 seed 的两次 Epoch 运行会产生不同状态哈希、词数和类型学；
- 207 个创世词中有 30 个不满足项目自身音系合法性约束；
- 创世词形按概念独立随机产生，没有词根家族与构词历史；
- 主流程只有四个启用的音系算子，长期变化以磨损为主；
- 环境和审美 profile 没有接入主演化流程与 UI，部分字段没有生产调用；
- 扩充由固定领域词表和预写复合规则驱动，没有语言规模停止条件；
- 实测现代词汇约三分之二为名词，语义与语体覆盖严重不均衡；
- CSG 定义的多数关系没有进入规划器，不能支撑一般翻译和复杂叙事；
- Branch、Epoch 和 Flat 仍有不同的演化路径；
- 历史回放不能恢复完整 DAG、类型学和保护状态；
- 用户目前只能选择 seed、三个音素预设、LLM 与 Epoch 模式。

这些问题决定了实现顺序：先修状态和确定性，再建设新的语言模型；不能在不可信地基上继续堆规则和 UI。

## 4. 目标系统

```text
WorldModel
└── SpeechCommunity
    ├── demography / settlement / mobility
    ├── social network / prestige / L1-L2 ratio
    ├── contact / literacy / institutions
    └── CommunicationNeeds
            │
LanguageBlueprint
├── aesthetic preferences
├── typological constraints and priors
├── phonology / prosody / morphology / syntax
├── semantics / pragmatics / registers
└── orthography policy
            │
ProtoLanguageCompiler
├── coherent feature sampling
├── phonotactic grammar
├── root and derivation families
├── construction inventory
└── GenesisQualityGate
            │
HistoricalSimulation
├── InnovationGenerator
├── AdoptionAndDiffusion
├── SoundSystemRestructuring
├── GrammaticalizationAndReanalysis
├── SemanticsAndLexicalization
├── AnalogyAndRepair
├── ContactAndBorrowing
└── FamilyGraph
            │
LanguageState + ProvenanceLedger
            │
QualityLab / AuthoringStudio / Translation / Speech
```

所有状态修改必须通过 `StateTransaction`，所有随机选择必须来自版本化 `OperationContext` 所锁定的 `RngTree` 路径合同，所有变化必须生成版本化事件和解释。Job/Attempt 只描述执行，不得成为语言历史的语义身份。

生产系统的技术边界为：

```text
Svelte/TypeScript → Tauri commands/events → Rust Application Service
                                             │
                                             ▼
                                    Rust Simulation Core
                                  model / rules / simulation
                                  quality / storage / migration

Python Research Lab → datasets / experiments / reference vectors
                     不直接写正式 LanguageState
```

Rust 是正式项目状态和模拟结果的唯一事实来源。Python 旧引擎用于 A 阶段建立行为基线，之后只保留研究、数据处理和对照用途；最终桌面产品不依赖 Python sidecar。

## 5. 核心领域对象

### 5.1 Project、Operation、Job 与 RngTree

目标身份边界由已接受的 [ADR-011](./adr/ADR-011-project-manifest-run-ledger-job-identity.md) 决定，具体追加条款与实现状态以 ADR 正文和 CURRENT 为准；不能把语义输入、执行状态和文件路径混入一个 `RunContext`：

- `ProjectManifest` 保存项目身份、权威 history heads、schema 与 migration metadata；
- `RunLedger` 保存不可变 `OperationRecord`；每次 Genesis、Authoring、Simulation、Migration、Retcon 或 Import 都有稳定 `OperationId`；
- `OperationContext` 锁定 base history hash、引擎、模型、registry、规则、数据、TaskPack 与 RNG；
- `JobStore` 保存 `JobId`、`AttemptId`、progress、journal、checkpoint、cancel/crash/restart/resume 状态；
- `ChangeSet` 引用 `OperationId`，而不是 `JobId`；Job/Attempt 不进入 LanguageState semantic hash；
- restart 创建新 Attempt 并保持 OperationSpec 不变；resume 仅在全部输入、RNG frontier 与 checkpoint schema 均锁定时允许；
- 提交以 `OperationId + expected_history_hash` 幂等，staging result 未提交前不改变权威历史。

随机流按稳定路径派生，例如：

```text
root seed
├── genesis.phonology
├── genesis.lexicon
├── era.0042.sound_change
├── branch.northern.contact
└── llm.mock.proposals
```

增加一个新模块不能改变其他模块已经存在的随机序列。

### 5.2 TimeModel

历史时间不能继续由无量纲“轮次”代替。`TimeModel` 至少包含：

- 绝对或项目相对年份、世代长度和模拟步长；
- 变化的开始、持续、采用、竞争、稳定和终止区间；
- 迁徙、分裂、接触、征服、识字和标准化事件时间；
- 社区之间的接触强度和随时间变化的传播通道；
- 同时发生的变化及其依赖、阻断和重排序关系。

所有 `ChangeProcess` 和 `LanguageFamilyGraph` 事件必须引用版本化时间坐标；UI 可以显示“纪元”，但纪元只是 TimeModel 的视图，不是计算真值。

### 5.3 LanguageState

待 ADR 接受的目标边界为：

```text
ProjectWorldState
├── LanguageStructureState
│   ├── Phonology / Prosody / Morphology
│   ├── Construction / Meaning / Lexicon
│   ├── Pragmatics / Register / Orthography
│   └── structural provenance
├── SpeechCommunityState
├── PopulationVariationState
├── LanguageFamilyGraph
├── immutable CorpusLocks
└── ProjectModelLocks
```

`LanguageStructureState` 是某一 lect 在某时点已经常规化的结构快照。变体采用率、临时过程、token 语料、运行 Job、UI 选择和可重建统计不得混入其中。结构、变体、语料和历史仍由同一 Rust 权威与事务边界管理，但身份、hash、聚合与 replay 语义必须由 ADR 明确，不能由实现自行猜测。

### 5.4 LanguageBlueprint

每个用户特征具有以下控制级别：

- `locked`：模拟不得改变；
- `preferred`：作为有强度的先验；
- `emergent`：由历史产生；
- `hypothetical`：争议性研究假说，默认关闭并显示低置信度。

审美、自然环境、社会结构和谱系继承必须分层，禁止把“寒冷”“精灵”等标签直接编码为确定性语法或音变规律。

### 5.5 SpeechCommunity

至少包括人口、聚落、网络密度、迁徙、成人二语比例、接触、威望、识字、标准化和语体分层。第一版使用群体级参数，不立即模拟每个说话人；只有研究证明必要时才引入 agent-based speaker simulation。

### 5.6 ChangeProcess

变化不再等同于“规则对每个词随机执行”，而是：

`ChangeProcess` 必须是可重放的状态图，而不是强制线性流水线。它至少表达 innovation、竞争/共存、采用或拒绝、社会与词汇扩散、停滞、逆转、残留、重组、类推/修复、常规化和消融；不同阶段可重叠或失败。每个过程记录来源群体、typed environment/effect、持续时间、观察模型、采用轨迹、词汇扩散策略、社会评价、参数锁、终态和失败原因。

### 5.7 LanguageFamilyGraph

分支由迁徙或分离事件产生，记录分离年代、创始群体、联系强度、接触语言和独立随机流。借词、仿译、结构扩散和方言平整均作为显式事件，不通过直接覆盖子语言状态实现。

### 5.8 TheoryProfile 与 ModelEvidence

每次 Genesis 和 SimulationRun 锁定明确的 TheoryProfile：模型、参数、先验、适用域、证据类别、已知失败、版本和 semantic hash。改变模型只能创建新 run 或实验分支，不得重新解释既有历史。

正式模型版本还应绑定 `ExperimentSpec` 与 `ModelEvidenceBundle`，区分 verification、calibration、held-out validation、sensitivity 和 ablation，并以 ODD/TRACE 记录模型生命周期。

### 5.9 Meaning / Grammar IR

Meaning 不以源语言句子或一份扁平 `semantic_frame` 为权威。最低层级为：

```text
SceneFacts
→ InteractionContext
→ CommunicativeIntent
→ PropositionGraph
→ LanguageSpecificObligations
→ Grammar Realization

PragmaticCommitments 作为可追踪并行层
```

`SceneFacts` 保存实体、事件、时间、地点和世界关系；`InteractionContext` 保存 speaker/addressee、deictic center、common ground、discourse referents、社会关系与 genre；`CommunicativeIntent` 保存 speech act 与信息/社会目标；`PropositionGraph` 保存 predicate、typed roles、polarity、quantification/scope、时体和 modality；`PragmaticCommitments` 区分 asserted、presupposed、implicated 与 accommodated；`LanguageSpecificObligations` 保存目标语言必须解析的区分。每层分别定义 equivalence、允许歧义和 typed gap。

Grammar IR 必须由生成与分析共享，最小表达上述有限子集、selection、agreement、linearization 与 morphology realization。不支持的 scope、modality 或 pragmatics 必须返回 typed `ExpressionGap`，不得静默近似。

解析索引、FST、搜索表和缓存由 grammar hash + compiler version 派生，不进入权威状态。

2026-10-12 的四个 [Meaning review vectors](../tests/fixtures/meaning_review_vectors_v1.json)
补充否定/量化 scope、commitment status 与中性报告问句；有限模型只提供非等价
见证，不能以同一 scene 真值相同证明意义等价。当前检查只验证 planning oracle，
生产 runner 仍未绑定；正式能力验收需实现 required/forbidden round trip。

### 5.10 TaskPack 与 ProofCarryingUtterance

TaskCase 保存 scene facts、speaker/addressee、deictic anchor、speech act、scope graph、required meaning、optional nuance、forbidden reading、commitment status、discourse pre/postcondition、register/genre 与 equivalence policy。每个正式输出携带意义、构式、词素、gloss、音系、正字法、时代/方言、允许歧义与来源，形成可验证的 `ProofCarryingUtterance`。

### 5.10A Orthography 与 IGT Projection Authority

正字法不是 IPA 展示别名，也不要求与音系双射。其权威拆分会改变持久化实体含义，
因此在 ADR-014 修订或 replacement ADR Accepted 前不得实现 WS1-04A。
2026-10-12 的 [ADR-014 §4.4A](./adr/ADR-014-meaning-grammar-lexical-identity-realization-authority.md#44a-正字法身份与投影新增-proposed-决定)
已提出 typed WordForm/occurrence + explicit orthographic base 的可评审决定，
及 22 个可修订 [review vectors](../tests/fixtures/orthography_review_vectors_v1.json)。
它们尚未冻结，也没有生产 runner 证据。拟定边界为：
LanguageStructureState 拥有版本化字素表、Unicode normalization、边界策略、
typed phonology↔orthography mapping 与词汇化拼写 override；CanonSeed spelling
保持带来源和锁定策略的输入约束，作者接受后才成为相应 Canon/lexical authority。
WordForm 身份不得由显示拼写字符串推导，拼写也不得只以裸 `PhonologicalForm` 为键。
ADR 必须选择稳定 `OrthographicForm/SpellingRealization`：优先以 typed
WordForm/analysis occurrence + OrthographyRevision 为键；若选择独立 orthographic
base，必须给出等价的 identity/hash/replay 语义。上述 authoritative identity、
mapping、policy 和 override 进入 StateSemanticHash；拼写候选、analysis forest 与
IGT 是绑定 language revision 和输入 Meaning 的纯查询工件，不进入该 hash。

软件硬约束是确定性投影、显式歧义、segment/morpheme/construction 可追踪性和
query purity，而不是强迫每种文字系统一一对应。`SoundChange` 只改变其 typed
phonological effect，不得静默改写拼写；保守拼写持续存在，直到独立、可审计且可回放
的 `OrthographicChange` 被提交。v2 migration 缺少 mapping 时必须产生显式
`OrthographyUnavailable`/typed gap，禁止猜测。ADR 必须冻结 lexical spelling、
保守拼写、拼写改革和 WordForm 的 migration/hash/replay 语义。

`parse(spell(A, O), O)` 必须包含与 typed analysis `A` 等价的分析，同时拒绝锁定的
forbidden analysis；其中 `O` 是 OrthographyRevision。对 `parse(S, O)` 返回的每个
许可分析，`spell(A', O)` 只能产生许可的 canonical/variant spelling。malformed
spelling、同音异写、未映射音段、字素冲突、normalization 差异、analysis precision
和 ambiguity budget 必须通过 hostile cases，禁止“任何输入返回全部分析”的万能
analyzer，也禁止回退到 raw IPA。IGT 必须从同一分析图投影 orthographic line、morpheme segmentation、
versioned gloss vocabulary 与 translation，并对 zero、syncretism、fusion 等非双射
结构保存 span/contribution 对齐，不能手工维护第二份分析。

### 5.11 CanonCorpus 与 Onomasticon

CanonSeed 保存已有姓名、词语、拼写和台词锚点；`AuthorCanonCorpus` 保存作者批准的正式文本与发布版本。任何规则、语法、词义或历史变化必须先执行 canon impact。Onomasticon 将人名、地名、族名、王号、本名/外名/旧名建模为有词素、时代、lect、命名传统和词源的对象，而不是随机合法字符串；完整 SpeechCommunity 关联在 WS-2 建立。

语料必须带 `CorpusRole`：`AuthorCanonCorpus` 只用于兼容性与回归；`EvaluationTaskCorpus` 只用于任务与审计；`SyntheticUsageCorpus` 必须锁定 TheoryProfile、场景分布、抽样单位、seed 和生成过程；`EmpiricalReferenceCorpus` 只用于 prior、calibration 与 held-out validation。Canon 可产生需求或场景 seed，但不能自动变成人口使用频率；同一 slice 不得同时调参和验证同一声明。

### 5.12 语言能力、产品可用性与创作评价

`LanguageCapabilityCertificate` 锁定 language revision、era、lect、Meaning/Grammar、TaskPack/evaluator packs、Canon、数据/模型锁、支持能力、typed gaps 和已知限制。影响语义或评价边界的变更会使证书过期；能力层级使用 `LC0–LC6`，其中 `LC1` 仅称“可执行微型语言”。

`ProductUsabilityEvidenceBundle` 另行锁定 app build、平台、locale、无障碍配置、persona、招募条件、任务协议、完成/耗时/错误/求助/恢复指标，以及用户是否理解 gap、canon impact 和 provenance。`CreativeEvaluationRecord` 保存作者与盲评者的审美、文学和声音判断。三者不得互相替代，也不得压缩成单一“自然度”分数。

`ReleaseClaimManifest` 将 build、manifest phase、candidate/effective channel、
`claimsEffective`、GateEvidence hash、Capability Matrix、supported/planned/refused
能力、允许/禁止声明、已知限制与过期条件投影到应用、README 和导出。它是只读发布
工件，不进入 LanguageState 或历史，也不能成为第二权威 writer。用于产生 Gate 证据
的 candidate manifest 不生效产品声明；Gate 通过后另行生成引用 candidate/evidence
hash 的 immutable effective manifest，禁止原地升级。

## 6. 工作流与工作包

### PLT：Rust 平台与迁移边界

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| PLT-001 | Rust workspace | core、application、storage、Tauri crate 边界 | 依赖方向由自动检查约束 |
| PLT-002 | Tauri command/event API | 版本化 request、response、progress、cancel | UI 不直接访问领域状态或数据库 |
| PLT-003 | Python Research Bridge | 数据、提案和黄金向量交换协议 | Python 不能写正式项目状态 |
| PLT-004 | Legacy Adapter | 旧快照读取、规范化报告和缺陷标记 | 不把旧 schema 冻结为新领域模型 |
| PLT-005 | Cross-platform Build | Windows 优先，随后 macOS/Linux | 正式构建无 Python 运行时依赖 |
| PLT-006 | Application Service / Persistent Job | use-case service、JobStore/lease/journal/cursor、staging、submit/query/cancel/restart/resume、dependency bundle | Tauri 不直接编排事务；遗漏事件可补投；长任务不会留下半提交状态；离线项目可审计/重验 |
| PLT-007 | Headless Experiment Runner | versioned ExperimentSpec、batch runner、raw artifact index | 与桌面共用 application/query 边界；不形成第二状态 writer |

历史 PLT-001/002 Spike 已证明 Rust/Tauri 技术方向；正式 R1 只能在 G0A 后推进，且不得冻结 LanguageState v3 或 WS-1 领域对象。ADR-005 是分阶段研究背景，不是平台或 WS-1 的单一接受前置。

### AGT：Agent 治理与项目能力

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| AGT-001 | Project Agent Contract | 根级 `AGENTS.md`、权威边界和停止条件 | Agent 不需要重新推断生产真值与测试入口 |
| AGT-002 | Skill Supply Chain | allowlist、来源/commit/许可证/权限审查 | 未审查网络 Skill 不执行 |
| AGT-003 | Linguistic Architecture Review | 领域审查 Skill 与结构化风险报告 | 核心模型缺口在编码前暴露 |
| AGT-004 | Rust Domain Guardian | schema、事件、迁移、事务审查 | 权威写入和 replay 不变量不可绕过 |
| AGT-005 | Simulation Validation | 确定性、多 seed、敏感性、独立验证报告 | 测试通过不再被误报为科学有效 |

### FND：确定性、状态与存储

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| FND-001 | 规范化实体 ID | 全部 ID 使用稳定字符串 | 快照无混合 key，旧 ID 可迁移 |
| FND-002 | Canonical State Schema | 版本化 LanguageState schema | schema 可验证，非语义字段明确 |
| FND-003 | Semantic State Hasher | 词典、DAG、类型学、事件分域哈希 | 同状态稳定，同语义变化必改变 |
| FND-004 | RngTree | 路径派生的独立随机流 | 添加无关模块不影响已有结果 |
| FND-005 | Project/Operation/Run/Job Identity | ADR-011 的 ProjectManifest、RunLedger、OperationContext/RunSpec、Job/Attempt | 语义操作与执行状态分离；restart/resume/commit 规则可迁移、可回放 |
| FND-006 | StateTransaction | 唯一状态修改入口 | 不再存在绕过事务的生产写入 |
| FND-007 | 完整事件 schema | 词汇、DAG、类型学、语法和接触事件 | 在线状态可由事件重放 |
| FND-008 | 原子持久化和迁移 | 原子写、校验、格式版本 | 中断不会留下可误读项目 |
| FND-009 | 统一单时代核心 | Flat/Epoch/Branch 共用演化服务 | 三种模式无重复业务循环 |
| FND-010 | TimeModel | 年份、世代、区间、采用曲线和同时变化 | 所有历史过程引用统一时间坐标 |

依赖关系：`PLT-001 → FND-001/FND-004/FND-010 → G0A/Accepted ADR-011 → FND-005/PLT-006/FND-008`；`G1 + G0B → LanguageState v3 对应的 FND-002/FND-006/FND-007/FND-009 slice`。平台 ledger/Job walking skeleton 不冻结 LanguageState v3，但任何持久化身份实现都必须等待对应 ADR Accepted。

### DAT：经验数据与版本治理

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| DAT-001 | 数据源清单 | PHOIBLE、WALS/Grambank、CLICS、Lexibank/Concepticon、CLDF | 版本、许可证、用途与限制完整 |
| DAT-002 | Feature Registry | 统一音系、语法、语义 feature ID | 内部不再使用无约束字符串 |
| DAT-003 | Empirical Priors | 按谱系/区域控制的统计先验 | 与硬约束和用户审美严格区分 |
| DAT-004 | CLDF 互操作 | Wordlist/StructureDataset 导入导出 | 示例数据可往返验证 |
| DAT-005 | Calibration / Identifiability Protocol | 留出集、谱系/区域分层、缺失值、parameter recovery、equifinality、敏感性与消融 | 先验经过校准且不被表述为因果定律；模型参数在目标观测下是否可辨识有证据 |
| DAT-006 | Corpus Role / Observation Contract | author canon、evaluation task、synthetic usage、empirical reference 与 typed observation | 语料用途、抽样、split、transform、license、hash 不可互换；无自证循环 |

数据不能直接变成“自然语言模板”；必须记录采样偏差、缺失值和置信度。

### GEN：祖语蓝图与编译器

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| GEN-001 | LanguageBlueprint | locked/preferred/emergent 模型 | UI 与引擎共用 schema |
| GEN-001.2 | Domain Model Hardening | LanguageState v3、typed FeatureRegistry、ChangeEvent、GenesisArtifact | 状态能表达祖语与变化，创建边界不可绕过 |
| GEN-002 | SpeechCommunity v1 | 群体级社会语言学参数 | 参数影响路径可解释 |
| GEN-003 | 音系编译器 | inventory、allophony、prosody、phonotactics | 100% 创世词通过合法性检查 |
| GEN-004 | 词根与派生家族 | Root/Lexeme/Sense/Derivation graph | 基础词不再全部独立随机 |
| GEN-005 | 祖语语法编译器 | coherent typology + constructions | 所有范式和构式通过约束检查 |
| GEN-006 | 创世质量门 | 完整 GenesisQualityReport | 硬错误阻止模拟启动 |
| GEN-007 | Preference Compiler | 感知目标、结构偏好、多候选 Pareto 采样和解释 | “优雅/冷峻”等偏好不直接变成伪语言规律 |
| GEN-008 | Candidate Lifecycle | CandidateSet、Unverified/VerifiedGenesisArtifact、过期与重验 | 未经独立验证或锁已改变的候选不能创建项目 |

### EVO：历时变化核心

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| EVO-001 | ChangeProcess State Graph | 创新、共存/竞争、采用/拒绝、扩散、停滞/逆转、重组、常规化/消融 | 变化可重叠、失败并保留残留；过程与结构提交分离 |
| EVO-001A | Surface Variation / Perception | typed variant realization、allophony、perception 与 token observation | 音变、借词适应和 observation 不以底层音位串直接代替表面证据 |
| EVO-002 | 规则音变与词汇扩散 | regular/frequency/class/sporadic 模式 | 同源词形成可测对应 |
| EVO-003 | 音系重组 | merger、split、chain shift、phonemicization | inventory 会随历史改变 |
| EVO-004 | 类推与范式整平 | analogy、leveling、irregularization | 例外具有明确来源 |
| EVO-005 | 形态音系 | 边界、异形、融合、重音互动 | 词形和音变使用同一分析 |
| EVO-006 | 语法化与重新分析 | 构式驱动路径 | 类型学状态由具体历史推导 |
| EVO-007 | 语义变化 | polysemy、metaphor、metonymy、narrowing 等 | 新义项保留来源和方向 |
| EVO-008 | 正字法历史 | 拼写标准、保守拼写、改革 | 拼写与发音可以历史分离 |
| EVO-009 | PopulationVariationState | `(community, lect)` 新旧变体、条件分布、UsageObservation | 传播中变体与已常规化结构分离，成功/失败均可回放 |

### FAM：迁徙、分支与接触

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| FAM-001 | MigrationEvent | 迁徙、创始人口和目的地 | 可从任意历史状态建立分支 |
| FAM-002 | FamilyGraph | 祖先、分支、方言连续体 | 家族关系可回放和比较 |
| FAM-003 | ContactEngine | 借词、仿译、结构扩散 | 借入形式符合当时双方音系 |
| FAM-004 | 社会扩散与等语线 | 地域/阶层采用差异 | 分支差异与隔离强度相关 |
| FAM-005 | 标准化与方言平整 | 威望语、书面语和教育事件 | 标准化不抹除历史来源 |

### GRM：语法与构式系统

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| GRM-001 | Grammar Feature Model | 对齐、标记、TAM、语态、从句、信息结构 | 不再只依赖宏观 morph type |
| GRM-002 | Construction Inventory | 简单句到复杂篇章的构式 | 每个构式声明语义和形式槽位 |
| GRM-003 | Paradigm Engine | 屈折、异形、融合、零标记、缺陷范式 | 范式覆盖和同形可诊断 |
| GRM-004 | Constraint Solver | 依赖、冲突、罕见组合提示 | 硬错误与软警告分离 |
| GRM-005 | Semantic/Discourse IR | 指代、事件、时体、情态、信息结构 | 可表达复杂叙事而非只支持 SVO |
| GRM-006 | Realizer | IR → construction → morphology → order | 不静默丢失核心语义角色 |
| GRM-007 | Interlinear Gloss | 文本、词素切分、versioned gloss vocabulary、翻译 | IGT 从 realizer/analyzer 同一图投影；zero/syncretism/fusion 的非双射 span/contribution 可追踪，不手写第二分析 |
| GRM-008 | Bidirectional Analyzer | surface/morphology/construction → Meaning IR | `analyse(realize(M))` 至少包含一个与 M 等价的读法 |
| GRM-009 | Proof-Carrying Utterance | 意义、构式、词素、gloss、音系、语体、来源 | 无法结清意义或结构义务的输出不能进入 Canon |

### LEX：语义、扩充与文学能力

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| LEX-001 | LexiconSenseGraph | lexeme、sense、relation、register | 多义、同义和语体可表达 |
| LEX-002 | CommunicationNeedEngine | 领域、场景、语义框架需求 | 扩词由缺口驱动 |
| LEX-003 | WordFormationStrategies | 派生、复合、转类、重叠、借词、创新 | 每个新词有形成策略和来源 |
| LEX-004 | Synthetic Usage / Observation | 锁定场景分布、sampling unit、TheoryProfile 的 token/collocation/construction observation | 频率来自显式模拟或经验 observation；不得从 AuthorCanon 自动推断 |
| LEX-005 | Register/Genre Model | 口语、正式、宗教、诗歌、古语、方言 | 同一概念可按语体选择形式 |
| LEX-006 | Literary Task Suite | 叙事、对话、论证、诗歌、史诗任务 | 无临时随机 fallback 完成目标任务 |
| LEX-007 | Readiness Model | 词汇家族、义项、构式、覆盖率多维报告 | 不用单一词数判断完成 |
| LEX-008 | TaskPack / ExpressionGap | versioned scene tasks、禁止读法、缺口与 lexical debt | 不能表达时明确失败，扩充由真实任务触发 |
| LEX-009 | CanonCorpus / Onomasticon | 发布文本、姓名系统、旧名/外名与影响索引 | 规则变更不能静默破坏已发布形式 |

### RUL：可插拔规则平台

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| RUL-001 | Rule Pack Manifest | ID、版本、引擎范围、作者、许可证 | 项目固定规则包版本 |
| RUL-002 | RuleSpec schemas | phonology、morphology、grammar、semantic、contact | 数据规则无任意代码执行 |
| RUL-003 | Rule Compiler | RuleSpec → stable IR | schema 与执行后端解耦 |
| RUL-004 | Conflict Analyzer | 写冲突、振荡、不可达、循环 repair | 高风险冲突阻止激活 |
| RUL-005 | Dry-run and Explain | 影响范围、示例、状态 diff | 启用前可预览结果 |
| RUL-006 | Rule SDK | 模板、测试工具、打包、文档 | 用户可独立制作规则包 |
| RUL-007 | Sandboxed Extension | 受限 WASM 高级插件，后置任务 | 无任意文件、网络和状态写权限 |

普通用户扩展以声明式 Rule Pack 为主；任意 Python 插件不进入产品安全边界。

### QLT：验证、基准与专家审计

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| QLT-001 | Hard Invariants | 音系、DAG、范式、语义角色、回放约束 | 违反即失败 |
| QLT-002 | Typological Diagnostics | 频率、依赖、罕见度、数据覆盖 | 罕见与错误明确区分 |
| QLT-003 | Diachronic Diagnostics | 对应规律、借词层、路径完整性 | 每个现代形式可追溯 |
| QLT-004 | Golden Scenarios | 最小、标准、长周期、分支、接触、文学 | CI 稳定复现语义哈希 |
| QLT-005 | Reconstruction Challenge | 从子语言反推祖语和对应 | 可量化家族历史规律性 |
| QLT-006 | Expert Audit Package | 语法、词典、IGT、对应表、规则账本 | 专家无需读源码即可审计 |
| QLT-007 | Blind Expert Review | 外部语言学家按 rubric 评估 | 严重结构问题归零后再发布 |
| QLT-008 | Multi-seed Diagnostics | 性质测试、统计分布、异常 seed 和语义 diff | 不以单个黄金哈希代替模型质量 |
| QLT-009 | ModelEvidence / ODD-TRACE | verification、calibration、held-out、敏感性、消融 | 每个模型声明都公开适用域和已知失败 |
| QLT-010 | Independent Evaluator / LanguageCapabilityCertificate | Development、CandidateSelection、SealedAudit、ExternalElicitation packs；反例、缺陷注入、版本锁与能力证书 | 生成器不能用私有启发式自我认证；欠生成、过生成、禁读接受、歧义与 gap 分项报告；变更后自动过期 |
| QLT-011 | GateEvidenceManifest | claim、证据种类、锁、协议、阈值、结果、review/waiver、过期条件 | 软件、语言能力、科学模型、产品可用性和专家/创作证据不可互相替代 |

### APP：桌面产品

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| APP-000 | Continuous Product Discovery | primary persona/JTBD、形成性访谈、确认性任务、可用性原型和非目标 | 首发严肃叙事作者完成真实 canon 任务；conlanger 验证 expert disclosure，语言学家验证审计信息；参与者与实现者角色分离 |
| APP-001 | Rust Core Shell Spike | engine_info/run/progress/cancel/crash recovery | Tauri 直接调用 Rust 且无 Python 依赖 |
| APP-002 | Project Workspace | 新建、打开、保存、迁移、导出 | 中断不损坏项目 |
| APP-003 | Quick Mode | 审美、社区、复杂度和历史向导 | 非专家可生成一致祖语 |
| APP-004 | Expert Mode | feature、构式、规则、历史编辑器 | 专家可见约束与罕见度 |
| APP-005 | Research Mode | 批量运行、参数扫描、对照和统计 | 可导出可复现实验 manifest |
| APP-006 | Timeline/Family/DAG | 历史、分支、借词层和规则解释 | 任意结果可导航到来源 |
| APP-007 | Rule Studio | 编辑、校验、dry-run、打包 | 无效规则不能启用 |
| APP-008 | Quality Lab | 多维质量报告与异常定位 | 分数可下钻到规则和实体 |
| APP-009 | Authoring Studio | 翻译、IGT、词典、语法和语料 | 可用于实际创作 |
| APP-010 | Meaning Workbench / Scene Lab / Canon Guardian | scene facts、interaction、scope/obligation、候选话语、作者决定与 canon impact | 作者能在不编辑 JSON/形式语义的情况下发现并解决歧义或义务，安全扩充语言 |

### SPH：翻译、发音与语音

| ID | 工作 | 主要输出 | 完成标准 |
|---|---|---|---|
| SPH-001 | Source Semantic Parser | 源文本 → Discourse IR，LLM 可选 | 歧义可显示和人工修正 |
| SPH-002 | Orthographic Realizer | 形态结果 → 正字法 | 拼写规则版本化 |
| SPH-003 | PronunciationPlan v1 | 当前 typed 形式 → profile 锁定的结构韵律/异音/话语韵律阶段程序 → phones；候选合同统一见 ADR-014 §4.6.1 | R3 提供确定性、可审计发音计划；不承诺自然音频 |
| SPH-003A | SpeechRenderPlan / PhoneticPlan v2 | tempo、coarticulation、actor guidance、音频/TTS 映射 | R7 在 v1 上扩展渲染，不反向定义语言结构 |
| SPH-004 | Deterministic Speech Preview | STORY-10A 在 R3/G3 提供受限本地试听与 WAV；R7 扩展表现性 | typed phones/韵律与 renderer locks 决定输出，覆盖外显式拒绝；不使用外语拼写猜读，不宣称自然人声 |
| SPH-005 | Neural Speech Option | 音系特征条件化语音 | 与确定性发音分开标注质量 |

基础试听不能早于 STORY-10 的稳定发音计划。按用户 2026-10-12 的要求，STORY-10A
受限试听是 R3/G3 必需交付；完整渲染仍在 R7，神经语音保持可选。R2 同步导出最小语言说明，
R6 扩展完整 Language Bible。具体范围只在[执行计划](./PRODUCT_DEVELOPMENT_PLAN.md#13-2026-10-12-用户目标落实与路线复审)维护。

## 7. 阶段依赖

交付顺序只在执行计划维护。本能力地图的 PLT/FND/GEN/GRM 等 ID 用于查找领域
需求，不构成“先完成所有模块再集成”的实施顺序。

### 7.1 R2 内部门（历史映射）

旧 R2A–R2F 详细依赖已集中到[Git 历史恢复入口](./governance/AUTHORITY_ORDER.md#历史正文恢复)。
新的 D1–D5 不冒充这些旧 Gate 已通过；纯内存预览与正式项目写入分别验收。

## 8. 已完成基线：历史索引

旧 A-002/A-003/A-004 基础工作及测试数量不再在能力地图重复维护。
原文可从 `e32601f70f0ddab5ea59bd637fc2360e7272d15e:docs/LANGUAGE_SIMULATOR_PLAN.md`
恢复；实际实现、旧基线及迁移分别见 [CURRENT](./architecture/CURRENT.md)、
[基线报告](./research/BASELINE_REPORT_2026-07-14.md)和[迁移矩阵](./MODULE_MIGRATION_MATRIX.md)。
历史通过不代表当前语言生成、语音或完整产品可用。

## 9. 优化策略

### 9.1 允许大规模重构，但按领域切换

- 先用适配器让旧模型产生新 schema；
- 可以整体重建 Rust 领域对象、存储格式和执行路径，不要求保持 Python 类结构；
- 新核心通过黄金场景和领域不变量后，以领域纵切为单位切换权威调用；
- 一个 PR 可以覆盖一个完整领域纵切，但不得混入无关领域和无证据删除；
- 行为变化与文件移动、格式化分开提交；
- 旧格式必须有显式迁移或正式放弃记录。

双轨只用于迁移期对照。一个 Rust 领域实现成为权威后，应停止该领域的生产双写并进入旧实现删除流程，避免长期维护 Python/Rust 两套核心。

### 9.2 正确性优先于性能

优化顺序：

1. 语义正确；
2. 可复现；
3. 可解释；
4. Rust 类型和事务边界能够表达不变量；
5. 通过基准；
6. profiling；
7. 对 Rust 热路径进行数据布局、并行和算法优化。

不得为了速度跳过事务、验证和来源记录。

### 9.3 分离四类知识

| 类型 | 行为 |
|---|---|
| Hard constraint | 违反即拒绝 |
| Empirical prior | 改变概率并显示数据覆盖 |
| Research hypothesis | 默认关闭，显示置信度和来源 |
| Creative preference | 用户审美，不宣称为自然规律 |

### 9.4 以语义 diff 代替脆弱快照

测试优先比较规范化状态和领域哈希。只有协议、导出格式和 UI 文案需要完整文本快照。

### 9.5 规则数据化，执行器最小化

通用变化由 RuleSpec 表达；只有 RuleSpec 无法表达且证明具有复用价值的算法才进入可信代码插件。

### 9.6 指标必须可下钻

不提供无法解释的“自然度 87 分”。每个质量指标必须能定位到语言状态、构式、词条、规则或历史事件。

## 10. 跨阶段质量门

以下保留完整目标阶段的验收参考，不是当前 D1–D5 的默认开工依赖。
未实现能力与旧 blocked 保持原状；只实现一个子集不得宣称整个 Gate 通过。
当前任务的技术放行与分阶段声明由执行计划和对应 Accepted ADR 共同约束。

每个 Gate 都绑定固定 fixture、TaskPack、反例、失败阈值、证据包和重新验证条件。以下编号与 [产品开发执行计划](./PRODUCT_DEVELOPMENT_PLAN.md)一致。

### 10.1 GateEvidenceManifest

每次 Gate 决策必须生成版本化 `GateEvidenceManifest`，至少记录：

- `gate_id`、`claim_ids`、source commit/build 与决策时间；
- schema、grammar、TaskPack/evaluator、data、model、rule 与 RNG locks；
- protocol、fixture、sampling、预注册阈值与 raw artifact references；
- 结果、已知失败、severity、waiver/rationale 和允许的产品声明；
- owner、reviewer、专业角色、独立性/利益冲突；
- `expires_when`、revalidation triggers 与失败后的 rollback/next action。

证据种类分为 `SoftwareVerificationEvidence`、`LinguisticCapabilityEvidence`、`ScientificModelEvidence`、`ProductUsabilityEvidence` 和 `ExpertOrCreativeReviewEvidence`。任一类都不能替代另一类；manifest 是 CI/发布工件，不进入 LanguageState，也不形成新的权威 writer。

### G0A：Platform Contract Ready

G0A 的 requirement 与接受谓词必须由版本化 Gate policy 机器定义。下一版 policy
的 required requirement 集合必须精确等于 `R0A-01`、`R0A-02-ADR011`、`R0A-03`、`R0A-04`、`R0A-05`、
`R0A-06`、`R0A-07`、`R0A-08`、`R0A-09`、`R0A-10`。其中 R0A-07 必须机器
验证 owner、独立 reviewer、capacity、estimate、WIP 与 timebox；R0A-08/09/10
必须使用各自的 terminal acceptance predicate 和 provenance。policy 缺项、文档与
policy 集合不一致或 evidence 使用旧 policy 时，G0A 一律保持 `blocked`。

- 首发 Story Language Kit、primary persona/JTBD、1.0 范围、非目标、假设分类和允许声明已冻结为可证伪产品假设；这不是价值已获验证，R0B 失败会使 G0A 相关声明过期并触发重开；
- ADR 依赖图无环；ProjectManifest/RunLedger/Operation/Job、RngTree、application、staging、query、dependency bundle 与 storage authority 的持久化/回放决定已 Accepted 或被 Accepted 决定明确替代；
- GateEvidence schema、owner/reviewer、容量、估算、WIP 与 timebox 已登记；
- 关键源码、CI、合同与 fixture 进入可审查版本基线，clean checkout 可复现 Rust/Python 门；
- 同 seed 语义哈希稳定、未受控 RNG 为零，旧缺陷只作为显式迁移/反例证据。

G0A 只允许进入不冻结 LanguageState v3 的 R1 平台纵切；它不证明 WS-1 领域模型正确。

### G0B：WS-1 Domain Ready

- ADR-007/008/009/010 与 Meaning/Grammar/Task/Canon/evaluator 的持久化和 replay 决定已 Accepted 或被明确替代；
- WS-1 Capability Matrix 明确 supported/planned/rejected，且一个主 profile 与一个结构非同构对照 fixture 可表达；
- Meaning 六层、equivalence/ambiguity/obligation、四类 evaluator pack、CorpusRole 与证书边界可执行；
- Linguistic Execution Contract 在 G0B 锁定 manifest schema、runner harness、adapter schema/registry、case-to-Gate 映射、当前可执行的 G0B 命令和 evidence 输出；尚未允许实现的 G2 adapter 可登记 `future`，但不计入通过能力；
- Orthography/IGT/PCU review vectors 先攻击 Proposed authority ADR；ADR Accepted 后再冻结 version/hash/reviewer 和 adapter plan，避免 ADR 接受条件与 fixture authority 循环；覆盖 normalization、未映射、同音异写、拼写冲突/歧义、禁 IPA fallback、正/负 typed-analysis round trip、非双射 IGT span、PCU integrity 及音变不静默重拼写；
- 真实小数据切片锁定精确 payload、hash、许可证、sampling unit、split 与 transform；
- Meaning Workbench 原型由目标叙事作者用真实 canon 验证；形成性研究与确认性任务分离；原型发现必须经正式 Meaning/Canon contract 编译和复核，不能单独充当 G0B 通过证据；
- Genesis TheoryProfile、ModelEvidence/ODD-TRACE 与 parameter recovery/identifiability 方案已登记。

G0B 不以 SpeechCommunity、Variation 或 ChangeProcess 为前置；这些属于 G3B。

当前最小研究入口为 `.venv/bin/python -I scripts/linguistic_review.py --run`
（Windows 使用 `.venv\Scripts\python.exe -I scripts\linguistic_review.py --run`）。
不加 `--run` 只校验 registry，不执行测试。Draft registry/schema 位于
`experiments/linguistic-execution/`；源码内固定的四个测试组校验 regression/Meaning
材料、Concepticon 研究切片和五个正字法有限关系 facet，不接受 JSON 指定命令。
报告带输入锁、运行前后 worktree fingerprint、逐组实际执行及 passedCalls 数和原始
测试输出；每个选中项必须实际通过，skip/xfail/非严格 XPASS 都不能计为该研究组
成功。仓库总门的八项严格 legacy xfail 另行保留。退出 0 仅表示所声明的研究
检查成功，不表示任何 Gate 通过。50 个生产 case 仍为 future；DATA-N01 保留 G0B
执行门，两项机制 claim 保留 G4，其余 G2。正字法组不执行其余 17 案、normalizer、
parser、音变/replay 或生产领域 probe；所有报告 productionCasesExecuted=0、
capabilityClaims=[]、Gate not evaluated。
完整 versioned production adapter schema、Accepted authority 后冻结的反例和真实
Rust 绑定仍未具备，不能以这个局部 harness 关闭整个 R0B-04A/G0B。

### G1：Platform Ready

- Rust application service 是 Tauri/CLI 的唯一 use-case 边界；
- ProjectManifest、OperationSpec/RunSpec 与 append-only RunLedger 的假任务纵切可原子声明、放弃和提交；v1 LegacyHistoryBoundary migration fixture 可停止、可回滚且不伪造 provenance；
- Job 可持久化 submit/query/cancel/interrupted/restart/resume；Job/Attempt 不进入语义 hash，重复请求与 commit 幂等；
- worker lease、event journal/cursor、staging/GC 与 crash/reopen 可恢复；遗漏事件可通过 query projection 补齐；
- staging result 只能通过 `OperationId + StateTransaction + expected_history_hash` 原子提交；
- 并行项目隔离、迁移、故障注入和 crash/reopen 通过；
- versioned command/event/query/error DTO 与 capability manifest 可恢复遗漏事件；
- dependency bundle 与 ReplayCapability 能区分 Native/Legacy/ArchiveOnly，断网仍可审计；
- 项目打开、回放、内存、写入、取消和长任务恢复满足登记了测量环境/方法的预算。

### G2：Executable Language

- 多候选 Genesis、独立 evaluator、VerifiedGenesisArtifact、create/reopen 与锁过期闭环通过；
- 每个 candidate 锁定最小 Genesis TheoryProfile、数据、registry、规则、compiler 和 RNG；任一语义锁变化都会触发重验；
- typed phonology、最小名词/动词范式、Meaning/Grammar IR 和三类核心构式联合工作；
- Orthography v0、Unicode 策略、spelling analysis 和 IGT projection 与同一分析图联合工作；禁止 raw IPA fallback；
- `analyse(realize(M))` 至少包含等价读法，非法读法和 forbidden reading 被拒绝；
- G-LANG/G-CHANGE adapter 已从 `future` 切换为真实 Rust 命令并生成锁定输入/结果 evidence；仅有 fixture 或 sentinel 不算能力；
- `parse(spell(A, O), O)` 至少包含等价 typed analysis 并拒绝 forbidden analysis；对 `parse(S, O)` 返回的每个许可分析，`spell(A', O)` 只产生许可 spelling；normalization、同音异写、malformed/未映射项、precision 和拼写歧义上限通过；
- Development、CandidateSelection、SealedAudit 与 adversarial negative 任务分离；sealed pack 不参与候选排序；
- evaluator 分别报告 hard pass、under-generation、over-generation、forbidden-reading acceptance、ambiguity、gap correctness 与 construction coverage；
- 所有 WS-1 TaskCase 产生 Proof-Carrying Utterance，不能表达时返回 typed ExpressionGap；主 profile 与结构非同构对照均通过相应边界；
- 一个 feature-based structural ChangeSet 原子提交、失败回滚、回放和解释通过；
- WS1-10 的 Markdown/HTML 最小语言说明可带走阅读；音系、拼写、范式、
  构式、词汇词源、短文本/IGT、变化与限制绑定同一 language/orthography/
  analysis/history locks。重开/删派生缓存重导出稳定，变化后的当前读音一致；
- 生成 `LanguageCapabilityCertificate`；其中 `G-LANG` 只声明可执行、可分析的微型语言，`G-CHANGE` 只声明可审计的作者结构变换；两者均不得声明真实社会传播或产品易用。

### G3：Story Language Kit / Creator Usability

- Canon-first、Onomasticon、生产性形态/词族、Meaning Workbench、Minimal InteractionContext、Scene Lab 和 Canon impact 完整；
- 名称、2–3 话轮对白、短叙事和仪式/誓言任务保留 speaker/addressee、deixis、speech act、基本照应、引语来源、register/politeness 和 context pre/postcondition，无 silent fallback；
- Structural/Authoring RulePack v1 仅对已稳定结构 effect 提供 validate/dry-run/canon impact；用户批准后事务提交，已发布 Canon 不被静默改写；
- 未参与开发的目标叙事作者不编辑 JSON/形式语义即可发现并解决一种真实歧义或义务，完成新场景、恢复错误并安全扩充语言；
- `CanonAlphaJourney.g3` 与 ReleaseClaimManifest 已预注册；确认性样本与形成性样本隔离，安全硬门和比例门在观察结果前冻结；
- 词典、语法、IGT、正字法、音节/重音、`PronunciationPlan v1` 和来源来自同一分析；
  STORY-10A 基础本地试听/WAV 是 G3 必需交付，绑定 plan/renderer/许可与覆盖表；
  不支持的音段或韵律显式拒绝，保守拼写读取当前读音；R7 扩展表现性渲染；
- 生成独立的 `ProductUsabilityEvidenceBundle` 与 `CreativeEvaluationRecord`，不能用 LanguageCapabilityCertificate 代替。

### G3B：WS-2 Model Contract Ready

- SpeechCommunity/lect、Variation aggregate、ChangeProcess state graph、typed UsageObservation 和 `ChangeLocus` ADR 已 Accepted；
- 稳定结构变体属于 LanguageStructureState 还是 Variation aggregate 已决定；WS-1 结构 locus 与 WS-2 社区 locus 边界无歧义；
- AuthorCanon、evaluation task、synthetic usage 与 empirical reference 明确分离，observation 标注 simulated/empirical 与 sampling process；
- long-history benchmark 与 segmented-event storage Go/No-Go 已完成；
- internal ExperimentRunner、parameter recovery、identifiability/equifinality、calibration/held-out split 和 acceptance predicates 就绪；
- surface variation/perception 能为音变和借词适应提供 typed evidence，而不是直接对底层 IPA/grapheme 串做替换。

### G4：Mechanistic Change Simulator v1 / G-SIM

- 创新、新旧变体共存、UsageObservation、传播/失败、常规化和结构提交分层；
- 同一创新至少有成功 run、失败对照和残留/逆转可表示路径；
- 只有常规化后的 ValidatedChangeSet 能修改结构，失败创新仍可审计；
- 同 seed replay、多 seed 分布、替代 TheoryProfile、parameter recovery、identifiability/equifinality、uncertainty coverage、calibration/held-out、敏感性和消融通过；
- 结果可下钻到 observation、assumption、process、effect 和 entity。

### G5：Family History

- 谱系 DAG、dialect linkage、迁徙、限时接触和借词适应可回放；
- 两个分支形成可测的规律对应，inventory、形态、构式和词义历史同步；
- 重建挑战能区分同源、借词、残留和偶然相似，并报告不确定性；
- counterfactual fork 使用稳定锁和独立 RngTree 路径，不受调度顺序影响。

### G6：Production Conlang

- 多句叙事、对白、论证、反事实、引语、多语体和一类受约束诗体通过；
- 形式约束不能以非法词形、意义丢失或无来源随机古语达成；
- 外部作者任务、language relay、Canon 回归和无障碍核心任务达到预注册阈值；
- 高级篇章能力可在 G3 后以单语言 lane 先行；家族史集成、盲重建审计与完整 Language Bible 等待 G5；
- Language Bible、词典、语法、IGT、名字册、历史、证据和限制来自同一版本状态。

### G7：Core Expert Release

- Expert Audit Package、ModelEvidenceBundle、数据/规则/模型锁和许可证清单完整；
- 外部盲评没有严重结构错误，已知争议、失败、适用域和非目标公开；
- clean machine 安装、旧项目迁移、备份恢复、取消/崩溃和跨平台支持通过；
- Core Release 不依赖 neural voice、LLM 或 plugin；Speech、Research、LLM/Extension 各有自己的能力声明和发布门；
- 语音仅在 deterministic pronunciation/render plan 成立后发布；LLM/TTS/插件结果不写权威状态；
- 发布声明逐项映射到已通过的 TaskPack、Gate 和证据工件。

G0B、G2、G3B、G4、G5 和 G7 各进行一次相应专业角色的阶段外部评审。发现阻断性抽象错误时允许回到前一 Gate 大规模重构，不以已投入代码量为继续执行理由。

## 11. 风险与控制

| 风险 | 控制 |
|---|---|
| 范围过大 | 每阶段由质量门限制，不并行铺开全部功能 |
| 规则数量掩盖模型缺陷 | G0B–G2 前冻结大规模规则扩充；R3 authoring rules 与 R4 process rules 分代 |
| 经验数据被当作因果 | priors、hypotheses、preferences 分层 |
| 插件执行任意代码 | 普通插件仅声明式，WASM 后置且沙箱化 |
| UI 复制不稳定 API | EngineTransport 和 schema 先版本化 |
| 文学规模导致词汇爆炸 | 使用 lexeme family、sense、coverage 和需求队列 |
| LLM 污染符号真值 | LLM 只提议和解析，事务验证器最终裁决 |
| TTS 掩盖错误发音 | 从实际 typed 音段建立 PronunciationPlan，再渲染；D4 有限基础合成，神经语音留作后续 |
| Canon/语料自证模型 | CorpusRole、sampling/split lock、sealed evaluator 与 held-out validation 隔离 |
| 参数不可辨识却宣称机制 | parameter recovery、equifinality、替代模型与 uncertainty coverage 作为 G4 前置证据 |
| Rust 重构失控 | 领域纵切、迁移 manifest、限时双轨和 stop/go gate |
| 机械翻译旧缺陷 | 以目标不变量和缺陷清单裁决，不以逐输出相等为唯一目标 |
| Python/Rust 双核心长期共存 | Rust 成为权威后停止生产双写，Python 只留研究边界 |
| 性能优化过早 | Rust 方向已确定，但局部优化仍由 profiling 和预算触发 |

## 12. 计划维护

仅在对应领域范围/合同发生变化时更新本文。不维护当前队列、人工容量、测试数量
或动态运行 hash；这些分别由执行计划、WORK_LOG 和真实验证材料承担。
长远研究内容不自动成为下一片的阻断要求，改变持久化或回放仍须独立接受 ADR。

### 12.1 旧 Python 设计中保留的研究问题

原 `development.md` 的 Phase 和 ADR-001–003 已退出当前路线。仍有价值的问题
并入本能力地图：分域形态与 feature presence、多特征融合/零实现、规则次序和
合法性、可配置 repair、可容忍的同音、派生/复合/借词适配、历史残留与变体。
频率、重音、功能负荷和范例效应作为可检验的研究假说，不直接变成通用因果规则。
这些内容分别归入 GRM/LEX/EVO/RUL；保留研究问题不表示旧算法正确或已获生产授权。

不继承旧文的必然类型学轮回、固定频率阈值、按规则数量决定 FST、文化标签决定
结构、“完全规则是假语言”或功能永恒守恒等断言。具体后端、数据和模型按实际
任务测量与证据选择。外部语义图只辅助对齐，不替代内部义项；LLM 不作合法性裁判。
原文及旧源码注释中的章节号可从[历史恢复入口](./governance/AUTHORITY_ORDER.md#历史正文恢复)查阅。


### 12.2 本地资料核对与产品约束（2026-11-03）

本轮实际范围：[律史前月读短文](../references/律史前月读教程.txt)全文 41 行；
[普通语言学教程](../references/E0303普通语言学教程.pdf)完整视觉核验 PDF 页
8、104–110、121–122、203–209、218–220、270–272；
[REON 教程](../references/REON-4213.11%5B天文语%5D教程1.06版本.pdf)页 1–7 完整
视觉核验，8–10 仅提取浏览。扫描教材的空文本提取不视作已读；没有读完全部书或
全部 references。详细页索引、hash 与审阅方法保留在本地 target/reference-digest-2026-11-03/。

| 核心信息与推论边界 | 本项目采用的要求 | 分类与阶段 |
|---|---|---|
| 符号/意义联系不能靠字母自动推断；具体教程可人为规定字母、重复、大小写的含义 | 词项/义项身份与拼写分开，保留作者确认的形式与未决意义；不通用 lowercase 或擅自润色 canon | 软件硬约束；D3/D5，具体符号语义属创作偏好 |
| 共时系统与历时事件回答不同问题，历史来源不等于当前分词 | 保存当前语言分析与历史链的不同来源；说明区分继承的形态分析与词源，重分析有独立模型才声称实现 | 产品可审计性硬约束；D3/说明 |
| 音变涉及特定条件、阶段和发生范围，不是无期限反复替换 | 规则绑定所作用的 revision/阶段与输入输出；变化结束后加入的新词不被历史规则追溯改变，除非另有显式作者操作 | 模拟时序硬约束；D3，教材历史例不直接执行 |
| 形态透明性可能随历史丧失，不能要求所有词都始终一眼可拆 | D2 只继承已有分析；后续重分析/词汇化需另做模型和反例，不用历史切分自动冒充使用者当前语法 | 研究提示/待验证假说；后续领域扩展 |
| REON 自标非官方 IPA，读法还有语篇条件；世界内前身叙述不提供音变证据 | D4 只从确认的 typed pronunciation plan 发音；缺音值/条件不支持须报告缺口。世界内故事与可重放语言学变化分开 | 软件输入硬约束；资料特定设计属创作偏好 |
| 教程的规则、模块、范式和实例互相解释；自由润色不等于逐词素注释 | 手册串起同版规则/范式/实例，区分 IGT、作者释义与文学译文；D5 第二 profile 有结构差异并以新任务验证，不以差异宣称更自然 | 资料表达方式与产品验收；D3–D5 |

短文“22 词”与字母列表及废止标记不一致，主句/修饰句判别亦自承不明确；保留为
资料争议，不修成已确认语法。老教材的历史观点不自动成为所有语言的定律；本轮
没有从教程导入运行时词典、字体、训练集或经验概率，也未取得再分发许可。

D2 另核对 [IPA 官方音标表说明](https://www.internationalphoneticassociation.org/content/full-ipa-chart/ipa-pulmonic-consonants)
与 [Broś 等（2021）的 Gran Canaria 弱化研究](https://doi.org/10.1017/S0952675721000038)
摘要、引言、梯度/类别讨论与结论：该研究观察特定方言的语音梯度及对立保持，不能
支持“V_V 必然离散浊化”的通用定律。D2 的离散规则仍是创作选择，不是该论文的
拟合或复现；本轮未载入语料或声学参数。官方图表/字体也未复制进产品。


### 12.3 基本语音的工程边界（2026-11-04）

[Klatt 1980 原论文](https://www.fon.hum.uva.nl/david/ma_ssp/doc/Klatt-1980-JAS000971.pdf)
与 [Praat 官方 KlattGrid 说明](https://praat.org/manual/KlattGrid.html)支持声源、共振器及
时变参数的分工，不支持把每个音段替成一个蜂鸣频率。D4 采用原创有限源滤波近似：
周期声源、摩擦/释放噪声、鼻音近似、词内过渡；没有复制论文附录或外部合成器代码/
音段表。F0、元音共振峰、时长、词间70ms停顿、振幅平衡都是版本固定的工程 preset，
不是架空语言的实测值、自然语言定律、音位时长或真实口音。

实际 plan 只来自指定保存修订的 `Utterance.words().segments()`。零/删空词素不响，
音变删去的 /i/ 不补回；词素界不暂停，保守拼写不改变声音。声音不写语言状态或消耗
语言 RNG。软件播放/PCM 检查不证明自然度、辨音率或物理设备成功出声；本地基础
音频、神经声码器研究和实际作者反馈分开记录。

[eSpeak NG 官方 CLI](https://raw.githubusercontent.com/espeak-ng/espeak-ng/master/src/espeak-ng.1.ronn)
的 `[[...]]` 是引擎音素 mnemonic；`--ipa`为输出选项，不能当作通用 IPA 输入器。
[字典](https://raw.githubusercontent.com/espeak-ng/espeak-ng/master/docs/dictionary.md)与
[voice](https://raw.githubusercontent.com/espeak-ng/espeak-ng/master/docs/voices.md)还会影响
分隔、重音和时长。未来可选适配须锁引擎、数据、voice 和逐音段映射，不能让系统
英语 voice 猜读拼写。[官方许可](https://github.com/espeak-ng/espeak-ng#license-information)
明示 GPL v3 or later；当前没有安装或打包该引擎，也不据外进程调用推断分发合规。
