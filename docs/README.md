---
document_type: index
decision_status: not-applicable
implementation_status: implemented
normative_scope: current
last_verified: 2026-11-28
---

# Telysta 文档入口

Telysta 是面向严肃世界观创作的本地架空语言工作台。日常只需要下面四个入口：

| 要了解什么 | 阅读入口 |
|---|---|
| 产品目标、交付范围、下一步 | [产品计划](./PRODUCT_DEVELOPMENT_PLAN.md) |
| 代码实际做到了什么 | [当前架构](./architecture/CURRENT.md) |
| 如何本地启动和验证 | [开发指南](./DEVELOPMENT_SETUP.md) |
| 最近改动、检查结果和断点 | [工作记录](./WORK_LOG.md) |

换系统接续请先读 [最新执行断点](./WORK_LOG.md) 和
[环境恢复步骤](./DEVELOPMENT_SETUP.md#跨系统恢复)。

Rust 词句、文本分析、typed 音变、语言说明与有限正式项目已接入本地客户端。
档案支持创建、重开、继续变化、拼写策略及来源/当前样例。
已有 SOV 黏着型与 SVO 分析型两种版本化创作方案，词句读音、分析与说明同源。
已可从保存修订创建/切换分支，各自继续音变与拼写并重开；同一意义可三方对照
当前支、比较支与最近共同祖先的词句/读音、词项和规则，并导出同版证据。
已新增音变/拼写保存前的工作样例影响预览，查看候选后再提交同一请求。
作者材料已可显式确认、撤销、保存重开；未决拼写不会自动获得词义/读音。
影响预览已分别比较来源分析、确认的词项/意义，并提示新增同形/同音伙伴。
声音偏好、可编辑预设、桌面参数及配置语言保存/重开已实现，并经独立AI本地复核。
生产纯内核现可扩充词项/义项、复合/派生、真实造句与同版教程；
新增词汇的v5正式保存/重放及新v7应用关系已实现并完成独立实施审阅，
真实stdio作者任务已验证；桌面词汇页面现已接入并通过本地Chromium任务，
该有界 Web 桌面片已获独立实施审阅接受。
专名、个体指称和有界短场景已接入正式保存、Rust 应用和桌面工作区。六组
Chromium 场景已验证。当前处于 D5 工程 Alpha，下一交付为可安装的 Linux 试用版。
更多语法与综合 REON、Lalox、Hymmnos 的同版教学手册仍在主体队列。
音系和实际词句读音仍是必需能力。
按用户最新要求，音频合成/试听/WAV 后置；已有基础合成试验保留，不阻塞主体开发。
Linux 原生调试版已验证建档、命名、两行场景、重开和同版 Markdown 下载。Debian 13
已有安装包候选，干净安装、安装后的恢复与作者试用仍待验收。当前保存保证限已测 Linux 本地范围。
基础设施按产品任务建设，对应关系见
[计划 §7.1](./PRODUCT_DEVELOPMENT_PLAN.md#71-基础设施由产品任务驱动)。
运行方式见 [桌面说明](../apps/desktop/README.md)。早期
[作者流程原型](../experiments/meaning-workbench/README.md)只保留为研究材料。

其余材料按需展开。合同和版本文件由代码、测试或迁移使用，不能因不常阅读而删除；
研究报告没有当前队列的权威。旧路线图/开发说明已合并，全文可从
[Git 历史恢复](./governance/AUTHORITY_ORDER.md#历史正文恢复)。

<details>
<summary>领域合同：修改格式、存储或算法时阅读</summary>

- [Foundation Model v1](./FOUNDATION_MODEL_V1.md)
- [LanguageState v2 与 v1 迁移](./LANGUAGE_STATE_V1.md)
- [Time Model v2 迁移](./TIME_MODEL_V2_MIGRATION.md)
- [确定性与随机流](./DETERMINISM_CONTRACT_V1.md)
- [项目事务](./PROJECT_RUNTIME_V1.md)
- [项目存储与恢复](./PROJECT_STORAGE_V1.md)
- [项目会话与桌面命令](./PROJECT_SESSION_V1.md)
- [Blueprint v2](./LANGUAGE_BLUEPRINT_V2.md)
- [数据与许可](./DATA_GOVERNANCE_V1.md)
- [平台目标合同](./PLATFORM_CONTRACT_PACK_V1.md)
- [有限项目词汇应用接口 v7](./architecture/FINITE_LEXICAL_APPLICATION.md)
- [名字、指称与短场景应用接口 v8（有界实施已独立接受）](./architecture/FINITE_REFERENCE_APPLICATION.md)
- [Operation/Job 接受合同](./PROJECT_OPERATION_JOB_CONTRACT_DRAFT.md)
- [ADR-011 规划 schema（非生产格式）](./ADR_011_SCHEMA_DRAFT_V1.json)
- [旧 Blueprint v1 迁移入口](./LANGUAGE_BLUEPRINT_V1.md)
- [旧 Canonical State](./CANONICAL_STATE_V1.md)
- [Legacy 事件覆盖](./LEGACY_EVENT_COVERAGE.md)

</details>

<details>
<summary>架构决定：Accepted 与 Proposed 分开阅读</summary>

- [ADR 索引与状态](./governance/ADR_INDEX.md)
- [ADR-004：旧 sidecar，已替代](./adr/ADR-004-tauri-python-sidecar.md)
- [ADR-005：社群模拟研究方向](./adr/ADR-005-community-driven-language-simulation.md)
- [ADR-006：Rust 唯一生产核心](./adr/ADR-006-rust-native-core-python-research-bridge.md)
- [ADR-007：State v3 总提案](./adr/ADR-007-language-state-v3-change-event-ir.md)
- [ADR-008：RegistryBundle](./adr/ADR-008-registry-bundle-domain-registries.md)
- [ADR-009：原子 ChangeSet](./adr/ADR-009-atomic-change-set-and-usage-observations.md)
- [ADR-010：Genesis 信任边界](./adr/ADR-010-genesis-artifact-trust-boundary.md)
- [ADR-011：项目、操作与任务身份](./adr/ADR-011-project-manifest-run-ledger-job-identity.md)
- [ADR-012：唯一发布点](./adr/ADR-012-project-package-commit-authority.md)
- [ADR-013：RNG 兼容](./adr/ADR-013-rng-compatibility-and-distribution-versioning.md)
- [ADR-014：意义、语法、词形与实现](./adr/ADR-014-meaning-grammar-lexical-identity-realization-authority.md)
- [ADR-015：有限语言的正式保存与两种结构方案（有界实现）](./adr/ADR-015-finite-language-project-delivery.md)
- [ADR-016：作者声音设计（Accepted；内核/保存/桌面已本地实现并复核）](./adr/ADR-016-author-sound-design.md)
- [ADR-017：可扩充词汇与构词（Accepted；保存/应用/薄Web桌面已本地实现并复核）](./adr/ADR-017-extensible-lexicon-and-word-formation.md)
- [ADR-018：专名、个体指称与短场景（保存和应用已复核，桌面已接入）](./adr/ADR-018-names-reference-and-short-scenes.md)

</details>

<details>
<summary>长期设计、研究和未关闭缺陷</summary>

- [长期领域能力地图](./LANGUAGE_SIMULATOR_PLAN.md)
- [目标架构](./architecture/TARGET.md) / [迁移边界](./architecture/MIGRATION.md)
- [规则与语言质量](./RULE_QUALITY_PLAN.md)
- [缺陷台账](./AUDIT_DEFECT_LEDGER_2026-07-18.md)
- [历史审计修正与 fixture 合同](./AUDIT_CORRECTION_PLAN_2026-07-18.md)
- [模块迁移矩阵](./MODULE_MIGRATION_MATRIX.md) / [代码清理规则](./CLEANUP_PLAN.md)
- [2026-07-14 路线研究](./research/RESEARCH_ROUTE_REVIEW_2026-07-14.md)
- [2026-07-18 语言学与架构审计](./research/LINGUISTIC_AND_ARCHITECTURE_AUDIT_2026-07-18.md)
- [2026-07-14 基线报告](./research/BASELINE_REPORT_2026-07-14.md)

</details>

<details>
<summary>协作规则、开发审阅与历史 Gate 证据</summary>

- [文档权威、维护规则与历史恢复](./governance/AUTHORITY_ORDER.md)
- [Agent 工作方式](./AGENT_OPERATING_MODEL.md) / [Skill allowlist](./SKILL_ALLOWLIST.md)
- [AI 开发接受记录](./evidence/AI_LOCAL_DEVELOPMENT_V1.json)
- [生成状态](./STATUS.md)：历史 G0A 当前决策为 `blocked`，不作为本地预览统一开工门。
- [旧 GateEvidence v3 记录](./G0A_GATE_EVIDENCE_2026-07-17.json)
- [Policy v2](./G0A_POLICY_V2.json) / [其 schema](./G0A_POLICY_V2.schema.json)
- [GateEvidence v3 合同](./governance/GATE_EVIDENCE_MODEL_V3.md) / [其 schema](./GATE_EVIDENCE_MANIFEST_V3.schema.json)
- [旧基线交接协议](./governance/G0A_REVIEW_AND_BASELINE_HANDOFF.md)
- [历史 GateEvidence v2 合同](./governance/GATE_EVIDENCE_MODEL_V2.md) / [其 schema](./GATE_EVIDENCE_MANIFEST_V2.schema.json)
- [历史 Policy v1](./G0A_POLICY_V1.json) / [历史 GateEvidence v1 schema](./GATE_EVIDENCE_MANIFEST_V1.schema.json)
- [已停用 CI 示例](./archive/ci-workflow-2026-10-16.yml)，仅供历史查阅，不能远端执行。

</details>
