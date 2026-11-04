---
document_type: governance-policy
decision_status: proposed
implementation_status: implemented
normative_scope: current
last_verified: 2026-10-25
owner: unassigned
reviewers: []
---

# Telysta 文档权威与阅读顺序

## 1. 分维度权威矩阵

仓库不使用一个总排序覆盖所有问题。先判断冲突属于哪个范围，再使用该范围的权威：

| 范围 | 权威来源 | 不得覆盖 |
|---|---|---|
| Agent 工作方式 | 当前用户指令；协作建议见 Agent Operating Model | 用户最新明确撤销的指令不恢复为门禁 |
| 持久化身份、writer、replay、插件边界和架构语义 | Accepted ADR | 用户目标与上级安全约束 |
| 当前领域不变量和 wire 合同 | Accepted current contract | 对应 Accepted ADR |
| 当前代码实际行为 | Code + tests | 不得把实现偏差自动升级为决定 |
| 某一旧/完整 Gate 是否通过 | 对应版本的 GateEvidence | 不能自动决定所有本地任务能否启动 |
| 当前队列、顺序和产品范围 | Product plan | Accepted ADR 与当前切片的技术约束 |
| 候选模型和研究依据 | Proposed ADR / research review | 不授权生产实现 |
| 历史背景 | Legacy documents | 不进入当前执行权威 |

发现冲突时执行：分类范围 → 找到该范围权威 → 记录偏差 → 修复实现或重新评审决定。
不得因为某份文档排在阅读列表前面，就推断它能覆盖另一范围的权威。

## 2. 核心变更阅读顺序

改变核心领域前依次阅读：

1. [当前状态](../STATUS.md)
2. [产品开发执行计划](../PRODUCT_DEVELOPMENT_PLAN.md)
3. [专业语言模拟器实施总计划](../LANGUAGE_SIMULATOR_PLAN.md)
4. [Current Architecture](../architecture/CURRENT.md)
5. [Target Architecture](../architecture/TARGET.md)
6. [Migration Map](../architecture/MIGRATION.md)
7. [Agent Operating Model](../AGENT_OPERATING_MODEL.md)
8. [ADR Index](./ADR_INDEX.md) 中相关 Accepted/Proposed 决定
9. 被修改领域的当前合同、migration 和测试

阅读 Proposed target 不等于获得实施授权。涉及持久化身份、replay 或 writer 的工作必须
遵循对应 Accepted ADR、领域验证及迁移安全边界。用户已撤销并删除旧根级
`AGENTS.md`；不得仅为满足文档检查重建它或继续将其视作有效指令。

2026-10-16 用户明确以独立 AI 替代人工/专家审批等待；该最新用户决定覆盖旧
文档的人力/专家/远端开发前置，统一落实在 [Agent 操作模型 §3.1](../AGENT_OPERATING_MODEL.md#31-用户授权的-ai-本地开发审阅2026-10-16)。
旧 GateEvidence 保留其政策下的历史结果；实际本地开发与真实发布/科学证据分开。

## 3. 当前执行权威

- 当前执行队列：[PRODUCT_DEVELOPMENT_PLAN.md](../PRODUCT_DEVELOPMENT_PLAN.md)
- 旧政策 Gate 结论（不作为当前预览统一开工门）：[G0A_GATE_EVIDENCE_2026-07-17.json](../G0A_GATE_EVIDENCE_2026-07-17.json)
- 当前实现地图：[CURRENT.md](../architecture/CURRENT.md)

2026-10-17 交付收敛后，旧 WBS 已归档，能力地图不再镜像当前队列。只改计划
不能接受 Proposed ADR 或取消持久化安全；D1–D2 纯内存预览不要求完整平台先实现。

## 4. 文档维护与历史恢复

只保留一个产品计划、一个实现地图、一个执行记录。新内容优先合并到已有文档；
只有独立持久化合同、架构决定或确需固定的研究报告才新增文件。不为每轮工作新建
计划、总结和复审报告。移动/删除前核对代码、测试、动态配置、schema 与来源引用，
迁入仍有效要求、修正链接，再删除旧文件；静态不可达本身不构成模块删除证据。

Current 只写当前实现；Target 写未实现目标；Migration 写兼容、损失和回退。
Accepted 表示决定已接受，不等于实现完成；Implemented 不等于已经批准。
能力声明须指向实现路径和实际验证命令，历史数量不得充当当前验证。
证据/基线保留日期、源提交、输入范围和限制；不能通过改文档掩盖实现偏差。

新规范文档使用 YAML front matter：`document_type`、`decision_status`、
`implementation_status`、`normative_scope`、`last_verified`。决定类另列 owner/
reviewers，证据类记录源提交。字段枚举与旧文豁免的唯一可执行定义见
[`scripts/docs_check.py`](../../scripts/docs_check.py) 的 `ALLOWED_METADATA`、
`REQUIRED_METADATA` 和 `LEGACY_METADATA_EXEMPTIONS`，不复制第二套枚举。
治理草案不能由作者自签 accepted；独立 AI 审阅规则见 Agent 模型。

生成 STATUS 仍来自旧 GateEvidence；不手改 passed/blocked，也不把旧远端/人力
条件升级为当前队列。schema、policy 与历史 evidence 保留原版本和真实结果。
文档检查继续校验链接、索引、元数据、格式常量、命令和证据一致性。

### 历史正文恢复

被删除的重复计划和旧 Python 开发说明通过 Git 恢复，不在工作树再复制一整份。
基准提交为 `e32601f70f0ddab5ea59bd637fc2360e7272d15e`；例如：

```bash
git show e32601f70f0ddab5ea59bd637fc2360e7272d15e:docs/development.md
git show e32601f70f0ddab5ea59bd637fc2360e7272d15e:docs/PRODUCT_DEVELOPMENT_PLAN.md
```

旧 ADR-001/002/003 位于该提交的 `docs/development.md`，不是新的 Accepted 决定。
删前工作树副本也保存在本地 `target/docs-consolidation-2026-10-17/before/`；该副本
包含最近精简的路线图、治理正文及曾复制的旧 WBS，不作为发布或实现证据。
具体信息去向与独立复核记录见 WORK_LOG。恢复历史材料不会恢复其开工权威。
