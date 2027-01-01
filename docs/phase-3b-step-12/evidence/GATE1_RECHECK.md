# 门禁 1 修复复验与工作台评审

**开发基线为 `v2/open-core`，主要修复截至 `657e82a`，含后续双语控件复测，SQLite 仍为 v3。** [原始交付](GATE1_3BR10_W3.md) · [独立复核和复现步骤](GATE1_REVIEW.md) · [台账](../../TASKS.md) · [迁移草案](../../ADR-0001-storage-v4-migration.md)

新版可以作为唯一维护分支。推荐在独立副本上试用造词、编辑、试演和核对。G1-01 至 G1-05 的具体反例已通过返修验证。G1-06 当前写入路径已加固，旧程序回存仍有丢失音系配方的风险。保留人工验收、格式决策和正式发布三个独立步骤。

## 修复与可重复验证

| 编号 | 复验结果 | 永久回归入口 |
|---|---|---|
| G1-01 · C08/C22/C23 | `f10873c` 删除重复的第二处后，原位置精确且边界有效的第一处保留，第二处保留历史关联并置为待核。移位歧义、词内子串、附加组合符号、删光、撤销重做、异次打开均覆盖。失效的拼写及读音约束均为 Unknown，未经确认不能采纳。 | [gate1_passages.rs](../../../crates/telysta-app/tests/gate1_passages.rs) |
| G1-02 · C12/C34 | `3cb4c0a` 与 `657e82a` 校验正式写入及生成。启用的 W2 拒绝 `r:0`、非法符号、七段固定序列、空模板、不可用的位置池。固定 `VC.CCV` 显示 2–2。按实际音库和簇长度编译位置池，预算只有一次时不误报概率空间已耗尽。另以历史种子 42 的十个词独立回归 v1。 | [gate1_recipes.rs](../../../crates/telysta-app/tests/gate1_recipes.rs) · [gate1_forge.test.ts](../../../apps/desktop/src/lib/gate1_forge.test.ts) |
| G1-03 · C12/C16/C17 | `329ba47` 批量填充后移除已入库的拼写。`commit_forge_root` 在会话锁内先查回执，随后检查词形、义项和新 ID，正式提交继续校验修订。相同请求重放返回同一修订。词典手动录入同形词仍可用。 | [gate1_adoption.rs](../../../crates/telysta-app/tests/gate1_adoption.rs) |
| G1-04 · C31 | `46d25e2` 前后端共用带 `kind` 的形成点合同。当前词条和示例分开，示例不再带出当前词条的来源与释义。空 IPA 留待补。试演未新增词条。 | [共用请求](../../../fixtures/contracts/formation.json) · [Rust](../../../crates/telysta-app/tests/gate1_formation.rs) · [TS](../../../apps/desktop/src/lib/phase_w3_preview.test.ts) |
| G1-05 · C21/C23 | `f10873c` 整词脱落显示 ∅，缺读音保持未知。`aki` 的关注在预览和采纳后均有 1 条提醒，空读音不参与同音配对。 | [gate1_passages.rs](../../../crates/telysta-app/tests/gate1_passages.rs) |
| G1-06 · C19 部分 | `3cb4c0a` 新版修改其他字段、停用已有配方后仍保留长度权重和配方内容。启用或已有配方时展示旧版回存警告。`8873a49` 可在保存音系时删除其不认识的 `wordShapeV2`。**切换版本前请在“版本”页导出独立备份，旧版只打开单独的测试副本。** 附加恢复演练用含 WAL 的 43 词合成档导出两份独立备份。将一份交给冻结旧版修改禁串，回存后配方消失。另一份用新版独立重开，长度 2 的权重 19、43 词和 E1 全部一致。 | [草稿往返测试](../../../apps/desktop/src/lib/gate1_forge.test.ts) · [后续兼容验收](../../ADR-0001-storage-v4-migration.md) |

修复防止复现所列错误。既往已错绑的同形词、已入库的异常音段和已被旧程序丢弃的数据没有被自动推断或改写。旧稿如有可疑记录，请对照原句、备份或旧卷确认。

## 桌面与使用体验

本机使用隔离 Tauri + WKWebView、合成档 42 词 / 40 段 / E1 一卷，以测试入口注入 DOM 事件并读取真实 IPC 回包，测试入口未进入生产构建。下列坐标取自同一 DOM 的 WebKit 布局复测，单位为 CSS 像素。1280×840 为外窗，内容区实测 1280×808。

- **载入风格**　`657e82a` 使用等高 36 px 选择框和应用按钮，风格名、音库规模与风格特征分层。1080×700 中文选择框与按钮纵坐标均为 161–197，菜单为 202–383。已验证打开、方向键、取消、末项、确认、点选、离焦、语言切换、95/100/110% 缩放抽查及应用到草稿。英文长标题经调整后未溢出。选择与应用后正式快照一致。
- **造词**　1080×700 下默认生成操作从约 y=1110 移至 y=342。固定配方合法时可采入 `asdra`，保留另一候选 `usdri`，E1 相同。非法权重和七段序列新增 0 词。三词批量填充后 `tao / ke / mib` 均从旧列表移除，无第四笔写入。另起一档连续单词采入，两次分别只新增一词。
- **词典**　五项左侧导航保持原顺序。1280 宽度下形态检查器由 300 调到约 371，方案组可换行，单选组支持方向键。初始目标为选中词。原生后缀 `akien`、前缀 `ental`、复合 `talmir` 可读。开启音变后 `aki + en` 在阶段初得到 `/agien/`，阶段末为 `/akien/`。空词缀 IPA 报待补。旧字符串参数作为负例继续被拒绝。英文派生表单在 1280 窗口曾将 300 px 容器撑至 396 px。成词时期与 IPA 解释改为单独的说明行后，1080 与 1280 下复验无横向溢出。方向键切回当前词时不继承示例整词例外。
- **仍需验证**　长范式仍有纵向滚动。原生脚本不能代表真实中文输入法、物理键盘、VoiceOver、物理关窗排空、拔屏、断电恢复或 Windows / Linux 桌面体验。建议让新作者完成“挑预设 → 试造 → 收词 → 写入同形正文 → 改规则 → 复核原句 → 复读 E1”，记录求助、误写与恢复时间。下一步优先让待核处能直接重新指定位置，再考虑扩展更多预设。形态持久化、完整概率历史演化、跨版本安全写入仍需单独验收。

选择框参考 [WAI 选择型组合框](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/examples/combobox-select-only/)，分段选择参考 [单选组键盘交互](https://www.w3.org/WAI/ARIA/apg/patterns/radio/)，紧凑控件参考 [WCAG 2.2 目标尺寸](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)。这里记录实际检查范围，不作无障碍合规声明。

## 复跑、仓库与回退

在 macOS arm64，Rust 1.88.0，Node 26.15.0 上，以下七条命令均退出 0。Rust 92 项、Vitest 27 个文件 79 项，Svelte 0 错误 0 警告。测试包含 Apa、第二语料、手册示例与原有回归。新反例直接涉及 C08/C12/C16/C17/C19/C21/C22/C23/C31/C34 的相应切片，全套场景签署见台账。

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo build --locked --offline -p telysta-desktop
cd apps/desktop
npm run check
npm test -- --run
npm run build
```

- 离线执行需已有依赖。CI 使用 `npm ci`、Node 22 及 Rust `--locked`。按提交查看[三平台工作流](https://github.com/weiserTelysta/telysta_diachron_engine/actions/workflows/ci.yml)。构建通过与桌面实机结果分开记录。
- 默认分支 `v2/open-core`。旧任务头 `a6989dc` 由 `archive/alpha-v0.1` 保留。七个历史开发分支有同名 `archive/codex/*` 标签。含独有工作的 `e32601f` 在 `archive/codex/operation-inputs-2026-10-16`，没有将旧架构整批合入。需要恢复时可用 `git branch recovery/legacy-inputs archive/codex/operation-inputs-2026-10-16` 在本地建立独立分支。
- 代码回退在单独分支按最新到最早逐笔 `git revert`，先退后续的双语构词表单调整，再依次退 `657e82a`、`329ba47`、`46d25e2`、`3cb4c0a`、`f10873c`。保留原档与新版本备份，先以合成档复验。代码回退无法修复已写入的数据。原 `A08`、门禁 1 和 Step 12 审批均由负责人独立裁定。
