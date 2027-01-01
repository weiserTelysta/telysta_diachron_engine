# Telysta v3.0 · 技术边界与核心契约（`ARCHITECTURE.md`）

> **原则**：本文档约束模块职责、写入/预览/存储行为与安全基线。具体的 SQLite 表索引、缓存结构和类型生成器可在满足全部验收场景（`C01–C34`）的前提下随实证替换，绝不将工具选型伪装为不可逆格式。

---

> **当前实施边界**　以下分层包含规划目标。当前形态实验室只读，词形矩阵、派生与复合均可试演。形成点与历史事件共用带 `kind` 的对象。造语台采用专用 `commit_forge_root` 校验新词，词典仍允许手工同形词。v3 旧客户端保存音系可能丢失新配方。详见[门禁复验](phase-3b-step-12/evidence/GATE1_RECHECK.md)。

[`14P0` 概率与伴随变化](LINKED_CHANGES.md) 是主音变编辑器的只读扩展。第一轮引用当前主规则，后续轮次使用上一轮的实际输出。`preview_linked_changes` 直接调用 `telysta_core::linked::preview`，无项目句柄、无写入权限、无采纳凭据。主与伴随共用同一处匹配。`linked-v1` 按稳定轮次键区分随机流。论文只为可选路径提供依据，不向随机源注入权重。正式规则、存档与历史重放保持原契约。

[工作台分层计划](WORKSTATION.md)明确项目壳、导航回程、页面查询与写入的职责。改造阶段以现有 API 为界。视图可以按任务隐藏输入选项，严禁隐藏风险状态或用失效结果授权写入。

## 一、Workspace 分层与依赖方向

```text
apps/desktop (Tauri v2 + Svelte 5 + TypeScript + Vite SPA + Paraglide JS)
       ↓  IPC (视口分页 + 摘要，类型自动同步)
crates/telysta-app (草稿/预览/采纳/取消/双作用域撤销/干跑导入/公开副本导出)
       ├── crates/telysta-core    (零 IO、100% 确定性开放语言内核)
       ├── crates/telysta-storage (单文件 .telysta SQLite、锁、迁移、备份、快照)
       └── crates/telysta-data    (经许可审计的只读外部目录元数据与参考表)
```

| Crate | 核心职责 | 严禁越界行为 |
|---|---|---|
| `telysta-core` | 音段、词项/义项/所指、三正交时间线、`TimelineConstraintGraph`、音变与形态推导、`StepCorrespondence`、四分作者选择、阅读器锚点模型、可控词根草稿板、结构化 `DiagnosticCode` | 禁止文件/网络 IO；禁止读取系统时间、文件路径或 UI 语种推断语言学语义；查询禁止写状态。 |
| `telysta-app` | 编排工作草稿、预览任务（支持取消与过期淘汰）、幂等采纳提交、双作用域撤销、安全 TSV/CSV 导入、公开副本裁剪与 Markdown/HTML/CLDF 导出 | 写入必须校验 `expected_revision` 与 `operation_id`；迟到/过时预览绝不可覆盖新稿。 |
| `telysta-storage` | 管理 `.telysta` SQLite 持久化、跨平台单写者锁、版本化迁移（先备份副本验证再替换）、`PASSIVE` checkpoint 与 `VACUUM INTO` 原子单文件快照 | 禁止猜测降级未知新格式；删去搜索派生索引后必须能完整重建；备份须支持另址无旁文件重开。 |
| `telysta-data` | 承载 CLTS 转写表与双语基础概念提示表的版本、出处与独立许可 | 目录升级绝不得静默改写作者已定义的音位或词义。 |
| `apps/desktop` | Tauri 窗口安全边界 + Svelte 5 界面呈现 + Paraglide 中英渲染 | 界面严禁另算语言学语义；历史出版稿禁止串用工作稿缓存；无未授权远程请求。 |

---

## 二、五态状态机与写入契约

1. **五种状态**：`WorkingDraft`（2s 停输 / 15s 持续输入自动保存草稿，写盘成功才显示“已保存”）、`CandidatePreview`（绑定基点修订与输入摘要，过期即失效）、`FormalRevision`（作者显式采纳的权威修订）、`EnginePrediction`（可重建派生结果）、`PublishedEdition`（作者发布的不可变版本）。
2. **幂等与防重（C16）**：采纳、导入、传播命令必须携带 `(operation_id, input_digest, expected_revision)`。相同请求重试返回原回执；同 `operation_id` 换内容直接报错拒绝；提交成功但 UI 刷新失败必须明确告知“已保存”。
3. **双作用域撤销（C18 / C34）**：
   - 编辑器内文本/未采纳草稿编辑走局部缓冲撤销；
   - 正式修订撤销限定当前会话最近 50 组（批量导入为 1 组）；已被出版物引用或已被子语分叉的修订**不可物理抹除**，只生成显式补偿新修订；撤销永不跨分支联动。

---

## 三、一次规则预览的最小契约（Preview Contract）

- **请求必须显式提供**：`project_id`、`base_revision_id`、`draft_version`、`candidate_id`、`lect_id`、`stage_id`、`rule_order`、`target_scope`（关注例句 / 词典子集 / 全量）、`resource_budget`（最大步数/候选数/时长）。
- **响应必须回传**：对应请求标识与基点（供前端丢弃迟到响应）、`changed_count`、`unchanged_count`、`unknown_count`、`unchecked_count`、`truncation_reason`、视口分页差异条目（含原文定位与步进原因）、以及可取消任务 ID。
- **语义确定性**：相同语义输入、规则版本、数据包、规范化规则与 RNG 版本必得同一语义结果；切换 UI 语种仅重做呈现，绝不改变推导结果（C21）。

---

## 四、持久化、搜索、安全与性能基线

> **拟议变更**见 [ADR-0001 R1](ADR-0001-storage-v4-migration.md) 和 [补修与迁移计划](phase-3b-step-12/README.md)。现行存档为 v3。提案将普通导出与非覆盖迁移备份分开，拟从 1204e 起统一启用完整 v4；在此之前，隔离试验不构成产品格式承诺。

1. **SQLite 跨平台锁与快照（C13 / C16 / C17 / C19）**：
   - 结合独立锁文件与 SQLite `BEGIN IMMEDIATE` 实现 macOS / Linux / Windows 单写者控制；第二实例降级为只读或提示退出；
   - 运行期默认使用 `PRAGMA wal_checkpoint(PASSIVE)`（不卡顿读者）；关闭与显式封存无读者时尝试 `TRUNCATE`；
   - 独立单文件导出采用 `VACUUM INTO temp_file` → 完整性校验 → 平台安全原子替换（特别验证 Windows 文件句柄释放）；
   - 长期留档保留最近 7 个日快照 + 4 个周快照（可配置上限，清理前确认有可用副本）。
2. **三类检索语义（C25）**：
   - 字面检索（保留原文 Unicode，显式声明大小写/归一化规则）；
   - 释义包含检索（支持 1–2 字中文子串如“海”命中“外海/古海港”，不因 `trigram` 长度下限漏查）；
   - 自定义音段检索（按项目音系切分规则解析复合音段如 `t͡ʃ`）。
3. **公开发布双检查与安全基线（C11 / C28）**：
   - 从空白公开副本逐项装入授权字段，使用独有私密哨兵标记做自动化防泄露检测；
   - Tauri 最小 capability + 严格 CSP；HTML 导出严格遵循 OWASP 上下文编码（纯 `textContent` 构建 DOM，JSON 严格转义 `</script>`，禁脚本时正文完整可读，零外部网络请求）；
   - 限制导入文件体积、规则步数与解析深度；报错不泄露本机绝对路径。
4. **三档校准工作负载**：
   - 日常写作：`1k` 词 / `1` 变体 / `10` 规则 / `2k` 出现 / `20` 修订；
   - 语族项目：`10k` 词 / `3` 变体 / `50` 规则 / `30k` 出现 / `100` 修订；
   - 压力样本：`50k` 词 / `5` 变体 / `100` 规则 / `150k` 出现 / `300` 修订；
   - 试定体验目标（中档参考机校准）：点词 `p95 ≤ 100ms`、搜索首屏 `p95 ≤ 200ms`、长任务 `≤ 1s` 呈进度且取消无残片。
