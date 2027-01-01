# 门禁 1 增补复验报告 · 阶段 A（`3BR10–3BR14`）与阶段 B（`W1–W3-Preview`）

> 本文作为 [`3BR09.md`](3BR09.md) 的增补证据，记录按已批准 [门禁 1 施工范围](../../TASKS.md#repair-step12) 执行的阶段 A（外部复核 `R-Lock`、`U01–U11`、`P01–P03` 全量清零）与阶段 B（`W1` `1–6` 音节放开、`W2` 向后兼容 `v2` 音位配列与簇权重、`W3-Preview` 零写库只读构词与形态实验室）的逐项实测结果、全部 7 项 `--locked` 公共门禁、真实无头 WebKit 双视口实测、未跑项与回退路径。
>
> **止步边界**：本轮生产 SQLite 始终保持 **`v3`**（`SUPPORTED_SCHEMA_VERSION = 3`），零表迁移；提交本证据并交付门禁 1 审核后**严格停止**，绝不自行进入 `1201-R` / `1202a–1205c` / `Step 13A`，绝不执行 `git push` 或代签任何负责人签收位。

---

> 后续独立测试见 [门禁 1 复核](GATE1_REVIEW.md)。本页记录交付时状态，包含模拟 IPC 的结果。后续三端 CI 已运行。旧版回存可能丢失新配方，禁止用代码回退代替数据恢复。

## 1. 身份、提交链与边界确认

| 字段 | 记录 |
|---|---|
| 分支与基线 | 分支：`v2/open-core`；远端基线：`c24cde3`；前序 `3BR09` 基点：`8873a49`；本次受测源码 `HEAD`：**`fc785b9`** |
| 生产存储版本 | `crates/telysta-storage/src/schema.rs:9` → `pub const SUPPORTED_SCHEMA_VERSION: u32 = 3;`（**零 Schema 变更**） |
| 受保护范围与黄金断言 | ① `references/` 全程零读取、零列举、零修改、零 `git status`；② 作者实档零接触；③ `git diff c24cde3..HEAD -- fixtures/validation crates/telysta-core/tests/apa_golden.rs crates/telysta-core/tests/second_corpus_gate1.rs crates/telysta-core/tests/docs_examples.rs` **为空**（零修改黄金断言）；④ 未执行 `git push` / 发布；⑤ 负责人未提交修订（`docs/ARCHITECTURE.md`、`docs/ADR-0001-storage-v4-migration.md`、`docs/phase-3b-step-12/*`）原样保留 |
| 工具链与平台 | macOS Darwin 25.6.0 (`arm64`)；`rustc 1.88.0`、`cargo 1.88.0`、`Node v26.15.0`、`Vitest 3.2.7`、`Vite 6.4.6`、Playwright `webkit-2359` |

### 1.1 新增聚焦提交链（`8873a49..fc785b9`，共 8 笔）

| 阶段 / 卡号 | 提交 SHA | 覆盖编号 | 核心交付摘要 |
|---|---|---|---|
| 阶段 A · `3BR10` | `bd3269d` | `R-Lock`, `U03`, `P03` | 同步提交 `Cargo.lock`（全部 `--locked` 门禁打通）；严格音变解析器拒绝多 `->` / 多 `/` / 多 `_` / 保留符 / 混排 `0`；`apply_bounded` 预分配预算守卫；`ReportRegistry` `VecDeque` 严格 FIFO 淘汰 |
| 阶段 A · `3BR11` | `e7cc6df` | `U01`, `U02`, `U10`, `P02`, 空 `reportId` | 清除可视化默认静默回填（空字段保空并报明晰双语诊断）；平行/异常规则自动锁定简易控件（切换前弹出改前/改后对比确认，取消保原文）；Tab 聚焦+光标选区插音+IME 守卫；150ms 项目试算防抖且忽略语言切换；空 `reportId` 禁采 |
| 阶段 A · `3BR12` | `a590697` | `U04`, `U05`, `U08` | 词典猜音来源追踪（`aki→mora` 清除旧自动猜音、保护手工 IPA、丢弃迟到乱序回包）；文稿内容语言与 UI 语言解耦、零匹配仅存纯正文（不造地名）、双同形显式选区与可选所指（默认无）；释义空查一键切换拼写检索 |
| 阶段 A · `3BR13` | `91fe808` | `U06`, `U11` | 音系草稿提升至项目会话（跨提交/跨页不丢失、预设仅改草稿、空模板显式报错不回落 `CV`、候选批次带音系摘要并在过期时锁采）；试词板拼写模式保留内部空格（`"Aki Mora"`）与 IPA 模式正字法确认 |
| 阶段 A · `3BR14` | `d7f7d26` | `P01`, `U07`, `U09` | 同音碰撞统计升级为 $O(m \log k)$ `BTreeMap` + `u64` 防溢出（`1000+` 随机与边界同构等价 + 8k 集中合流验证）；共同底层溯源对齐（`trace_underlying_origins` / `compute_underlying_changed_indices` + `alignFormalAVsCandidateB`，修正删插移位误标）；音变筛选/页码/展开行会话保活 |
| 阶段 B · `W1–W2` | `68d9d48` | `W1`, `W2` | 开放 `1–6` 音节显式校验（拒绝 `0–2`/`3–2`/`7–7`/空模板）；`PhonologyProfile` 向后兼容可选 `word_shape_v2`（`O/N/K` 辅音簇与权重、`fixed_syllable_sequence`、音段边界禁配 vs 拼写禁串、`VC.CCV` 稳定产出 `as·tra`、长度分布与过滤原因统计、保持 `v1` `seed=42` 零漂移） |
| 阶段 B · `W3-Preview` | `296bd8e` | `W3-Preview`, `C31` | 零 IO 纯只读形态与构词内核（`telysta-core::morphology`）及只读 IPC（`preview_word_formation`、`preview_inflection_paradigm`，`preview_new_lexeme_count == 0` 零写库）；词典右侧检查器嵌入「构词与词形（试演）」页签（保留 5 项左侧导航不变）；同语言并存黏着/融合/混合名词与动词 `mir-ta-mi-n`/`mir-om`，完整匹配 `05-词形样例.tsv` 全部 12 格，验证 `C31` 古期 `ati→at`/`atim→atim` 与后成 `ati→ati` |
| 门禁前修复 & 手册同步 | `fc785b9` | WebKit 实测缺陷 + Docs-as-Code | 真实无头 WebKit 探针捕获 `RuleBuilder.svelte` `$effect` 自触发循环（`effect_update_depth_exceeded`），以 `untrack` 彻底根治；同步更新 `docs/guide/{zh,en}/01-quickstart.md` |

---

## 2. 七项公共门禁实测结果（`HEAD @ fc785b9`）

| 门禁 | 实际执行命令 | 退出码 | 实测结果 |
|---|---|---|---|
| 1. Svelte 类型检查 | `cd apps/desktop && npm run check` | `0` | **`0 errors and 0 warnings`** |
| 2. 前端单测 | `cd apps/desktop && npm test -- --run` | `0` | **26 test files, 76 passed, 0 failed**（新增 `phase3br11/12/13/14.test.ts`、`phase_w1_w2.test.ts`、`phase_w3_preview.test.ts`） |
| 3. 前端生产构建 | `cd apps/desktop && npm run build` | `0` | `167 modules transformed`（`index-B2vqDBSg.js 362.94 kB`, `index-Dy5OAJ2F.css 75.49 kB`） |
| 4. Rust 格式检查 | `cargo fmt --all --check` | `0` | 零格式差异 |
| 5. Rust Clippy 严审 | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | 全工作区零告警 |
| 6. Rust 全量测试（锁定） | `cargo test --workspace --locked` | `0` | **84 passed, 0 failed, 0 ignored**（`telysta-app` 42 + `telysta-core` 25 + `telysta-data` 2 + `telysta-desktop` 3 + `telysta-storage` 12 = 84；含 `apa_golden` 6/6、`second_corpus_gate1` 1/1、`docs_examples` 1/1、`aki_story_contract` 3/3、`phase3br09_reverify` 1/1、`phase3br10_strict_parser` 4/4、`phase3br14_homophony_align` 2/2、`phonology_w1_w2` 2/2、`morphology_w3_preview` 5/5） |
| 7. 桌面端构建（锁定） | `cargo build -p telysta-desktop --locked` | `0` | `telysta-desktop v0.2.0-dev` 编译通过 |

---

## 3. 真实无头 Playwright WebKit 实测（`webkit-2359`，模拟 IPC）

1. **新增 Gate 1 交互回归（`1080×700` 与 `1280×840` 双视口，零 `pageerror`）**：
   - `W3-Preview`：`talen` 黏着式（`∅+∅` / `talenritu`）、融合式（`talena` / `talenis`）、混合式（`telen` / `telentu`）、矩阵 ↔ 槽位切换、以及 `tal + -en → talen`（`tal-en`）均显 `新增词条: 0` 且零报错；
   - `U08`：释义模式搜索 `aki` 返回 0 条后展示一键 `按拼写查「aki」` 按钮，点击后立刻切至精确拼写并显示 `aki` 行；
   - `W1–W2`：造语台最少/最多音节下拉完整列出 `1,2,3,4,5,6`；点击 `载入 as·tra (VC.CCV) 配方` 启用 `v2` 并展示 `as·tra` 音节分点与音节分布徽章；
   - `U01` / `U02`：音变清空目标框保持为空不回填 `p`；输入平行规则 `k,g -> t͡ʃ,d͡ʒ / * _ i,e` 触发锁定提示，点击 `切回简易向导…` 弹出前后对比框，点 `取消` 完整保留原始 DSL；
   - `U05`：文稿输入含双处 `aki` 的正文弹出 2 个显式位置选择按钮；输入正文不存在词形弹出纯正文提示框。
2. **前序 `3BR08` 回归复跑（`1080×700`，零退化）**：
   - `zh-CN review` 5 行、`zh-CN diverged` 4 行、`en review` 5 行、`en diverged` **4 行**（较之前 3 行更宽裕）；
   - 抽屉 `inert` + `Esc`、`95/100/110%` 缩放、词典直达第 40 段第 2 处 `aki`（`top=407..438`）并返回恢复筛选 `"岬角"` + 选中行、术语弹窗 IME `Esc` 守卫全部通过。

---

## 4. 未运行项与回退路径

- **未运行项（明确登记，不代签）**：
  1. 远端 GitHub Actions 3-OS（macOS / Windows / Linux）`--locked` 同 SHA CI（本轮禁 `git push`，待负责人批准推送后触发）；
  2. Windows / Linux 实机安装与文件系统故障测试（留待获批推送 CI 及 `1205c`）；
  3. macOS 原生桌面进程真键盘中文 IME 组合态、物理 `Cmd+Q` 关窗与真实多屏拔插（按计划并入 `1205c`）；
  4. `Step 12`（`1201-R` → `1202a–1205c`）`v4` 迁移与 `F1–F6` 断电中止演练（待门禁 1 书面裁定后启动）。
- **最小回退路径**：
  - 全部 8 笔提交均严格保持 SQLite `v3`（`WordShapeRecipeV2` 使用 `#[serde(default)]` 向后兼容现有 `phonology_profile.profile_json`，`W3-Preview` 为纯零写库只读预览）；
  - 可按单卡 `git revert <sha>` 回退，或整段 `git revert --no-edit 8873a49..fc785b9` 仅让代码回到 `3BR09`（`8873a49`），但旧写入者可能丢失新字段。

---

## 5. 门禁 1 负责人裁定位（严禁代理代签）

- **阶段 A（`3BR10–3BR14`）+ 阶段 B（`W1–W3-Preview`）验收结论**：待负责人填写
- **是否批准 `git push` 触发三端 `--locked` CI**：待负责人填写
- **是否批准 `ADR-0001 R1` 并授权启动 `Step 12`（`1201-R` → `1205c`）**：待负责人填写
