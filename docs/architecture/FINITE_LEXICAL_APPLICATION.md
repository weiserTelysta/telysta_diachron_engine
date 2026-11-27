---
document_type: architecture-description
decision_status: not-applicable
implementation_status: verified
normative_scope: current
last_verified: 2026-11-06
---

# 有词汇扩展的有限项目应用接口

本页说明 ADR-017 的 Rust 应用实现和薄客户端接入方法。设计与持久化语义以
[ADR-017](../adr/ADR-017-extensible-lexicon-and-word-formation.md)为准；实际
检查及独立实施审阅见[工作记录](../WORK_LOG.md)。本接口已有 Rust 集成测试和
真实 stdio 作者任务，桌面词汇页已接入并经本地Chromium任务及独立实施审阅，
接受范围为有界Web流程，原生 IPC 仍待实际验证。

## 版本和写入路径

| 对象 | 当前版本/行为 |
|---|---|
| 新只读请求 | `telysta-finite-project-request.v5`，封闭字段，不写项目 |
| 完整应用响应 | `telysta-finite-project-response.v7`，内容在 `data.lexical` |
| 内嵌报告 | `telysta-lexical-project.v1` |
| 提交/打开/恢复 | 继续使用原 `telysta-finite-project-request.v1` envelope |
| 项目命令 | 实际启用词汇层后使用 `telysta-finite-command.v5` |

读协议版本不决定项目格式或当前 head 是否启用词汇层。新读请求可以检查尚未
启用的旧项目，返回 v7 投影，`writeContext.commandSchema` 仍是项目实际命令
版本；`lexicalEnabled` 表示当前 head 的真实状态。整个项目已升级为 v5 时，
切到启用前的分支也不降级写协议，但该 head 的 `lexicalEnabled` 为 false。
`hasCanonHistory` 独立表示确认历史，不能由命令版本或是否分支猜测。

启用、新词、增义项、样例和 canon 仍由 core 事务与 storage 的同一 writer
提交；无第二个保存入口。旧键精确重试返回原回执及当前完整投影。提交已成功
而派生投影失败时，回执、authority、上下文仍保留，不能把显示失败当作未提交。
无词汇扩展的旧请求/响应保持原版本和字段；有扩展项目不返回祖语组件冒充完整
语言。旧比较/影响接口在 v5 项目上返回完整 v7，仍保留旧 Meaning 输入类型。

## 封闭只读请求

所有 action 共用下面六个字段，使用真实打开结果中的 ID 和 authority：

```json
{
  "schemaVersion": "telysta-finite-project-request.v5",
  "projectRoot": "/absolute/path/to/language",
  "projectId": "telysta:project:example",
  "languageId": "telysta:language:example",
  "expectedAuthority": "replace-with-the-opened-authority-hash",
  "action": { "kind": "catalog" }
}
```

完整 typed 请求在访问文件之前解析，未知字段和重复字段拒绝；本 envelope
没有顶层 `query`。打开后核对 project/language 所有权和完整 authority，包含
语言 head 未变但 workspace/canon 已改变的情况。路径不存在不会创建项目。

| `action.kind` | 其余必需字段 | 返回内容 |
|---|---|---|
| `catalog` | 无 | 实际当前词典、完整范式、音段、选择项及 `enableSpec` |
| `inspectCanon` | 无 | 原文、当前分析、作者意图和完整决定日志 |
| `evaluate` | `head`, `input: SampleInput` | 指定真实 head 的生成/分析；保留原 typed 输入 |
| `previewFormation` | `expression: NominalExpr`, `number` | 临时构词形式/typed gap，不登记词项 |
| `compareBranches` | `otherBranch`, `meaning: LexicalMeaning` | 当前支、另一支与真实最近共同祖先的对照 |
| `previewChange` | `request: FiniteRequest`, `meaning: LexicalMeaning \| null` | 同一正式请求的纯候选和影响；`meaning` 字段不可省略 |
| `prepareNoun` | `stableKey`, `formation: Formation`, `label`, `definition` | Rust 派生 ID 后返回 `preparedCommand` |
| `prepareSense` | `stableKey`, `owner: LexemeRef`, `label`, `definition`, `animate` | Rust 派生义项 ID 后返回 `preparedCommand` |

`SampleInput`、引用、构词和意义的 wire 类型直接采用 core 的封闭 serde 类型，
不能用显示标签或拼写替代它们。`prepare*` 只是命令草稿：没有预留 ID、消费
容量、验证全部语义或接受事务。`stableKey` 为 1..128 字节 ASCII 字母、数字、
`-`、`_` 的非显示键；客户端不重写 EntityId 算法。

典型任务：读取 catalog → 显式提交 EnableLexicon（使用实际 `enableSpec`）→
准备命令 → 包进具有实际 branch/head/authority 和执行身份的 FiniteRequest →
`previewChange` → 提交**同一请求** → 打开确认。预览失败不得回退到另一组词形；
提交结果未知时保留原请求，通过原恢复/精确重试流程确定结果。

首次 EnableLexicon 也显式采用 command.v5，带实际 `expectedHistory`、
`expectedAuthority` 及 `expectedBranch`（未分支时为 `main`）；这一步是作者
选择升级，不能由一次 v7 catalog 读取隐式触发。其余既有项目操作继续采用
实际 `writeContext.commandSchema`，不能见到读响应 v7 就升级所有旧项目。

## 完整关系、来源和作者意图

`lexical.snapshot` 锁实际 head/state hash、启用状态、规则与拼写。
catalog 枚举 builtin 与当前所有新增 Sense，分别保留 owner、义项、标签、定义、
有生性和完整 SG/PL。四个已有谓词提供根、完整 PRS/PST 谓词短语；真实词界
由 core 计划给出。SVO 的 `ta V` 等不能截成一个词或先演变词干再添加标记。

每个 FormView 同时给 surface、phonemic、segmentation 和 typed word plan。
`collisionScope: registeredFullForms` 的同音/同形伙伴遍历全部已登记名词 SG/PL
及谓词 PRS/PST，保留不同数、时态、词类、owner 和 Sense 身份；它不是所有
可能构词表达的穷举。临时构词预览使用同一伙伴关系。整句是否唯一可读另由
实际完整分析器求值，不拿目标 Meaning 帮助分析或凭词条伙伴推定唯一。

`samples` 每行包含不可变 source、Rust 给出的 `sourceHash`、来源 head 的
`sourceView` 和当前 head 的 `currentView`。后续多义、音变或切支只改变当前
投影，不能改原拼写、原分析或来源 contract。确认界面使用 Rust 提供的 source
hash，不在 JavaScript 中重写 canonical JSON/hash。

canon 每项分别给 confirmation、sourceView、currentSource 和 intent。
原文未知时仍可有显式 Sense/意义意图；当前原文读不出来不等于意图已丢失，
当前有同音形式也不自动代表意图被确认。新义项跨支不存在或层未启用时返回
typed gap，不按同名/同 owner/同拼写替换，且不损坏全局来源或撤销日志。

旧 `MeaningRequest` 在未启用的旧 head 仍由旧实际关系求值；显式
`LexicalMeaningRequest` 则需要词汇层。即使它只引用 builtin，也不能偷偷转换
为旧请求消除 `LexicalLayerNotEnabled`。比较与影响报告保留真实输入类型。

## 对照、影响和教学导出

比较报告包含真实 LCA、三方 snapshot 和从祖先开始的实际修订路径，并枚举
三方义项的并集及四谓词完整范式。某一方不存在的新义项显示 gap，不自动引入。
修改预览只接受实际语言修改，使用 core 的纯 FiniteTransaction；包含完整候选
请求/hash/结果，不发布文件。样例、义项、谓词和 canon 的变化分别比较，整句
失去唯一读法属于 analysis 变化，不伪报不可变原文的拼写/读音被改写。

`manualMarkdown` 从同一已验证项目/当前 head 生成，含词典、构词/范式、实际
例句及独立读法，另列来源/当前、canon 意图和临时查询。没有样例时也有四条
经当前关系验证的教学句；未保存输入保留原值。作者 metadata 用动态 fence
保存，草稿、临时表达和已保存词条明确区分。启用前 head 导出真实旧关系的
教学材料；正式手册不带纯对象“尚未保存”的状态说明。

当前仍只有有限名词扩展和四谓词/简单陈述句。两方案都有独立否定词 `nu`，
SVO 另有独立 PL/PST；完整助动词支持、非限定形式选择、否定作用域/复句和
非线性实现按[产品计划 §1.6](../PRODUCT_DEVELOPMENT_PLAN.md#16-语法不能由词序或单一形态类型代替2026-11-04用户澄清)
继续扩充。词序不决定形态或否定机制。三份参考的完整综合教程尚未交付。

## 可运行验证

```sh
cargo +1.88.0 build --locked -p telysta-application --example finite_project
.venv/bin/python -I scripts/check_lexical_application.py
cargo +1.88.0 test --locked -p telysta-application --test lexical_application
```

stdlib 验证脚本只驱动实际 Rust stdio，不生成语言、派生 ID 或充当 writer。
覆盖两 profile × 两拼写模式的创建/启用/造词/预览/生成/分析/样例/canon/多义/
旧支缺席/精确重试/重开/手册，产物保存在新建的 target 子目录。它证明该适配器
上的任务结果，不能证明浏览器、原生 IPC、跨平台或实际作者教学效果。

## 桌面作者流程

打开已有项目后，显式预览并确认启用词汇扩展；旧项目的只读catalog不升级格式。
v7项目使用完整词汇工作区，旧固定词表composer不参与新词查询。词条可选择
当前音段读音、材料复合或参与者名词化，也可为已有owner新增义项；draft由Rust
派生ID并纯预览，确认才走原durable pending writer。当前名词表达可直接用于
主宾语；数量、时态和否定仍由所选实际语法实现。

只读结果绑定实际project/language/authority/head及一次UI会话；新查询不覆盖
正式状态。输入事件、直接改值、同根重开或切支都使旧候选/读法/导出失效。
丢失提交响应后重载保留原JSON，再次发送同一请求。已确认保存但显示失败时
清除已确认pending，关闭旧视图并提示重开，避免伪造第二次新键保存。

新页面另有来源/当前分析与作者意图、确认/撤销日志、完整SG/PL及PRS/PST、
三方实际LCA对照和Markdown导出。缺层或缺义项支显示gap，仍可撤销全局确认。
`scripts/check_lexical_browser.py`使用实际Rust stdio桥接验证四种profile/配置
组合、两拼写模式、原请求重试和迟到/输入保护；它是页面检查，不是Tauri IPC。
同名同形的义项选择同时给定义摘要和纯显示目录序号，选中后列完整定义及真实
身份/来源；owner列全部所属义项。选项值始终是实际Ref，目录序号不保存为身份。
独立审阅已用真实双义项反例关闭此P2并建议接受最终Web切片；v1和v2的具体
执行范围分别记录，不沿用Rust应用层接受，也不称原生IPC已经覆盖。
