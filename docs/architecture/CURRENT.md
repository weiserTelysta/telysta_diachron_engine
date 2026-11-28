---
document_type: architecture-description
decision_status: not-applicable
implementation_status: verified
normative_scope: current
last_verified: 2026-11-28
verification_source: docs/G0A_GATE_EVIDENCE_2026-07-17.json
---

# Current Architecture

本文描述当前实现。`verification_source` 指向历史 G0A 的 subject 与验证记录。
有限项目的后续验证见 [WORK_LOG](../WORK_LOG.md)。本文不授权 target 架构。

### 有限语言项目概览

| 当前入口 | 实际能力与范围 |
|---|---|
| 祖语与后继语言 | SOV 黏着型和 SVO 分析型、配置声音和词根构型、作者指定音变、拼写策略及实际读音。独立分析在有限关系内报告歧义和缺口 |
| 正式档案 | Linux 本地写入、原子发布、恢复、重放与分支实际共同祖先比较。显式启用作者确认、声音配置、词汇及指称层。详见 §9、§12–§18 和 ADR-017/018 实施条目 |
| 创作材料 | 词项与义项、有限复合和派生、名字与所指个体、说话者和受话者、短场景及有来源绑定的作者确认与影响预览。四个内置谓词支持有限陈述句，独立预览 v5 还支持是非问句 |
| 教学与审查 | 同修订词典、语法、词素贡献、读音、音变与注释例句可以导出。现有证据可用于分步教学，替代构式和自由语义输入仍待扩展 |
| 桌面交付 | Tauri 通过版本化 Rust 应用接口运行。首页可开始创作或打开近期档案，语法、种子、声音、例句与结果各有独立页面。Debian 13 x86_64 有可构建候选，发行状态与实测范围记录在 WORK_LOG |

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
  ├─ shared preview module: typed phonology, finite grammar, independent analyzer, manual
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

## 2. 通用对象与 v1 兼容路径

| 对象 | 当前格式 | 当前能力 |
|---|---|---|
| LanguageState | `telysta-language-state.v2` | 验证、分域 hash、显式 v1 时间迁移 |
| Blueprint | `telysta-language-blueprint.v2` | 结构验证、Intent/Feature 分离、能力报告 |
| History | `telysta-project-history.v1` | `Genesis` + full `StateRevision` replay |
| Project storage | `telysta-project-file.v1` | 原子保存、恢复、迁移、索引、并发保护 |
| RNG | versioned RngTree v1 | path-derived stream、known-answer tests |
| Operation/Run inputs | request v1 / spec v2 / run v2 | 请求声明、不可变 spec、规范摘要、父锁与批内唯一性校验；未登记或执行 |
| Data catalog | `telysta-data-manifest.v1` | 元数据与 pinned payload 原始字节 checksum 校验；catalog hash 可为空；无 table/record membership 校验 |

## 3. 通用架构的已知边界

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
意义会失效旧结果和导出，迟到响应按输入修订号丢弃。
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

## 13. 保存前的工作样例影响预览（2026-11-04）

`telysta-application::finite::impact`从一次验证加载的快照出发，用既有
`FiniteTransaction::apply`在内存计算音变/拼写候选；不发布对象、修改ledger或
保存格式。仅接受没有workspace编辑的AppendSoundChanges/SetSpelling。请求的
authority匹配后仍由既有事务检查project/language、head、branch和幂等身份。

报告包含同一Meaning的修改前/后完整词句与独立surface分析，所有已保存样例的
不可变来源和两侧派生结果，以及按typed词项身份对应的20个裸词根。拼写、实际
读音、词素切分、意义和分析差异分别标记；失去分析仅标为分析变化，不声称原文
被删除。无命中规则不因fingerprint/trace改变而冒称所有表达改变。含义未定的
telysta/weiser保留gap；生成请求不用于消除合流歧义。不是作者canon确认/保护。

只读envelope v3仅接受`previewChange {projectRoot, request, meaning}`、query:null；
response v4可选impact使用`telysta-change-impact.v1`。原open/recover/submit v1、
三方对照v2及其响应不新增空impact字段，核心与存储版本不变。

Rosé Pine客户端先显示影响，再将查看过的原FiniteRequest进入原有pending/提交
流程；预览阶段不落写意图。输入、项目或取消使候选与导出失效，迟到成功/失败
被丢弃；输入的程序性改变也在确认前重验。确认保存仍受原authority/head/branch
CAS约束。Markdown导出来自同一Rust报告，作者原文/备注使用安全fence。
验证命令、实际结果及独立AI审阅见WORK_LOG。

## 14. 来源绑定的作者确认与撤销（2026-11-04）

ADR-015 §12在独立设计接受后已实现。Rust core的CanonJournal追加确认/撤销，
每条保存完整SampleRecord与来源hash、typed绑定、确认位置、操作/运行身份及
原因。确认位置与原来源head分开，CanonId不重用；每个来源至多一个活跃确认。
活跃来源不可删除，撤销后可删除但旧确认的完整来源快照仍保留。关联现有词项或
Meaning不改变词库、读音、语法、语言head/state/RNG，也不让未知原文通过分析。

首次实际确认采用command.v3，显式expectedBranch；samples.v2增加非空决定日志，
ledger/manifest/authority v3独立于history分支版本。旧v1/v2原字节保留，旧键幂等
查找先于版本/CAS；开启后新写入不可降级，全部撤销也不降级。loader从零重放
完整ledger与分支图并比对对象。14个真实前canon状态和原24状态字节基线通过。
新增升级/追加/撤销96次进程退出，与既有120次故障矩阵均通过；不推导断电保证。

application的只读envelope v4 inspectCanon从单一authority快照返回来源、当前
分析、20个typed词项选项、活跃确认和完整日志，response.v5/author-canon.v1。
旧无canon打开仍维持原响应；只读检查不升级项目。正式说明按保存快照导出完整
绑定/决定和原文。网页支持查看→明确选择→确认→重开→撤销→重新确认，通过原
pending/CAS/恢复路径写入，迟到读取与输入变化不能恢复旧选择。

完整Rust1.88 workspace234测试、JS43测试和两profile真实Rust页面任务通过；
core/storage及application/client分别由独立AI复核，无开放finding。具体hash和
反例范围见本地开发记录。D5-C2的关联意图报告见下一节；通用形式约束、可扩充
词汇/语法、声音偏好、三参考综合教程和原生IPC/下载仍未完成。

## 15. 活跃确认的关联表达影响（2026-11-04，本地实现并独立AI复核）

影响查询仍是原有envelope v3/response v4，不变更writer或持久化语义。无canon
历史时维持impact.v1且不新增空字段；有历史时impact.v2增加canon，即使全部撤销
也明确返回零条活跃确认。每条包含不可变Confirmation、来源before/after及来源
变化，另列作者所选绑定的派生表达。确认日志和来源不受候选改写。

- 未决拼写：无推测的意义/读音；独立来源分析与作者未决意图分开。
- 词项：按typed ID比较裸词根，分别列其他同音/同形词项；伙伴集合改变也算分析
  影响，涵盖全部20词项，不把同音合并成同一身份。不是原文的发音投影。
- Meaning：使用每条确认自身的Meaning，分别实现当前/候选并独立分析表面；不以
  页面当前Meaning代替，不用生成意图消除歧义。无命中规则的trace差异不算表达改变。

客户端在同一候选中显示三类意图、来源分析和关联表达，Markdown含相同完整证据。
v2不可悄悄降为v1或省去确认区。确认仍提交查看过的原请求并通过authority/head/
branch检查；其间发生新确认/撤销也会使旧authority失效。这里只覆盖既有音变/
拼写编辑器，不是任意API写入前的通用形式约束编译器。

精确Rust1.88完整workspace236项、workspace全target Clippy、原生桌面build、
JS46项、两profile真实Rust页面/导出及Python744+8既有strict xfail通过。两个
独立AI审阅分别增加同音/同形/意义反例与客户端失效/恢复/同head CAS反例，无开放
finding；证据及边界见WORK_LOG和AI_LOCAL_DEVELOPMENT_V1.json。原生IPC/下载、
跨平台和真实作者可用性不由这些检查推导。

## 16. 作者声音设计的纯内核接入（2026-11-05）

ADR-016设计已独立接受。`preview::sound_design`已统一使用生产Segment，增加
L/R/E/O（边近音、颤音、两个中高元音），并保留旧ALL十二音/INVENTORY九音。
封闭配置选择允许音、1..16整数相对权重和五种裸词根构型；GCD归一、有限候选
不放回抽样、新RNG路径/4096预算均由Rust计算。未知/重复/非法输入、空间不足
和预算失败不会退回默认生成。

`PreviewLanguage::generate_configured_for`复用同一词项/语法/分析器，校验所选
语法的真实词素贡献和完整范式。求语法要求不调用任何随机生成器。配置进入
identity report及materialization-proof.v3；配置词句用utterance.v3，祖语重建
保留原词根与配置，不按profile/seed重新随机生成。无配置旧路径和证明不变。
报告分别给出参数、20根实际计数、祖语/当前全范式计数与语法必需音；手册按
实际根型说明并给出完整形式例解，不套用旧CVCV/音节CV说明。

音变仍按当前方案校验完整词形；CV根失去唯一元音时拒绝该修改且不改变来源。
后继规则可引入祖语排除的音，参数不会充当未实现的所有未来阶段约束。新四音
的typed词句读音可用；旧12音声学preset保持，其他音在plan阶段明确返回
unsupported_segment，尚未伪造音频或宣称辨音效果。

正式保存与预览接口见§17，参数目录及桌面预设流程见§18。
未选择声音配置的普通项目继续使用原创建协议。

## 17. 配置语言的正式保存与应用接口（2026-11-05）

`RootSpec.generation`显式非空配置采用command/ledger/manifest/authority.v4、
dependencies.v2与history/state-proof/materialization.v3。配置缺失保持旧格式，
显式null拒绝；旧项目不隐式升级。所选语法的实际音约束从同一贡献定义验证。
依赖锁固定算法、音段定义与新RNG路径，原始参数、预算和实际raw draw写入
可重放图；打开仍完整重演所有分支及ledger，而不是只相信当前词表或hash。

v4后继必须携带实际active branch（未分支时main），使用原lease/CAS、原五对象
与usage发布路径。是否分支、有无canon历史分别从真实文档判断；首次确认才
启用samples.v2，撤销不抹去历史。旧key优先于当前CAS/版本检查，返回原receipt
及当前项目。首次创建在Attempting退出且无primary仍保持未知，不自动删除记录。

应用层新增封闭preview request/report.v4，必须给profile和generation；正式
open/submit/recover响应为v6，含writeContext.commandSchema、hasCanonHistory
与实际soundDesign报告，投影失败仍保留回执/上下文。只读inspectCanon、比较和
影响继续各自已有envelope/response版本，不用其版本推导项目写格式。查询与
导出从保存的根和当前语言派生；配置祖语不会从旧默认生成器重建。旧响应不添
空字段，旧请求不能夹带配置。

本节范围是Rust接口；随后接入的目录、预设、控制/锁定/恢复和页面任务见§18。
保存实现和本地验证的具体证据及独立AI审阅范围见WORK_LOG；
不由接口测试推导原生IPC、跨平台、实际作者可用性或最终语言系统已完成。

## 18. 声音参数目录与桌面作者流程（2026-11-05；独立AI复核接受）

§16/§17之后已接入`language_creation_options`封闭只读request/response.v1，
Rust返回16音特征/说明、五根型、1..16权重、两方案实际语法必需音及原因、
完整defaultGeneration和elven.v1/northern.v1参数。此查询无seed、随机生成、
路径或项目访问；语法事实来自core公共grammar_requirements，不复制贡献表。

桌面新建及重新开始采用目录中的 `varied.v1` 预设。该预设包含全部五种现有根型，
经典模式仍可显式选择，已保存项目按自身参数重放。选择预设或自定义时，客户端传递
实际允许集、权重和根型，经版本化预览与保存接口生成。标签由完整参数精确匹配，
未勾选音不自动恢复，语法冲突显示错误。实际计数与说明来自同一Rust报告。
设置编辑使句子、分布、对照、影响和导出失效，迟到结果不能恢复旧输出。
高级参数弹窗暂存修改，同一 Rust 预览命令可试算实际分布。应用前验证配置，取消保留
先前设计，已保存档案的祖语参数只读。

v6写路由优先writeContext.commandSchema，canon事实用hasCanonHistory；只读
v3/v4/v5报告不覆盖正式state。原durable pending在调用writer前保存完整参数，
模拟真实提交成功后丢响应、页面重载、原JSON重试，ledger未重复。打开恢复并锁定
保存参数，关闭恢复草稿，连未完成的权重文本/排除选择也保留。legacy不展示假定
的16音配置，不隐式升级。元数据迟到按当前打开项目恢复，而非旧请求的项目。

当前本地application47项、JS56项、旧页面任务及新两profile/两preset共48次
真实Rust请求页面任务通过，最终桌面/390px截图已查看。workspace Clippy、fmt、
Linux原生build通过；core/storage writer与格式未在本片修改，前片260项及384
退出矩阵的证据不冒充本片重新执行。独立AI实际复核上述流程，并以冻结旧v3档案
验证打开后全部文件字节不变。当期默认创建为无 generation 的 v1。
原生IPC/下载、跨平台、真实作者使用和自然度仍待取证；词汇/语法/教程继续扩充。

## ADR-017 生产纯词汇内核（2026-11-05）

`preview::lexical::LexicalLanguage`显式包装PreviewLanguage；旧预览及v1-v4正式
项目路径不自动启用。LexemeId/SenseId沿用EntityId v1，以LanguageId核对所有权。
私有图保存owner、独立Sense、显式材料/中心或谓词主语参与者关系及形成时的
完整SG/PL计划。复合使用当前自由单数来源，派生使用当前现在时谓词；后续音变
仅作用于出生以后的完整词形，规范拼写基底独立于当前拼写显示策略。

不可变coin/add-sense/evolve构造候选，失败保留原值；纯查询不插入词项或义项。
新关系可将新名词/未列出生产式用于原四谓词的主宾语。分析按完整字典范式、
生产式的逆向分割和实际句法/配价/有生性验证，不接受目标意义提示；不同Sense/
结构保持身份并报告歧义。每NP默认65536检查，句子输入/实际生成拼写≤2048B、
≤7词；预算/长度不足返回typed gap。

报告`telysta-lexical-kernel-report.v1`包含全部owner当前范式、birth plans、
独立Sense、16音段typed特征及实际见证读法。内嵌bootstrap proof明确只属旧
组件，不能冒充激活后的唯一分析关系。手册由同版对象生成，含当前完整词形、
构词配方/角色、历史形成最小对比、例句/练习/实际独立读法；作者标签和释义
用动态fence安全输出。`core/examples/lexical_tutorial.rs`可运行四种profile/
拼写组合，没有第二套构词实现。

此纯对象/报告无Deserialize导入。单独FormationPoint只声明上下文；不自证
项目DAG、来源可达性或全图ID，项目级验证现由下节正式aggregate实施。
应用lexical查询与桌面造词仍待接入；纯对象本身不授予正式保存权限。

## ADR-017 正式v5事务与保存（2026-11-06，独立实施审阅已接受）

FiniteProject以私有HeadState逐head保存Bootstrap/Lexical状态，实际父head和
选中支生成形成位置。EnableLexicon显式锁kernel/snapshot/segments及具体预算；
CoinNoun/AddNounSense验证当前祖先引用、POS/owner、深度/范式及全图mint/容量。
history.v4/ledger.v5包含原修订和新action，全账本重放重建所有非活跃支、
语言状态、范式/证明、来源样例和canon回执；不能用报告/缓存JSON导入语言。

bootstrap_language/at是显式祖语组件接口；evaluate/at分派实际完整关系。
私有bootstrap证明Arc缓存在构造或base改变时求值，新增词汇共享不变组件，
不入identity、不导入且重开时重建；词形与来源验证仍执行。缓存前后两个真实
项目各21个manifest/对象文件逐字节一致，另有fresh proof失效对照。

ledger/command/manifest/authority.v5和samples.v3是全项目格式；某head是否
激活由实际HeadState判断。有层状态用proof/materialization.v4，旧支维持
原state hash/proof。原base依赖不替换，Source新增实际来源lexical contract，
旧来源字段值不改。Canon的Sense/新意义绑定按确认head验证，原文仍按source
head保存；跨支缺席只产生当前typed gap，撤销不删除历史来源。

storage增加v5格式路由，复用原lease、lookup-before-CAS、不可变对象、单manifest
及恢复协议，不增加发布点。精确旧键返回原receipt/当前项目，新请求禁止降级。
正式保存/重开例子在storage/examples/lexical_project.rs。旧应用暂拒绝v5新
提交/完整读投影；新v7应用、词典/比较/影响/manual和桌面任务是当前后继。

当前root三crate294项/31 suites、旧384+新192实际退出、54旧状态保持、Clippy
及Linux原生workspace check通过；第一次退出测试编排失败不算通过。两个独立
AI已核对冻结87源、独立反例和真实测试终态，明确建议接受本core/storage及
旧应用guard范围，无开放P0–P3；原始记录在AI_LOCAL_DEVELOPMENT_V1/WORK_LOG。
未增加新v7应用、桌面任务、原生IPC、跨平台发行或语言自然度结论。

## ADR-017 完整v7应用关系（2026-11-06，独立实施审阅已接受）

接续前片guard，实际v5项目的提交/打开/恢复现返回完整response.v7；新封闭
read request.v5提供实际head查询、临时构词、词典、canon、真实LCA对照、修改
影响及Rust派生ID的命令草稿。writer/持久化/恢复仍完全走前片同一路径。
读版本与实际commandSchema、当前head启用状态、canon历史分别报告。

完整Sense/owner身份及SG/PL、四谓词PRS/PST以真实词界投影，已登记全词形
伙伴跨数/时态/词类比较。整句读法独立求值，来源原文/原分析、当前分析与
作者意图分开；旧Meaning输入不被新LexicalMeaning重写。跨支缺席返回gap。
正式手册来自同一实际head，含默认四题/答案/读法、原文与临时查询；metadata
安全保留。纯对象manual字节和无扩展的旧应用响应继续保持。

当前58项应用、184项core、54旧状态兼容3项、76次实际Rust stdio作者请求、
Clippy/fmt、Python及Linux原生workspace check通过。两位独立AI均建议接受
冻结应用范围，无开放P0–P3；独立252旧响应/四pure手册字节保持及候选/来源/
意图/投影故障检查已执行，故障检查不冒充新进程退出矩阵。详见
[接口说明](./FINITE_LEXICAL_APPLICATION.md)及WORK_LOG。没有桌面词汇页面、
原生IPC/下载、跨平台、作者教学效果或完整语法的新增验收。

## ADR-017 薄桌面词汇流程（2026-11-06，有界Web实施审阅已接受）

新增lexical.js只选择typed输入、渲染Rust完整报告。显式Enable、prepare词条/
义项、同请求候选确认、三种名词表达句用、独立原文分析、完整范式及伙伴、
canon原文与意图/撤销、LCA比较和手册已接入。v7切到专门工作区，原固定词表
预览保留给旧项目；配置根继续锁实际参数。所有提交复用finite.js原pending/
恢复/精确重试，新增ID/hash及语言/历史/保存语义未进入JS。

读响应只投影，不覆盖正式state。state对象/authority/head、请求及UI输入快照
分别校验；直接改值、重开同根、编辑时迟到结果不能恢复旧候选/导出。真实丢失
提交响应再重载后原字节重试，缺层支仍用command5并能撤销确认；已提交显示
失败保留回执结论并要求重开，不重新创建请求。

独立审阅复现同owner/label而不同definition的Sense在选择器中不可辨选P2。
最终v2全部Sense下拉显示定义摘要及纯显示目录序号，选中后给完整定义和真实
ref/owner/来源，canon同样区别，owner列所属全部义项；Ref不按label合并。

v2最终61JS、四组192次实际Rust请求及Linux原生build通过；另有v1旧完整页面/
Python检查，未冒称全部在v2重跑。独立AI在v1完成旧Meaning/canon、六个两profile
句用/实际词界、导出及同根迟到反例，在v2实际复跑61JS和26断言、重算125源，
关闭原P2并建议接受，无开放P0–P3。原额度错误不计接受，原始结论见WORK_LOG。
本接受不覆盖原生IPC、真人可用性/自然度或ADR017整体完成。

## ADR-018 名字与交际角色纯内核（2026-11-06，有界实施已独立接受）

独立设计复核已关闭source/intentContext、逐对象版本/回执及跨支额度三项P2，
有界合同Accepted；实际设计报告/冻结原文在AI evidence及ADR §10保留。
当前`preview::lexical::reference`新增不可反序列化的ReferenceLanguage；它没有
正式registry、DAG、Scene历史或v6 writer，不能从报告/示例导入项目。

名字、个体ReferentId、交际角色及普通名词表达分开。ReferenceContext校验调用方
已知Ref及规范pair，显示资料不参与语言hash；source创建的名字可用检查另有
显式接口，当前投影允许未使用的旧名字关联缺席。名字不附送普通Sense；同名、
同音及同Ref的不同表达保留结构歧义，缺Context不冒充唯一普通词读法。

生成/逆分析使用已有typed句法贡献和名词路径，新增全句共享预算。完整句匹配
后才报告缺指称，未知词另给UnknownWord；每次形成保存实际当前词形/前缀，
只施未来音变。普通词、名字和当前/退役代词ID在本地值中互斥；兄弟支全图
reservation仍须正式后继实现。新报告含完整名字/代词birth plans、当前词形、
实际台词和独立读法；教学篇包含双角色注释/练习，并明确纯输入来源边界。

新增22项公开接口及一个private前缀反例通过；v1完整core207项、20套通过。
收尾改私有plan的Box布局及教学可读性，v2定向115项、core全target严格Clippy、
application check及8次真实示例通过；四份JSON与v1逐字相同。独立AI实际读66源、
用额外oracle/Context/预算反例复核，v2按1.88再运行30项及private前缀，接受
有界pure kernel。v1全量与v2定向分开记，没有重复声称全部207在v2跑过。
可运行`reference_tutorial`示例（参数见experiments/reference-scenes/README）。
正式v5保存、旧Source/canon/应用/桌面不变；本文不把v6目标版本表当已交付能力。

ADR-018保存整合首阶段：已冻结真实v5四档案72状态，逐manifest/五对象/
source hash/原回执重放一致，另54旧状态兼容保持。新增私有reference_workspace
reducer仅在cfg(test)编译，11项检查覆盖Ref资料/原Context、Scene/Line、保留
来源和累计额度；尚未进入正式FiniteProject/命令/第七root或v6 writer。
基线与私有模型已获独立范围接受：额外反例17项通过，72留存观测/原始hash
已独立核对。私有回调不证明head/language/DAG，正式聚合仍必须派生验证来源。
此接受只证明基线及当时的私有模型，不覆盖完整writer。正式整合当前进度如下。

## ADR-018 正式v6保存整合（2026-11-07，有界本地实施已独立接受）

`reference_workspace`已进入FiniteProject，世界资料及场景修订独立于语言head。
明确声明Ref、保存Scene或在词汇head启用Reference才可首升command/ledger/
manifest/authority.v6。后续包括旧分支操作均用command6；实际Reference head
使用proof/materialization.v5，旧head证明不改。普通词汇访问器改名为component，
完整求值按真实head分派。来源字段由实际状态、依赖和资料前缀派生，来源Context
与确认意图Context分别保留；不接受cached SourceRecord作为写入命令。

全账本从零重建语言/分支/资料/场景/保留来源/canon及回执，第七root进入同一
预检、对象安装和单manifest发布；recovery.v2支持旧格式首升与后续v6，旧恢复
仍可读。场景改行语境使用新source ID，旧行与来源不删除；普通样例和保留池
共用真实来源解析器，活跃canon仍保护删除。旧应用在完整v8投影之前明确拒绝
v6，即使选回旧head；准确旧请求重试及恢复仍可保留原回执和投影错误。

已实际通过11项正式core检查（含跨兄弟支累计128代词/退役不释放身份）、两个
profile及普通/配置根的真实存储重开、两项旧应用保护、缺失/损坏/foreign/
降级恢复保留材料与合法字段组合超恢复上限预检。精确Rust1.88三crate严格
Clippy、Linux native workspace all-targets check及Python744passed/8既有
strict xfailed已执行通过。三crate常规回归341项/33个非空套件通过，另有上述
累计代词1项单独通过；旧126留存观测的四项检查全等（137.59s）。960次真实
退出矩阵六组已终态通过（2710.49s），执行文件前后SHA相同；原路径576次、
新v6两profile×16操作×12边界384次，32个新mode/profile组合均完成。
341常规、累计代词1项和退出6组为分开运行的348个不同测试项。
两路独立实施审阅已分别建议接受
冻结125输入的完整core/source/canon/Scene语义及core/storage writer/旧应用
保护，无开放P0–P3；报告和实际反例已归档，不代替本会话退出矩阵终态。

`storage/examples/reference_project.rs`可创建实际v6双角色场景、创造名字、
改资料、确认台词、演变后重开，输出真实authority/head/Scene/source及同源
教学内容。教学部分仍标明kernel来源，不冒充尚未交付的完整应用手册。
新应用/桌面、原生IPC、跨平台发行、实际作者体验及完整语法仍未验收。

完整应用投影最初在隔离副本准备：以真实source ID解析原Context，按实际
Bootstrap/Lexical/Reference head分派，显示JSON与core证据全等，独立分析只
接文本/Context。原两个反例及runner完成后已退役，原字节在target保留，
没有第二份生产投影；实际接入见下节。

## ADR-018 完整应用v8（2026-11-07，有界实施已独立接受）

read request6/response8已接正式有限应用，主内容为reference-project.v1。
原open/submit/recover及legacy Meaning控制查询对v6项目返回完整投影；旧
lexical-only read5与audio仍拒绝不完整关系。未升级项目保留原响应格式/字节。
全局格式、当前Reference/Lexical激活和canon事实分别报告，读8不升级写格式。

普通/名字/当前代词的登记完整词形伙伴统一计算；源样例与Scene池统一解析，
sourceView/currentView均使用原Context，canon意图用独立确认Context。Scene/
Ref当前与历史分别给出，旧行和来源保留。真实LCA对照、全部typed候选纯影响、
Rust准备命令与正式同版手册已接入，metadata安全fence，句用和练习独立分析。
影响比较通过core适配已完成输出，不把命名空间结构变化伪报为语义/读法改变；
新增名字导致实际歧义仍提示。首升无层、旧支缺名字/层、新Ref witness尚未
可构造等情况保留gap或InputError，不提供伪唯一读法。

主应用69项/10个非空套件通过，另把原跨层适配test oracle收紧后定点再跑1项；
精确Rust1.88三crate严格Clippy和Linux native workspace all-targets check通过。
实际stdio四组合140次请求通过，导出四份正式手册；新旧producer的76原始响应
和四份旧手册逐字相同。core/storage源码和依赖锁未改，960退出不冒称在本应用
片重跑。独立实施结论已回传并核对报告hash：原134输入零漂移，另五项真实
JSON反例与既有69项、严格Clippy、140新stdio及76旧stdio通过，旧原始响应及
四手册字节保持。临时旧桌面guard只接受其两文件历史快照，不覆盖后续UI。
详细接受记录见ADR-018 §13，接口说明见FINITE_REFERENCE_APPLICATION。
桌面场景编辑/选择器、native IPC/下载、跨平台发行、真人试用与完整语法继续。

完整薄桌面现已接线到同一read6/response8与writer，名字/个体/角色、Context、
Scene行/保留来源、canon、真实LCA与影响/手册均由Rust报告驱动。六组 Chromium
任务已验证，其中包括实际 Rust 写入成功、响应丢失及重载后的原样重试。
2026-11-28，Linux 调试版在原生 WebKitGTK 中进一步完成一组 SOV 建档、命名、短场景、
重开、后继分支音变和同修订 Markdown 下载。独立审阅范围、安装与平台验收见 [执行记录](../WORK_LOG.md)。
