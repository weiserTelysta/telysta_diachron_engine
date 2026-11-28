---
document_type: index
decision_status: not-applicable
implementation_status: implemented
normative_scope: current
last_verified: 2026-11-06
---

# Telysta ADR Index

本索引汇总状态，不改变任何 ADR 的决定。状态以各 ADR 正文为准。

文档中的“等价决定”或“Accepted 替代”只允许指向本索引内具名、状态为
`Accepted`、正文显式声明 `supersedes/replaces ADR-xxx` 的 replacement ADR；该 ADR
必须附原决定逐条覆盖矩阵、迁移影响和不低于原决定的独立 reviewer 要求。会议结论、
issue、PR 描述或未登记草案不能替代指定 ADR。

ADR 接受与 Gate 放行采用两阶段证据：先由 review-evidence manifest 绑定决定正文、
subject hash 与 reviewer attestation，完成 ADR 接受；随后最终 GateEvidence 引用
Accepted ADR 和该 Gate 的其余完整证据。不得让同一份“passed GateEvidence”既成为
ADR 接受前置又成为接受 ADR 后才能生成的结果。

| ADR | 状态 | 作用 |
|---|---|---|
| [ADR-004](../adr/ADR-004-tauri-python-sidecar.md) | Superseded | 历史 Tauri + Python sidecar 方案 |
| [ADR-005](../adr/ADR-005-community-driven-language-simulation.md) | Proposed | 社区与使用驱动的下一阶段模拟背景 |
| [ADR-006](../adr/ADR-006-rust-native-core-python-research-bridge.md) | Accepted | Rust 生产权威、Python 研究边界 |
| [ADR-007](../adr/ADR-007-language-state-v3-change-event-ir.md) | Proposed umbrella | LanguageState v3、Change IR、Genesis 总提案 |
| [ADR-008](../adr/ADR-008-registry-bundle-domain-registries.md) | Proposed | RegistryBundle 与分域注册表 |
| [ADR-009](../adr/ADR-009-atomic-change-set-and-usage-observations.md) | Proposed | typed ChangeSet、UsageObservation 与 legacy boundary |
| [ADR-010](../adr/ADR-010-genesis-artifact-trust-boundary.md) | Proposed | VerifiedGenesisArtifact 信任边界 |
| [ADR-011](../adr/ADR-011-project-manifest-run-ledger-job-identity.md) | Accepted（AI 本地开发合同） | Project/Operation/Run/Job 身份和 lifecycle |
| [ADR-012](../adr/ADR-012-project-package-commit-authority.md) | Accepted（AI 本地开发合同） | 单 manifest 发布点、不可变对象图与 authority hash review profile |
| [ADR-013](../adr/ADR-013-rng-compatibility-and-distribution-versioning.md) | Accepted（AI 本地开发合同） | RNG/distribution/checkpoint 兼容 |
| [ADR-014](../adr/ADR-014-meaning-grammar-lexical-identity-realization-authority.md) | Proposed | Meaning/Grammar/Lexical Identity/Class/Realization 与正字法 base/投影权威边界 |
| [ADR-015](../adr/ADR-015-finite-language-project-delivery.md) | Accepted 有界设计（含 §10/§11/§12） | D3/D5-A、命名分支及三方对照已本地实现/验证；§12来源绑定确认/撤销、v3回放/恢复与客户端已独立AI审阅，本地验证完成 |
| [ADR-016](../adr/ADR-016-author-sound-design.md) | Accepted（独立AI设计审阅） | 作者音段/权重/词根构型、预设与显式配置根v4；内核/保存/应用/桌面已本地实现并独立复核，原生IPC/发行另取证 |
| [ADR-017](../adr/ADR-017-extensible-lexicon-and-word-formation.md) | Accepted（独立AI设计审阅） | 生产纯内核/名词句用/教程、v5保存/v7应用及有界Web桌面已实现并独立复核；原生IPC等另取证，不替代ADR-014 |
| [ADR-018](../adr/ADR-018-names-reference-and-short-scenes.md) | Accepted | 名字、指称、场景的有界正式 v6 保存与应用读 6/回 8 已实施并独立审阅。桌面及安装验证见 WORK_LOG，整个 ADR 仍在实施中 |

## 当前实施门

2026-10-16 用户授权开发审阅由独立 AI 替代人工/专家；有效开发模式与证据种类见
[Agent 操作模型 §3.1](../AGENT_OPERATING_MODEL.md#31-用户授权的-ai-本地开发审阅2026-10-16)。
ADR-011/012/013 与平台合同已完成独立 AI 接受，不自动证明其 writer/迁移/JobStore
已实现，也不将旧 G0A blocked 改为 passed。旧人工/远端等待不再阻止本地分片实现。

- ADR-006 已授权 Rust 原生生产核心和 Tauri 方向。
- ADR-015 基础及 §10 已由独立架构与语言学 AI 接受；其 §8 明确覆盖下述整体
  节点/旧开工门，仅在有限范围替代。writer、Linux故障恢复和两种结构方案已有
  本地实现/验证，实际接受字节、reviewers与状态恢复链记录于既有AI evidence；
  §11 命名分支和三方对照已经另获独立接受。Linux 原生验证范围见 WORK_LOG，发行和
  整个 G0B/umbrella 另有验收范围，实际队列只由产品计划维护。
- ADR-007/008/009/010/014 尚未共同授权 LanguageState v3、Genesis、typed ChangeSet、
  ProjectManifest、JobStore 或 target project package 的生产实现。
- ADR-011/012/013 已为 R1 本地分片提供设计接受；新持久化实现仍须版本化、实际故障/迁移验证与独立 AI 代码复审。
- G0B 的领域决定必须按 `ADR-008 → ADR-014 → ADR-009 → ADR-010 → ADR-007`
  完成独立评审并依次接受；每个节点可由本索引规则下的 Accepted replacement 占位，
  但 ADR-007 umbrella 节点不得从最终关闭条件中省略。
- ADR-009 的跨 Gate 前置是 ADR-011；ADR-010 的跨 Gate 前置是
  ADR-011/012/013。G0B 领域证据准备不以完整 G0A clean-baseline 证明为前置，但
  相关跨 Gate ADR 未 Accepted 时不得接受对应领域 ADR。即使领域 ADR 已接受，
  LanguageState v3 仍须等待 G1 + G0B。

## 早期内嵌决定的历史入口

ADR-001（Python/NumPy/PyO3 栈）已由 ADR-006 的 Rust 生产权威取代。
ADR-002（规则后端）与 ADR-003（语义图来源）是旧 Python 原型的未定方案，
不授权当前后端选择或意义模型；仍有效的研究问题并入能力地图 §12.1。
三份原文随已删除的旧开发说明保存在 Git，见[历史恢复入口](./AUTHORITY_ORDER.md#历史正文恢复)。
