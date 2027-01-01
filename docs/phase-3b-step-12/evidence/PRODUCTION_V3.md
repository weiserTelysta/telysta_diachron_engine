# 门禁 1 后的生产流程核查与 1201-R 对照

基线 `090c616`。本地七项通过，Rust 92 项、前端 79 项。[三端 CI](https://github.com/weiserTelysta/telysta_diachron_engine/actions/runs/53108854082) 已完成，适用审阅中“目前的工作大部分能够通过验收的话，继续顺着我们的蓝图和计划，向前推进我们的项目”的要求。本次据此继续现有生产线的可回退工作。前置历史见[修复复验](GATE1_RECHECK.md)。

## 1201-R 的实施口径

- 延续 [ADR-0001 R1](../../ADR-0001-storage-v4-migration.md)。新版迁移只在隔离副本上执行，旧项目留在原位，目标并列。v4 采用固定 `0x544C5953` 和扩展清单。候选保留原基点、过期状态和旧证据，新凭据另取。规则按旧 ID 有效顺序映射，重排不换身份，无法确定的历史不猜。只允许在 1204e 统一启用完整 v4。
- 当前 v3 旧写入者风险仍在。按可回退范围推进文稿定位、存储探测与备份，冻结上版 `090c616` 作为独立对照。保留旧客户端 `8873a49` 回存反例。用户没有单独签署整个 ADR、A08、F08 或 v4 激活。旧计划中的授权示例不计签名。本轮不触碰受保护区、作者项目、黄金预期、格式版本或发布物。
- 对应技术边界为 A04、3BR04/08、1202a–c 的 v3 路径。旧版阅读器复建与实测分别登记。临时工作不代替正式转换演习。

## 行为、反例与影响范围

作者修改正文后应能把失去定位的关注词重新指回原句，核对设定，备份并在另一位置重开。显式确认前不改变词义、出现身份、关注基线或已出版卷。

1. C08/C15/C22/C23。两处同名且身份不同，前缀插入非 BMP 字符后两者均失位。删除后只剩另一处已占用位置。正文已改而提交仍用旧修订号。入口为 WriterView、App 检查器、inlineSpans、既有 commit_operation → AppSession → ProjectStore，涉及 occurrences、revisions、operation_receipts 和撤销栈。无需新 DTO、表或迁移。关联设定、关注、E1、双语上手指南和输入法边界同验。
2. C13/C16/C19。备份目标就是项目、存在同名临时文件或旁文件、同秒两次写入、最后提交仅在 WAL。入口为 App 顶栏、export_backup、AppSession::export_backup、ProjectStore::export_standalone_backup、read_summary，覆盖独立恢复、锁、错误本地化与双语手册。模块移动和行为改变分开提交。
3. R10/R14。WAL 中页一和提交帧分离、未提交尾帧、更高版本藏在 WAL、不可读日志、外来 SQLite。入口为 schema、ProjectStore::open、SingleWriterLock、AppSession::open_project 与诊断。读取预算随页大小变化。原始数据库和旁文件在拒开前后对照。

### 文稿操作补查

3BR03 / A04 涉及 App、WriterView、idempotentSubmit、双语上手与设计令牌。编辑期间必须保住未保存的正文和原提交回执。反例为再点本段重置草稿、点另一段或拆分原文后错写、刷新失败后点取消清空凭据。先用真实 WebView 的第 1、2 段复现，后复跑同一操作。沿用当前 DTO 和消息边界。控件只过渡颜色，减少动态效果时取消按压缩放，焦点要能脱离阴影独立辨认。

### 交互复验与代码位置

借鉴 [Web Design Guidelines](https://github.com/vercel-labs/agent-skills/tree/main/skills/web-design-guidelines) 的可定位检查、[UI UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) 的反馈和易用性检查、[Jakub 的组件走查方法](https://github.com/jakubkrehel/skills)。延用 DESIGN_SYSTEM 和原 Svelte 组件。未安装全局插件，未引入另一套主题。行号对应 `090c616` 的 `apps/desktop/src/`。

| 位置 | 影响与处理 | 复验 |
| --- | --- | --- |
| `App.svelte:2486` | 再点本段或点其他段会清空未保存正文。保留未提交编辑、阻止覆盖与锁定状态取消 | 合成档第 1 段输入后两种操作均保留原文，取消后可编辑第 2 段 |
| `views/WriterView.svelte:270` | 编辑框缺少可访问名称和焦点交接 | 进入编辑时聚焦并有“编辑正文”名称。取消时回到原段按钮 |
| `App.svelte:1406` | 失位的绑定可以在未定位时清除待核状态 | 第 40 段改为“🌊 岬边的 aki 与海上的 aki。”，先选择第二个位置。保存前默认无选中。标量偏移 15 处为 aki，另一条只剩一处可选。撤销、重做通过。关注记录和 E1 相同 |
| `design-system/tokens.css:111`、`components/PhonologyPresetPicker.svelte:162` | 依赖阴影的焦点易受样式覆盖。空列表留白 | 独立描边和无预设说明。减少动态效果时过渡为 0，按钮无按压缩放 |

测试边界。上表文稿流程为隔离的 macOS Tauri WebView 和程序化输入。预设与定位控件另取生产组件及合成内容，通过 WebKit 在 1080、1279、1280、1440、1680 宽、700 高和 95/100/110% CSS 缩放跑 7 种场景。含同形词、无匹配、提交中、超长内容、260 处、英文、空预设。105 组未见横向溢出。核过 12 → 24 条、禁用、End、Esc、Enter 和减少动态效果。当前 macOS WebKit 默认 Tab 可能跳过非文本控件，Option+Tab 可到单选框。此处不等于完整工作台在所有分辨率、读屏、物理键盘、IME 或多屏实测。

### 出版卷操作补查

C10/C18/C24 的既有出版操作需要让按钮和实际创建的卷号一致，迅速重复点击只能执行一次，窄窗保留完整标题。反例为 E1 已存在仍显示发布 E1、非连续旧卷引发 ID 冲突、并发提交、1080 宽侧栏和卡片横向溢出。影响 App、EditionsView、editionFolio、双语文案、上手指南及前端单测。既有 publishEdition → publish_edition → ProjectStore::publish_edition 的返回值已给出完整冻结卷，无需修改 IPC、DDL 或历史记录。
