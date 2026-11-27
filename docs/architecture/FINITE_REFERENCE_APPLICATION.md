---
document_type: architecture-description
decision_status: not-applicable
implementation_status: verified
normative_scope: current
last_verified: 2026-11-07
---

# 名字、指称与短场景的完整应用接口

本页对应[ADR-018](../adr/ADR-018-names-reference-and-short-scenes.md)的应用片。
core/storage有界v6 writer已独立接受；read6/response8现已接入Rust应用，
本片本地检查与独立实施审阅已完成，接受记录见ADR-018 §13。桌面场景页、原生IPC与完整综合教程
仍待交付，不能从保存层或本接口的测试推导完成。

## 版本及写入

| 对象 | 行为 |
|---|---|
| 完整只读请求 | `telysta-finite-project-request.v6` |
| 完整应用响应 | `telysta-finite-project-response.v8`，主要内容在`data.reference` |
| 内嵌项目报告 | `telysta-reference-project.v1` |
| 打开、提交、恢复 | 原request.v1 envelope；v6项目自动返回完整response8 |
| 持久化命令 | 实际`writeContext.commandSchema`；显式首升使用command6 |

读6/响应8不隐式升级项目。报告分别给全局`isReferenceFormat`、当前head的
`referenceEnabled`/`lexicalEnabled`及`hasCanonHistory`。world-first项目可以
已经是格式6但尚无语言层；旧分支也不降低全局写协议。旧lexical-only读5和
基础音频接口继续拒绝格式6，避免不完整投影。旧控制接口的Meaning查询在
格式6上使用完整关系；未升级项目的旧响应版本/字段保持。

正式提交仍走同一core事务与storage writer，不接收缓存Project/SourceRecord/
求值/回执。command6不能创建新根，目标必须是已有项目；缺失目录不会因该
修改命令被创建。精确旧键返回原回执和当前完整项目；提交已确认后投影失败
仍保留回执与`projectionError`，不能据显示失败重复创建意图。

## 封闭只读请求

```json
{
  "schemaVersion": "telysta-finite-project-request.v6",
  "projectRoot": "/absolute/path/to/project",
  "projectId": "telysta:project:example",
  "languageId": "telysta:language:example",
  "expectedAuthority": "replace-with-the-opened-authority-hash",
  "action": { "kind": "catalog" }
}
```

上例ID/hash须使用实际打开结果；没有顶层`query`。完整typed解析及候选请求
基本验证先于文件访问；未知/重复字段、应为nullable但被省略的字段拒绝。
打开后匹配project/language和完整authority，角色资料或canon变更即使不改语言
head也会使旧查询失效。只读缺失路径不创建目录，候选不发布对象或修改文件。

| action | 必需字段 | 结果 |
|---|---|---|
| catalog / inspectCanon | 无 | 当前完整词典、资料/场景、来源和确认 |
| evaluate | head, input: SampleInput | 未保存输入在实际head的完整生成/分析 |
| evaluateSource | head, sourceId | 从真实工作样例/Scene池取来源，并使用原Context |
| inspectScene | id, revision: SceneRevisionId或null | 当前或指定真实历史场景，旧行来源仍可查 |
| compareBranches | otherBranch, input: SampleInput | 同一原typed输入的当前/另一支/真实LCA对照 |
| previewChange | request: FiniteRequest, witness: SampleInput或null | 同一全部typed修改的纯候选及影响 |
| previewFormation | expression: NominalExpr, number | 临时构词和完整词形伙伴，不登记词项 |
| prepareNoun | stableKey, formation, label, definition | Rust派生词项/义项ID的命令草稿 |
| prepareSense | stableKey, owner, label, definition, animate | 新义项草稿 |
| prepareName | stableKey, formation: NameFormation, animate, label, definition | 专名草稿，不附送普通Sense |
| prepareReferent | stableKey, label, definition | 独立世界个体声明草稿 |
| prepareScene | stableKey, expectedRevision或null, label, annotation, lines | Scene/Line身份由Rust factory派生 |
| prepareEnableReference | pronouns: PairDraft或null | 显式启用草稿，要求实际词汇head |
| prepareDeicticWords | pair: PairDraft或null | fresh词对或显式禁用的草稿 |

所有`prepare*`都只返回`preparedCommand`，不预留ID/容量、不保证候选通过。
stableKey是1..128 ASCII字母/数字/`-`/`_`的非显示键。PairDraft中speaker与
addressee分别给`stableKey, phones, animate`；无默认mi/ti，也不从SOV/SVO插入
代词。Scene行草稿给`stableKey`及core闭集`source`：NewSceneSource或真实旧
sourceId/hash。没有Line标签推导身份或缓存来源导入路径。

作者流程为：打开/读catalog → 显式必要启用 → 准备命令 → 绑定实际authority/
head/activeBranch的FiniteRequest → 查看previewChange → 提交同一请求 → 重开。
结果未知时继续原pending/recovery/准确重试，不能替换key。普通造词/样例/
canon等在格式6旧支上仍用command6；读8不是所有旧项目自动用command6的依据。

## 完整关系与两条历史轴

catalog的`lexicalComponent`保留普通词项/义项与完整SG/PL、谓词PRS/PST；names
和deicticWords另列当前真实形式。伙伴关系统一遍历普通名词、完整谓词短语、
专名及当前代词；退役代词只保留历史形成证据，不当作当前读法。伙伴集合是
已登记完整形式，并不穷举生产式或单凭同音断定句子歧义。

每个EvaluationView包含实际snapshot、原typed输入、core求值、typed计划及
独立读法。显示计划须与core Accepted的JSON逐字一致；Reference活跃时即使
输入是旧Meaning，也走完整关系。逆分析只接文本和独立Context，不接目标
Meaning、作者意图或显示label。生成成功但读法有歧义时仍明确显示。

sources统一枚举工作样例与Scene保留池，同ID只出现一次并标注working/retained。
每项分别给原SourceRecord/hash、sourceView与currentView；后二者都使用来源
原Context。资料修订和当前编辑器不替换旧语境，资料快照来自实际保存prefix，
不从source语言head猜测。仅存在于已撤销canon快照的来源不重新获得可用性。

canon.active分别给confirmation、sourceView、currentSource和intent。
Reference意图使用确认时独立Context；原文A/意图B可以合法并存，不能把B
喂给A的解析器。typed来源确认仍由core禁止换义/换Context，当前投影允许
未使用的旧名字在目标head缺席，真正使用的名字或角色缺失则给gap。撤销不
要求当前支仍有旧层/名字。decisions保存完整确认/撤销历史。

scenes列当前有序行，sceneHistory保留全部修订；referents/referentHistory分别
给当前资料与不可变历史。同Line换Context须新source ID；删除当前行不抹除
旧来源或确认。场景和资料不进入语言state hash，但进入workspace root及完整
authority。当前head缺层、当前无某名字、全局格式6是不同事实。

## 对照、影响及手册

比较沿真实parent求LCA和修订路径，保留原input类型；缺席名字/层返回gap。
词形表按真实身份取三方并集，不能按label、seed、规则数量或global sequence
猜祖先，也不能临时把另一支词形补入缺席位置。

修改预览校验实际authority并调用纯FiniteTransaction；已提交旧请求不能伪装
成新候选。词形、来源、确认、Ref资料及场景分别比较。Role资料改名不伪报
来源意义改变；新增名字造成普通词的真实歧义须提示analysis。跨语言层的旧
Meaning适配使用core映射比较已完成输出，不能把JSON版本变化当语义变化。
新增Ref的witness在旧prefix尚不可构造时，InputError与候选的真实结果分别给出。

正式manualMarkdown绑定实际project/language/branch/head/state/authority，含词典/
构词关系、完整谓词词界、名字/角色、四个渐进例解、逐词贡献/练习答案、实际
场景、原始与当前读法、独立作者意图、对照与尚未提交的候选。手册不复用
纯kernel的“尚未保存”声明，也不将lexical component的读法冒充完整关系。
作者label/definition/annotation安全fence；完整证据折叠展示，含歧义的例子保留
实际歧义。分隔符依照[CommonMark代码块规则](https://spec.commonmark.org/0.31.2/#fenced-code-blocks)
使用长于内容所有反引号串的边界。

本片仍限两profile、四谓词、简单陈述、单词单数名字和可选独立单数代词。
三份参考资料的完整综合教程、更丰富语法与桌面交互继续原主线。

## 实际验证入口

```sh
cargo +1.88.0 test --locked -p telysta-application --all-targets
cargo +1.88.0 build --locked -p telysta-application --example finite_project
.venv/bin/python -I scripts/check_reference_application.py
```

reference_application通过实际JSON入口、真实磁盘项目检查普通/配置根×两profile
的保存/语境/意图/历史/切支/重试及只读不改文件。reference模块unit反例另查
跨类词形伙伴、原Context、真实LCA、缺席名字、适配等价及新增真实歧义。
stdio驱动脚本使用Rust返回的ID、词形、来源hash及候选，实际四个两profile/
两拼写组合共140次请求通过，保存项目和手册在target/reference-application-rpc。
新旧producer另逐条比较76个旧stdio响应和四份旧手册，原始字节相等。
这些入口不证明原生IPC、桌面使用、跨平台或真实作者教学效果。
