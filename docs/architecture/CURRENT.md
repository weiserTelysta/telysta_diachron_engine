---
document_type: architecture-description
decision_status: not-applicable
implementation_status: verified
normative_scope: current
last_verified: 2026-11-04
verification_source: docs/G0A_GATE_EVIDENCE_2026-07-17.json
---

# Current Architecture

本文描述当前实现。完整的 subject commit、subject tree、输入 fingerprint
和历史验证运行仅由 `verification_source` 指向的 GateEvidence 提供，避免在本文中复制会失效的动态哈希。
本文不授权 target 架构。

## 1. 组件图

```text
Tauri static webview
  ├─ versioned command/event DTO
  ├─ finite project create/open/append/samples/manual via telysta-application
  ├─ in-memory language preview via telysta-application
  ├─ telysta-application: project sessions + Blueprint inspection
  └─ legacy technical demo via telysta-core (not a project writer)

telysta-application
  ├─ bounded finite raw-JSON use cases over validated projects
  ├─ stateless versioned preview request/report over the Rust language kernel
  ├─ private v1 ProjectRuntime; open/get/refresh/close only
  ├─ versioned existing Blueprint inspection/report
  └─ telysta-core + telysta-storage; no Tauri dependency

telysta-core
  ├─ finite: validated root/history/proof/ledger/sample transactions and full replay
  ├─ isolated preview: typed phonology, finite grammar, surface analyzer, manual
  ├─ EntityId / TimeModel + distinct execution ID wrappers
  ├─ OperationRequest declarations / immutable OperationSpec v2 / parent-checked RunSpec v2
  ├─ LanguageState v2
  ├─ LanguageBlueprint v2 + FeatureRegistry
  ├─ DataManifest / DataReference
  ├─ RngTree v1
  ├─ RunContext / ProjectHistory / StateTransaction
  └─ demo worker contract

telysta-storage
  ├─ telysta-project-file.v1
  ├─ atomic file replacement + recovery copy
  ├─ migration journal
  ├─ SQLite derived event index
  ├─ write lease + expected-history hash
  └─ ProjectRuntime sessions

Python app/
  └─ legacy baseline and research laboratory; not a production writer

experiments/meaning-workbench/
  └─ non-authoritative R0B-06P author-flow prototype; no production bridge

scripts/concepticon_slice.py + experiments/concepticon-slice/
  └─ offline research selection and record membership; no production writer

scripts/project_authority_review.py + review-only Python/Rust tests
  └─ mutable ADR-012 canonical-byte/hash vectors; no package/graph/replay authority

scripts/linguistic_review.py + experiments/linguistic-execution/
  └─ pinned built-in review groups and case-to-Gate map; production adapters future
      includes five finite orthography relation facets, not a production parser
```

## 2. 当前权威数据

| 对象 | 当前格式 | 当前能力 |
|---|---|---|
| LanguageState | `telysta-language-state.v2` | 验证、分域 hash、显式 v1 时间迁移 |
| Blueprint | `telysta-language-blueprint.v2` | 结构验证、Intent/Feature 分离、能力报告 |
| History | `telysta-project-history.v1` | `Genesis` + full `StateRevision` replay |
| Project storage | `telysta-project-file.v1` | 原子保存、恢复、迁移、索引、并发保护 |
| RNG | versioned RngTree v1 | path-derived stream、known-answer tests |
| Operation/Run inputs | request v1 / spec v2 / run v2 | 请求声明、不可变 spec、规范摘要、父锁与批内唯一性校验；未登记或执行 |
| Data catalog | `telysta-data-manifest.v1` | 元数据与 pinned payload 原始字节 checksum 校验；catalog hash 可为空；无 table/record membership 校验 |

## 3. 已知边界

- `telysta-application` 首片已接管现有读会话与 Blueprint 检查；desktop 不再
  直接依赖 storage。通用 Operation/Run 登记、Job 与 staging 未实现；有限项目 mutation 见 §9。
- core 已有 ADR-011 的五类独立执行 ID 封装，复用 v1 local-value 验证；旧
  EntityId kind/parser 不变。这里只证明身份类型和字节有效，不证明对象存在、
  父子关系或 ledger 已实现。另有不可变输入模块按 ADR-011 §14 检查显式父 spec
  与继承锁；它不授予 OperationContext、验证依赖/作者批准或持久化全局唯一性。
- 内置 Blueprint feature 的 compiler capability 当前均为 `planned`。
- Blueprint inspector 原文经 `blueprintJson` 直接交 Rust 校验，保留旧 typed 参数；
  编辑使旧报告失效，迟到响应绑定请求文本，不写状态。没有开放正式编译入口。
- 通用 VerifiedGenesisArtifact/Blueprint compiler 未实现；有限正式创建按 ADR-015，见 §9。
- LanguageState v2 的多个领域仍是最小/stringly typed 表达，不是 WS-1 最终 IR。
- 历史保存完整状态修订，尚无 typed linguistic effect 或 ChangeSet reducer。
- DataReference 只验证 dataset 身份和非空定位字段，不验证真实 table/record payload。
- desktop demo checkpoint 是技术 Spike，不属于项目存储。
- Python golden baseline 仍保留已登记 replay 缺陷和不合法词形；不得复制到 Rust。

## 4. 当前依赖纪律

当前正式会话路径为 desktop → application → storage/core；runtime 私有，
legacy application 不暴露其 runtime 的 create/commit；有限生产协议只接受 typed 事务输入。open/refresh 仍可能触发既有
恢复或派生索引重建，不宣称完全不写磁盘。DemoEngine 仍是独立技术 Spike。
生产依赖方向由 `tests/core/test_application_boundary.py` 检查，私有 runtime 与
未开放 commit 由 Rust compile-fail tests 检查。

## 5. 2026-10-12 本地修复候选

`telysta-storage` 已补充在 lease 内的 create-if-absent、条件提交的 context/prefix
校验、迁移 archive 与重生成目标复验，以及 load/query 的索引发布锁。
实现与故障矩阵见[存储合同](../PROJECT_STORAGE_V1.md)，实际执行见
[恢复记录](../WORK_LOG.md)。该修复保持 v1 wire、事件身份和回放语义；
独立评审、跨平台 provenance 与 G0A 仍未关闭。正式创建命令仍未开放。

## 6. 交付计划复审（2026-10-17）

计划已转向受限语言预览，暂停账本优先队列。ADR-011 §15 的 Proposed 声明账本与
known-answer fixture 仍只是设计材料。

## 7. D1 语言预览（2026-11-03）

`core::preview` 实际生成 16 个名词、4 个谓词的 CVCV 词根；音段为 typed feature，
抽样使用 RngTree v1 的 `preview.agglutinative_v1.lexicon`，固定顺序无放回洗牌。
profile `telysta-preview-agglutinative.v1` 是创作选择，无数据集先验或自然度声明。
语法为 S (O) (NEG) V，支持单复数、现在/过去、句子否定；所有主语限有生词项。
分析器只读取文本与生成词典，从词形/词序重建有限 Meaning，不读取目标答案。
词根、词缀、零实现和重复词具有有序贡献；词典、范式、说明从同一对象投影。

application 的 `preview_language` 接收原始 JSON，验证 request v1、规范 u64 seed
字符串与领域限制，返回 report v1 和同源 Markdown；不打开或写入项目。
Tauri 在 blocking worker 中调用该用例；webview 只选择词项与展示报告，换 seed/
意义会失效旧结果和导出，迟到响应按输入修订号丢弃。界面采用本地 Rosé Pine 配色。
下载为 Markdown Blob；Chromium 检查不替代原生 WebKit/各平台下载验证。

预览不能反序列化为 `PreviewLanguage`，没有直接导入/Genesis 转换；该独立路径不保存。
有限项目在 §9 共享同一内核并经过完整重放构造；仍无语音或自由翻译。D2 作者指定变化见下节。名词短语尚无指称/定指/量化；报告摘要只标识预览，不是项目
语义 hash。Blueprint 编译能力仍全部 planned，预览不接受 Blueprint 自定义约束。
运行入口及验证边界见 [桌面说明](../../apps/desktop/README.md) 与 [工作记录](../WORK_LOG.md)。

## 8. D2 作者指定音变与内存重放（2026-11-03）

同一 PreviewLanguage 保留祖语底层词干与有序不可变 SoundRule；evolve 返回新值，
不修改原对象。每个阶段在自己的输入快照上同时匹配 typed target/left/right/effect，
仅词内，可跨词素边界。来源为 creativePreference，不包含概率或社会因果断言。
内置规则是 V_V 清塞音浊化 p/t/k→b/d/g、词末前高元音 i 删除、s→t 合流。
每步之后必须有非空且有元音的词；32 名词词形、8 动词词形及否定词全量预验，
任何阶段不合法则整个请求失败。当前不支持插音、重排、韵律或后继独立音系模型。

语音输出按完整屈折词计算，保留音段的祖语词素/位置；完整删除的词素和零实现也
保留身份。保守拼写从祖语型序列投影，当前读音与之分开。分析器保留词形候选并经
句法/领域验证，第二个有效 Meaning 导致 ambiguous_surface；不任选同音词，不
返回未经约束的所有答案。仅祖语同音类不同不必产生句子歧义。

核心历史标识 `telysta-preview-history.v1` 绑定原始 v1 身份报告、有序版本规则和
拼写模式；后继 Utterance 为 v2。application request/report v2 接收闭集规则 ID 和
拼写模式，返回祖语对照、逐词逐步追踪及重新生成验证结果；最多八条，UI 提供三步。
v1 不接受夹带规则；祖语 v1 JSON/手册的独立三 seed 前后字节对比一致，原领域错误
原因保留。重放只是重新生成内存值，不是正式项目事件重放。

语法与形态分析仍继承祖语 profile；音变追踪不等于自动模拟语言使用者的重分析。
未赋予真实发生年份，也没有承诺变化对未来新词自动或追溯生效；正式 revision/时期
绑定由 D3 收口。没有更改 v1 存储、lease/CAS、项目 writer 或迁移语义。


## 9. D3 有限正式项目（2026-11-03）

`core::finite` 按已接受 ADR-015 包装同一生成/词句/音变内核，不复制语法；根、追加
音变和拼写修订只能经过验证事务。物化证明包括祖语、全部41词形、typed音段特征及
有限构式见证，逐修订重算；它不是完整 Meaning 空间或语言自然度证明。根生成使用
4096 raw-draw 预算，成功结果保持祖语字节。LanguageId/profile/Lexeme 是词项身份，
state/head/object/authority 为不同类型。无任意反序列化缓存构造语言的入口。

`storage::finite` 保存独立生产 schema 的 project.json 与不可变 objects；所有对象先验
原始字节 SHA，再闭集解析、验证完整依赖与重放。共享固定文件 lease，写前 authority
与 head 冲突检查，旧 key 重试先查账本，返回原结果及当前项目而不倒退 head。
首次原子 no-replace，后继仅在同一 lease 下原子替换；不删除主文件后重试。显式
pre/post/phase 恢复；未知/foreign/missing/corrupt 状态保留材料。已确认发布后清理
错误是成功 receipt 加 cleanupWarning。当前只授权 Linux 本地进程崩溃范围；其他
平台写入 fail closed，不声明掉电/网络盘保证。

样例作为独立 workspace artifact。MeaningRequest 是合法有限意义的生成请求；
SurfaceText 保留原文与来源修订的独立分析；annotation 不改变裁定。当前生成或
原文分析另算，旧样例与旧分析不变。纯样例事务只改包 authority/样例根，不改语言
head/state。用户的 telysta/weiser 可原样留存且含义未定，不因此成为合法词条或 canon。

application 的 finite_project 原始 JSON 封闭边界支持 open/recover/submit；submit 和
recover 不夹带句子 query，避免提交后查询失败混淆结果。只读 query 复用同一报告
投影；正式说明附 project/language/head/state/authority，区分样例来源与当前结果。
客户端先持久未确认的完整请求，再写入；重启复用原 key，未知结果不自动换 key。
Tauri 在 blocking worker 中调用。Rosé Pine 档案入口与独立预览分开；有限项目不会
隐式迁移旧 v1/v2，通用 Blueprint 能力仍 planned。实际验证与剩余边界见 WORK_LOG。


## 10. 基础合成语音试验（2026-11-04，按用户要求后置）

以下试验保留，暂停声学/播放器迭代。主体语言的 typed 音段、词句读音、音变
和拼写对应继续随新功能交付；不把音频或设备输出作为主体开发前置。

`core::speech` 从实际 Utterance 的有序词与 typed 音段建立不可反序列化的
`telysta-pronunciation-plan.v1`，再以 `telysta-basic-source-filter.v1` 渲染24kHz
mono PCM16 WAV。计划有逐段sample位置/长度、独立静音、renderer/preset与来源
utterance字节摘要。最多30秒；零词缀/删空音段不生事件，词素边界不插停顿。
12种音段有明确声学分支、塞音闭塞/释放、进入浊音的F2过渡及简化鼻音；不含鼻音
反共振、完整协同发音、语言重音/声调/语调或真实说话人。工程时长/共振峰不写入音系。

application `render_speech` 接收8KiB内闭集JSON并验证project/language/head/state，
可以明确读取既有旧head；调用该修订的realize或独立analyze，未知名字/歧义拒绝。
不接受外部plan/PCM/renderer注入、不改变项目文件或语言RNG；正字法修订可有不同
来源hash但相同音段与PCM。WAV、SHA、可读句子及计划同一报告返回。

客户端在blockingworker合成后用Blob audio播放/导出。输入、档案或修订变化会停止
播放、撤销URL与导出，并丢弃迟到响应；设备或autoplay失败仍可导出。CSP仅增加
本地blob媒体来源。Chromium真实Rust任务验证软件play、decoder、WAV字节、跨进程
同产物与陈旧失效；原生Tauri媒体链与物理设备输出尚未通过。ALSA默认设备实试
失败，不能用浏览器软件接受流宣称人已听到。独立审阅与完整检查见WORK_LOG。

## 11. D5-A 第二结构方案（2026-11-04）

闭集 `ProfileId` 新增 `telysta-isolating-svo.v1`：NP(S) [ta:PST] [nu:NEG] V
[NP(O)]，NP 为 N [mu:PL]。PL/PST 是独立 WordAnalysis；SG/PRS 零贡献附在
相应根词，不能重复贡献数/时态。有限 Meaning、配价与有生主语约束不变。
分析器从2–7个实际词、候选词形和句架独立重建 Meaning，合法多读法明确报告歧义。
该方案是创作选择，不是通用自然语言模型。

共享 typed 音系、词汇/词素与逐真实 word 的音变内核；范式展开为实际词后预检，
词末 i 删除不因下一独立 mu 而被阻止，ta 不会因前词元音被跨词浊化。保守拼写、
当前读音、来源 trace 和同版说明保持区分。新范式说明单列当前读音。

新 profile 独立 RNG path 和算法锁，materialization/state proof 均为 v2；41个
范式槽保留 words[] 真实词界，96个构式见证覆盖主宾同时复数。旧 profile 的
v1 报告/说明/物化字节基线保持。正式 loader 逐修订校验 root、锁、重放语言及
proof 的 profile/version，来源样例按实际 source profile 重验，不依赖旧全局常量。

application preview v3 明确选择 profile，v1/v2 继续旧方案并拒绝夹带 profile。
档案仍复用同一 finite 协议、writer/lease/CAS/恢复；创建选择方案，打开后锁定，
后继不能切换 profile。真实 Rust 页面任务已验证两种方案的保存/重开/继续音变、
拼写与读音分离、来源保留及字节相同的说明导出；这不替代原生 IPC/平台或作者验收。

## 12. D5-B1 已保存命名分支（2026-11-04）

ADR-015 §11设计已独立接受。`finite::branches`已接入正式内核：同LanguageId
谱系内有不可重用BranchId、来源branch/forkHead和独立head。每条语言修订仍单
parent，sequence是全局创建顺序；fork/select不伪造语言修订或重新生成祖语。

loader按ledger的typed请求从零重建全部状态、来源样例与分支表，逐receipt及最后
history/dependencies/proof/ledger/samples完整比较；各支节点都重放，不只当前支。
后继读取active head真实状态，不能取最后创建节点。样例ID删除后仍全局保留。
旧准确key先lookup返回当前项目；跨schema复用key、新v1写branched项目均拒绝。

首次明确fork提升为history/ledger/manifest v2和authority v2域，旧项/旧head不改，
旧v1只读不升级。manifest仍是唯一发布点，全部branch状态经history root覆盖；
版本交叉核对防伪降级。原lease/CAS/恢复原语复用，同head切支也改变authority。
state proof保持对应profile既有形状，但绑定active head；不要求它是最后创建节点。

application branched response v2附branchContext，原v1响应不加空字段；手册含
来源及最近共同祖先目录，显示名安全fence。客户端可以从当前支有效修订fork并
切换，各次写入明确expectedBranch，历史/拼写按currentPath派生、共享祖史单列。
pending与源样例保留机制不变。真实Rust页面两profile任务已验证，原生IPC仍待验收。
同一Meaning三方并排对照已由D5-B2接入如下只读报告。

### D5-B2 三方只读报告

`finite::comparison`从一次验证加载的快照读取active branch、比较支与真实parent链
最近共同祖先；不调用seed祖语代替LCA，不按全局sequence推断支史。各view从
`language_at(head)`生成同一Meaning，再独立分析实际surface；合流歧义保留gap，
目标意义不用于消歧。每view附准确head/state、完整有序规则、严格LCA之后的修订；
重复/无命中规则与SetSpelling修订不丢。实际年代、社群演化和自然度未建模。

词根按LanguageId/profile/Lexeme身份对应，分别投影拼写、实际typed音段读音与
WordAnalysis；不按同形合并，也不把裸词根冒充带语法贡献的完整句中词。完整句子
保留每个词项的出现、词界、词素与trace。独立surface分析与生成证据分别保留。

新只读envelope `telysta-finite-project-request.v2`仅支持compareBranches，要求
expectedAuthority/otherBranch/meaning及query:null；原v1仍只支持open/recover/submit。
拒过期快照及未知字段/重复键/缺失或null必填字段。response.v3附comparison；旧
v1/v2不新增空comparison字段，未改变核心持久化格式或writer。

客户端Rosé Pine三列与移动端顺序卡片只显示Rust投影。选择比较支不切换activeBranch；
输入/比较支/项目变更会失效结果与导出，迟到成功/错误不能恢复旧结果。读取不改
pending请求。对照说明绑定项目/语言/authority/branch/head，包含完整规则、修订、
生成句分析、独立读法及typed词项；Markdown作者显示名安全fence。语言说明原出口保留。
真实Rust页面两profile的三方词句/读音、字节相同导出与失效任务通过；原生IPC与
作者体验仍未用浏览器结果替代。
