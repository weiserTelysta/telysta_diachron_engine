# Telysta Diachron Engine

[English README](./README.md)

**Telysta** 是一款采用 **GPL-3.0-or-later** 协议的离线优先、跨平台（Windows / macOS / Linux）架空语言创作工作台与交互式造语阅读器。

它的核心目标是：**让创作者能够持续数年地设计、修改、演化和使用一门人类可实现的架空语言，同时始终知道每个词从哪里来，每次修改影响了什么，以及已经完成的作品是否仍然成立。**

## 核心理念

- **三条正交时间线**：作者编辑修订（`ProjectRevision`）、世界观内语言历史阶段（`Lect` + `HistoricalStage`）与临时方案试验（`DesignVariant`）彻底分离，支持先写现代作品再倒推祖语、随时插入历史借词、无污染试跑替代规则。
- **阅读器即持续验证循环**：在正文与地名名录中直接设置“关注例句（Watched Passages）”，每次试改规则即时呈现实词、读音、约束偏差与同音碰撞，绝不静默改写已确认设定或已发布旧卷。
- **确定性离线架构**：零 IO 确定性 Rust 语言内核（`telysta-core`）、本地单文件 `.telysta` 存储（`telysta-storage`）与 Tauri v2 + Svelte 5 桌面工作台（`apps/desktop`），无需云端服务或 API key。
- **诚实的 L1–L4 能力边界**：按现象独立声明记录、生成、分析与解释能力，引擎边界绝不束缚创作自由。

## 工程与使用文档

- [`AGENTS.md`](./AGENTS.md) — 仓库开发契约与 `pstack` 执行剧本
- [`docs/PLAN.md`](./docs/PLAN.md) — 架构评审与工程施工总蓝图（v3.0 定稿）
- [`docs/TASKS.md`](./docs/TASKS.md) — 49 个工作包（`V01–M05`）与 34 项验收场景（`C01–C34`）活台账
- [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) — 模块职责、状态机、存储与安全契约
- [`docs/DESIGN_SYSTEM.md`](./docs/DESIGN_SYSTEM.md) — `TELYSTA / CAMELLIA` 视觉系统规范
- [`docs/guide/zh/README.md`](./docs/guide/zh/README.md) — 中文用户使用手册（Docs-as-Code 同步维护）
- [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md) — 品牌、字体与外部数据集独立许可账本

## 当前阶段

**当前维护分支 `v2/open-core` · 开发预览 · SQLite v3。** 从[快速上手](docs/guide/zh/01-quickstart.md)开始。[修复复验与仓库归档](docs/phase-3b-step-12/evidence/GATE1_RECHECK.md)记录文稿定位、候选核对、构词、界面与兼容边界。换版本前请独立备份，旧版 v3 回存可能丢失新配方。[v4 迁移提案](docs/ADR-0001-storage-v4-migration.md)尚未启用。早期原型保留在 `archive/alpha-v0.1`。

[近期文稿、出版与备份复验](docs/phase-3b-step-12/evidence/PRODUCTION_V3.md)记录了适用范围和恢复限制。请在 **版本 → 导出备份** 选择新文件名。

## 许可证

全仓采用 **`GPL-3.0-or-later`**。详见 [`LICENSE`](./LICENSE) 与 [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md)。
