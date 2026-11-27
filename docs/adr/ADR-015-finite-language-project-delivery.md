---
document_type: adr
decision_status: accepted
implementation_status: implemented
normative_scope: target
last_verified: 2026-11-04
owner: "ai:/root (implementation coordinator)"
reviewers:
  - ai:/root/d3_architecture_review
  - ai:/root/d3_linguistic_review
  - ai:/root/canon_contract_storage_review
  - ai:/root/canon_contract_language_review
---

# ADR-015：有限语言项目的正式保存闭环

## 1. 决定与范围

状态为 Accepted for AI-reviewed local development；writer 仍须独立代码与故障验证。本文为 D3 提供有界、可实现的
生产格式，不把 D1/D2 的查看报告直接改称项目。目标是创建、保存、重开、重导出及
继续音变，不先完成任意语言模型、JobStore 或实验平台。Rust 仍是唯一权威。

本文 **supersedes/replaces ADR-007/008/009/010/014 的有限 profile 实施前置与
模型条款**，仅限 `telysta-preview-agglutinative.v1` 的已验证有限语法及下列协议；
对其余语言能力不授予实现接受。ADR-011/012/013 的身份、唯一发布点、锁、CAS、
恢复、确定性和迁移安全保留；§7 明确有限协议的生产格式及 hash 绑定，不冒用旧
planning payload。旧 G1/G0B 整体门在此切片由本 ADR 的逐条覆盖与独立代码/故障
测试取代，历史 Gate 不改称 passed。旧 umbrella 的其余范围仍 Proposed。

## 2. 产品问题与分类

- 软件硬约束：重开得到同一语言、词项身份、分析和说明；查询不能写状态。
- 软件硬约束：保留历史前缀、失败无半提交、冲突不覆盖、未知结果先恢复。
- 创作选择：现有音段、词汇格位、语法和作者指定音变；不宣称自然度或社会因果。
- 工程假设：当前有限规模适合每次提交完整不可变修订、有限范式证明和小账本；
  先以实际保存任务测量，不据此宣布大型语料/仿真性能。

## 3. 唯一语言模型与验证根

正式有限语言是现有 core::preview 内核的版本化、验证后包装，不复制生成器、
语法或分析器；内核仍供纯查询。`PreviewLanguage` 不增加 Deserialize 或磁盘写入。
新有限文档 loader 只能解析严格输入 DTO，检查 schema/profile/RNG/算法绑定，
重建并验证结果；不能从反序列化的缓存或 LLM 获得语言值。

根声明包含 profile 版本、规范 u64 seed 字符串、明确创作来源与初始拼写策略。
词项身份是 `(LanguageId, profileVersion, Lexeme enum tag)`；标签/gloss、音形或
hash 都不是词项身份。有限 profile 的语义格位、配价、形态/构式算法按版本冻结。
新 profile 或格位解释改变必须新版本与显式迁移，不能重新解释旧 enum。

物化证明不只锁输入：生成完整祖语词根、typed 音段特征与全部有限词形/有序词素/
来源 trace 的规范快照；快照不包含 Utterance 的自引用 hash、UI 或句子查询。
`FiniteStateSemanticHash` 对该快照与 profile/规则/拼写绑定求带域 SHA256；
不同规则次序/来源/拼写必须有不同结构摘要。加载时重新计算每个修订的证明并比对，
可检测规则执行结果漂移。只锁 seed 或生成器报告的现有 preview digest 不足以证明
执行结果，不能冒充此 hash。

## 4. 修订与事务

有限历史只有三类 typed action：CreateRoot、AppendSoundChanges、SetSpelling。
每个修订含连续序号、父历史 head、不可变 OperationId/RunId、非空作者原因、
输入声明、结果 StateSemanticHash 及依赖锁引用。初始根唯一；后继 seed/profile/
LanguageId 不变；音变只追加，不能悄悄改写或重排历史前缀。拼写修改独立记录，
不伪造音变。全量重放验证每步输入与输出，历史 head 另作带域摘要。

`FiniteTransaction` 是唯一 root/后继构造入口；storage 只消费其完整验证组合，
不能任意存储 JSON 为已接受语言。读入历史也要经过同一验证，所有字段/引用版本
严格检查，未知/重复字段拒绝。对象内容寻址不是作者身份认证或学术真实性证明。

操作 request 身份与 RunId 分开；同 OperationId 同输入重试返回原结果，不再追加，
异输入重用拒绝。有限 ledger 在同一提交中记录唯一 ID、输入指纹、父/结果 head，
不引入假 Job。无任务重试/调度器不等于可以丢弃幂等/冲突关系。

每个请求必须携带 `(ProjectId, commandSchema, idempotencyKey)`，ledger 在同一
发布中保存该 key → 完整 canonical request hash → OperationId/RunId/原结果。
request hash 覆盖 expected authority/history、typed action 及全部样例变更，不覆盖
本机目录选择。相同 key/hash 在应用崩溃/重开后仍返回原结果；同 key 异 hash 或
同 OperationId 异输入均拒绝。客户端未确认提交结果前须保留并复用 key，不能自动
分配新 key 盲重试；未找到 key 也须先处理 recovery 才能判断未发布。

时间仅是明确的作者修订/规则阶段，不伪造历史年份。规则作用于当次已有的完整有限
范式。D3 不新增词项；未来加入词项必须在显式修订物化当前形式，不把全部古规则
重跑到晚加入词上。形态分析仍继承固定 profile，不自动模拟使用者重分析。

## 5. 句子与说明

样例是独立、版本化 workspace-samples artifact，不改变语言 MeaningInventory，
不自动成为 AuthorCanon。每项显式 variant 为 MeaningRequest（typed Meaning，必须
通过有限 profile 验证）或 SurfaceText（保留原 UTF8 文本）；annotation 另列非权威
文字，不能消除歧义或使不支持的 Meaning 合法。每项绑定来源 LanguageId、语言
history head、profile 和依赖锁；可保留来源修订的验证分析，但必须按该修订重验。

打开新修订时不能改写原文、来源或旧分析。当前重验证单独产生带当前 head 的
accepted/gap/stale 派生结果；例如 r0 的 mati 在 r1 词末 i 删除后仍保存为 mati，
其旧分析仍属于 r0，而 r1 原文分析可为 gap，另由合法 Meaning 生成当前 mat。
手册分开原文/旧分析与当前表达；未支持的 Question/缺宾语 Meaning 不以 gap
形式混成有效语言输入。annotation 不参与语言语义裁定。

语言 history 不引用样例 object root 或 ledger root，避免样例来源 head 自引用。
样例根由 manifest 独立引用。纯样例修改使用 ledger 的 WorkspaceCommit 类别，
只改变样例根和包 authority，language history/state hash 均不变；不得伪造音变或
拼写事件。LanguageCommit ledger 项与语言 history action 一一对应；WorkspaceCommit
项须绑定原样例根/新样例根及同一个语言 head，加载拒绝无对应结果的额外提交。
语言查询、手册、trace 从明确的修订与样例角色生成；Derived UI/缓存可删。

## 6. 单发布点、存储与恢复

```text
project.json             唯一可变 manifest
objects/<lowercase sha>  先写的不可变版本化 payload
project.write.lock      复用现有 OS + in-process lease
recovery.json           非语义协调记录；不是备用权威
```

manifest 发布的根：语言历史、state proof、有限 ledger、依赖 bundle、workspace
samples、显式空 usage corpus。所有可达对象必须 hash/schema/引用/重放正确；缺失
不能从 projections/jobs 猜补。当前无 jobs、staging 目录的权威消费者，不实现 GC。

创建只允许没有任何既有项目/恢复/迁移权威的目标目录；链接与非普通文件拒绝。
保存持同一项目 lease，验证 expected authority/head 和完整前缀，写 fsync 不可变
对象及目录，然后 candidate manifest、pre/post recovery record、一次原子替换并
同步目录、重读校验图，最后清 recovery。替换前失败为 not_published；替换调用
或之后结果不明为 commit_outcome_unknown，保留全部材料。不得报普通失败后盲重试。

实施细化（2026-11-03）：首次创建用已同步 candidate inode 的原子 no-replace
链接发布，不能覆盖准备期间出现的 foreign primary；后继替换的 CAS 保证限于遵守
同一 lease 的 writer，不承诺抵抗无视锁的恶意并发编辑。发布目录已同步且 post 图
重读验证通过后，语义提交结果已知；此后清理失败返回 committed receipt 加
`cleanupWarning`，保留尚存的协调材料，不再冒称未知提交。若 record 已删除但最后
清理同步失败，重开仍须从 primary 图与持久 ledger 确认；不能按新 key 重做意图。

恢复先读 primary；只在其字节 hash 等于 record pre/post 且对应图完整时确认该侧；
foreign/missing/corrupt primary 留待显式处理，不覆盖。首次创建有独立空 pre 状态，
明确发布前失败可清准备材料，但不能把任意缺失 primary 猜作未提交。
先保证有测试的 Linux 本地进程崩溃一致性；未验证平台写入 fail closed 或明确
unsupported。Windows/掉电/网络盘安全另有原语与实际证据才声明支持。

所有 writer 共用目录 admission：legacy 或 finite 的 primary、last-valid、迁移
journal、recovery.json 或已登记准备材料均阻止另一格式创建；两侧并发使用同一
固定 lock inode，不在清理时替换/删除锁。拒绝锁路径或权威路径的链接和非普通
文件。仅复用现有 lease 机制，finite 不复用旧 remove-then-rename fallback 或
last-valid 自动回退；原 legacy reader/源字节不改，新 admission 有针对性回归。

## 7. 格式、hash 与依赖锁

使用独立生产 schema `telysta-finite-project.v1`、`telysta-finite-history.v1`、
`telysta-finite-state-proof.v1`、`telysta-finite-ledger.v1`、
`telysta-finite-dependencies.v1`、`telysta-finite-samples.v1`；不写 planning draft。
均为封闭字段。schema 和算法版本不等于实现已完成。

有限 manifest 固定一个 main head。authority 仍覆盖 project/language identity、
state semantic hash、history head、所有权威 object roots、schema/依赖与显式 native
来源；仅排除根 authority 字段自身。固定 ASCII keys 与 string/null/object 子集
按 ADR-012 §3.2 的规范化/域分离执行；新增 schema 与域名
`telysta-finite-project-authority.v1`，不冒称旧 draft hash。不得漏 hash 新字段。
payload 均先验证为封闭 Rust 类型，再以版本固定的紧凑 UTF8 canonical struct
serialization 计算原始字节 hash；输入 unknown/duplicate keys 不经 Value 静默丢弃。
loader 先验证实际文件原始字节 SHA，再严格解析并重放；不能用重序列化 hash
替代 raw payload hash。state hash、history head、object bytes hash 与 authority
是不同类型。权威对象不得引用本次 candidate manifest/target authority；history
与 ledger 仅以 Operation/Run ID 和已知语言 head 单向关联，不互含对方根摘要。

依赖 bundle 锁 profile、语法/realization/analysis/历史算法版本、RngTree/分布合同、
完整内置规则定义与来源；不依赖运行时源码路径或时钟。新行为改变版本或提供显式
迁移；已冻结祖语与重放 known-answer 持续验证。无经验 payload 时明确空数据锁。

正式根使用共享的 fallible/budgeted 生成路径，不复制洗牌算法。依赖与 Run 锁明确
唯一流 `preview.agglutinative_v1.lexicon`、既有 raw/uniform distribution v1 及
4096 次 raw-draw 硬预算；拒绝未声明流、预算耗尽与 counter wrap，返回稳定的
rng_stream_exhausted，拒绝本次创建。预算计入 Run/执行证据，不计入语言语义。
未触预算时输出与现有祖语字节一致；保留 legacy primitive 与全部 known answers。
当前根任务无 Resume/checkpoint；失败从相同锁重启，不允许借此绕过 raw 预算。

## 8. 与现有合同的逐项覆盖

| 决定/旧前置 | 本切片等价保证 | 未授权范围 |
|---|---|---|
| ADR-007 umbrella | 明确有限根、私有构造、版本 state proof、事务/重放、无双写；本表替代有限切片整体开工门 | 任意 v3、其他领域效应/全量 umbrella 关闭 |
| ADR-008 registry | 固定版本 profile 的 typed enum/特征/词项/配价/词素；新版本不重解释旧 ID | 通用注册表、插件/任意数据导入 |
| ADR-014 identity/meaning/orthography | LanguageId 内 scoped lexical tags；有序零/删空贡献、只读双向分析、明确歧义；拼写独立；全范式 proof | 广义场景语义、融合/重分析、新词类与自定义语言 |
| ADR-009 changes/history | 封闭 typed action、父 head 与前缀、验证事务、逐步重放和输出证明；样例不写语言真值 | 社会采用、usage observation、通用 reducer |
| ADR-010 Genesis | 固定编译配置经独立既有正反任务与新完整范式验证，私有 validated root capability | 任意 Blueprint、多候选 ranking/通用 evaluator |
| ADR-011 identity/ledger | 复用 typed Project/Operation/RunId；父/输入/结果绑定、唯一性/幂等；有限 ledger 为独立版本 schema | Job/Attempt、通用 OperationSpec resolver/调度 |
| ADR-012 publication | 单 manifest、不可变图、lease/CAS、pre/post recovery、未知提交、graph verification；§7 有界生产 hash | 分支/GC/通用迁移/多平台掉电承诺 |
| ADR-013 RNG | 冻结祖语算法/路径、版本依赖锁、跨进程及独立向量；音变无随机 | 新分布、cursor/checkpoint |
| Legacy v1/v2 storage | 保留原 reader/字节/fixture；有限 loader 明确拒绝旧 schema；不覆盖旧项目 | 自动迁移或补造旧历史/意义 |

这是一条可扩展的生产子集，不是长期第二套领域真值；后续模型扩大必须复用算法，
保留/显式迁移有限项目，禁止另建不相认的第三个项目格式。旧格式改动有单独迁移 ADR。

## 9. 接受与交付验证

独立 AI 分别审阅架构/发布安全与语言学身份/重放，绑定本文实际字节与修订 findings；
作者不自批。不等人工专家、完整旧组织 Gate 或远端执行。接受只授权本地开发候选。
代码交付必须实际验证 create/reopen/manual、追加音变/拼写、并发/CAS/幂等、截断/
改 seed/依赖/对象篡改、非法 schema、symlink/foreign primary、每个发布故障边界与
进程锁释放、删缓存重放；未运行的阶段/平台保持未验证。继续采用独立代码反例评审。

## 10. D5-A 第二结构方案的有界扩展（Accepted design / locally implemented，2026-11-04）

本节经独立架构与语言学 AI 接受，扩展 §1 的 profile 范围；不重新解释已有项目，不要求完成通用
Registry/Blueprint/仿真平台。用户已将音频生产后置，语言发音仍是主体能力。

- 新闭集 profile `telysta-isolating-svo.v1` 与原 `telysta-preview-agglutinative.v1`
  共用 typed 音段、Lexeme、有限 Meaning、WordAnalysis 及音变内核。新建时明确选择，
  root/profile 永久固定；旧项目不自动迁移或切换。它是创作方案，不是普遍类型定律。
- 新句架严格为 `NP(S) [PST ta] [NEG nu] V [NP(O)]`，NP 为 `N [PL mu]`。
  PL/PST 是独立词，不能把空格仅插进单个 WordAnalysis；SG/PRS 的零贡献附在相应
  词根 word，不能生成空 word。复数/过去时根 word 不另带矛盾的 SG/PRS 零贡献。
  该方案中无 mu 明确解读为 SG，无 ta 明确解读为 PRS，不当作数/时态未决。
  配价、有生主语、Statement-only 与现有有限词义保持；不借此声称指称/自由翻译。
- 新 profile 使用独立版本 RNG path `preview.isolating_svo_v1.lexicon`，相同的
  有界洗牌/4096预算。旧 path、成功输出、Run/根对象与报告/说明/证明字节保持。
  ancestor、utterance、lexeme/sample profile、报告、依赖锁和重放均取实际 profile，
  不使用全局旧常量猜测。旧数据不迁移；不支持新 profile 的旧 reader 应明确拒绝。
- 新完整范式仍覆盖32个NP槽、8个谓词短语槽和否定词，但 proof 使用独立
  `telysta-finite-materialization-proof.v2` 的 `words[]` 保存真实词界；旧v1不改。
  后继合法性逐槽、逐真实word验证每个阶段，不能将NP/VP拼成一个音变域。
  `[ta,V]` 的范式不是句法不可分块：否定句的 nu 位于二者之间。
  新外层 state-proof 也独立为 `telysta-finite-state-proof.v2`，不全局替换旧v1；
  新构式见证覆盖主宾同时复数，旧v1见证集合不改。根/锁/证明三方profile必须一致。
- 新分析器从实际文本、词形候选、标记顺序和句架重建 Meaning；支持2–7词，
  允许合法词项同音，但两个不同合法 Meaning 仍报告歧义。拒绝重复/倒序标记、
  错配价、缺失/多余词，不用目标 Meaning 帮忙分析。每个NP/VP仅贡献一次数/时态。
- 词句、范式、拼写、当前音段读音与说明同源。词界取真实word，词素界不当词界；
  词末 i 删除不能因下一独立 mu 而保留，元音间浊化不能跨 ta/nu/词根的词界。
- 保存继续复用现有事务/单manifest/不可变图/lease/CAS/恢复；新 profile 的算法、
  proof 和 RNG 依赖分别锁定，加载重算。除上述明确分版的 state-proof 外，
  schema形状不变的对象保留已有外层版本，
  新 profile/算法版本不伪装为旧 profile。未知/错配 profile、依赖和证明必须拒绝。

验收：旧方案多seed的原始JSON/说明/proof及既有项目重开保持；新方案两种语序/
形态结合度的实际正反任务、独立文本分析与音变词界；正式创建/保存/重开、样例/
旧来源分析、当前词句读音与同版说明。音频不作为本片前置；作者与独立AI分开验证。

## 11. D5-B 保存修订的命名分支（Accepted / locally implemented，2026-11-04）

产品任务：从已保存的指定修订创建分支，分别继续音变/拼写；重开后比较同义词句、
实际读音、规则对应与最近共同祖先。分支是同一 LanguageId/词项谱系的独立创作
变体，以 BranchId 区分，不能把另一随机语言/profile称为后继。分支本身不模拟
社群分裂、重分析或真实年代；独立语言身份、借词与接触仍属后续扩展。

- 项目隐含主支 `main`。新增闭集命令 v2 `ForkBranch` / `SelectBranch`，以及
  `expectedBranch` 的显式匹配。BranchId 为有界ASCII本地标识；显示名非空且有界，
  不作身份。分支最多32条，不删除/重用ID、不重置或合并；主支不能重复创建。
  全局 ProjectId、LanguageId、root/profile、依赖与原词项身份保持。
- Fork 指定新ID/名称、来源BranchId及准确sourceHead；该head必须已存在且在来源
  分支当前head的祖先链上，且不早于该分支自己的forkHead；更古老的分叉应选择
  实际拥有该时期的祖支。记录不可变来源branch/forkHead，新分支初始head就是
  该head并成为当前分支；不执行生成、不伪造修订、无新增RNG。来源支head不变。
  Select 只选择已有分支，不能移动其head；选择本来当前的分支拒绝无效提交。
- 每个实际语言修订仍恰有一个parent，sequence是项目内创建序号。新修订从当前
  分支head的实际状态执行，不能从最后创建的修订猜父状态；只推进当前支head。
  所有节点/ledger只追加；每个parent必须早已存在，根恰一次，禁止未来引用/环。
  两branch共用某head时共用同一状态，最近共同祖先沿parent求得，不按label/seed猜。
- 首次分支操作显式提升为 history v2 / ledger v2，history中保存完整branches与
  activeBranch；旧修订、旧ledger项及其head/hash不改。每次load从根重放全部节点，
  按ledger时序重建当前支、来源和各head，再与history分支表完整比较；所有支均
  验证，不只当前支。state proof仍使用该profile原有版本与形状，绑定当前支head
  的实际完整物化；inactive节点也逐个重算state hash。没有内容相同即合并词项。
- 分支图的内容摘要使用独立 `telysta-finite-branches.v1` 域；BranchCommit receipt
  绑定原/结果head、结果activeBranch、分支图摘要及不变样例根。fork/select不改变
  音系/语法，不伪装LanguageCommit；所有执行ID/幂等key仍项目内全局唯一。
  BranchState不引用ledger/manifest，避免自引用。v2的语言/样例操作也须明确匹配
  expectedBranch；提升后的项目拒绝新的v1写请求，旧key准确重试仍先lookup返回
  原receipt和当前项目，不因后来切换分支倒退或重复执行。
- v1请求不新增null字段或改变原始hash；v2必须提供expectedBranch字符串，
  missing/null/unknown variant拒绝。全局expectedAuthority与expectedHistory/CAS
  保留，切换分支也算authority变化；两个窗口不能仅凭相同head覆盖彼此的选择。
- 提升后的manifest显式 `telysta-finite-project.v2` 和authority域
  `telysta-finite-project-authority.v2`，字段形状及唯一发布点不变，所有branch信息
  经history root被覆盖。loader核对manifest/history/ledger的分支版本一致；旧v1
  项目只读不提升。writer复用objects/固定lease/CAS/no-replace/恢复/清理已知结果，
  pre v1→post v2是可恢复提交，v2不能降回v1。未知旧reader明确拒绝，不隐式迁移。
- 样例仍为项目workspace，sourceHead唯一绑定实际旧状态；分支切换只重新派生
  当前分析，不改原文/source/profile/旧分析，不自动成为canon。共有head的来源
  不虚构branch专属历史。canon确认与修改影响仍由D5-C接入。
- 客户端当前分支、创建来源与只属于该支的历史路径清楚可见；查询/手册标明
  所选branch/head，跨支比较用同一个合法Meaning、实际typed pronunciation与
  可追踪词项。导出包含分支/共同祖先证据。未确认写请求仍先本机保存并原key重试。

验收：两profile分别从旧head分支→各自不同变化→切换/重开→共同祖先与规则/读音
对照→继续保存；源支与原样例不改。覆盖过期authority/branch/head、同head不同支、
伪造来源/未来parent/分支表/receipt、缺失inactive对象、旧key重试、旧v1字节与显式
提升前后全部发布/恢复边界。原生IPC/平台验收仍单列，不以浏览器替代。

工程参考：[Git glossary](https://git-scm.com/docs/gitglossary.html)的命名head/parent
区分及[git-fsck](https://git-scm.com/docs/git-fsck)的可达对象完整性检查启发本节；
Telysta采用自己的typed事务与语言重放，不调用Git当项目数据库，也不把分支当语言学模型。

## 12. D5-C1 来源绑定的作者确认（Accepted / locally implemented，2026-11-04）

本节设计先由独立架构与语言学AI接受，随后生产writer、客户端、完整回放及故障
恢复已完成本地验证和独立代码复审。接受范围限该有限模型，不包含通用canon
约束编译器、原生IPC、跨平台发行或作者可用性认证。审阅输入与接受记录见
[AI本地开发记录](../evidence/AI_LOCAL_DEVELOPMENT_V1.json)。
产品任务：作者先保存材料，明确选择保留原拼写/未决意义，或关联现有词项/有限
Meaning，再确认；关闭重开仍可区分来源、作者决定和程序分析。撤销留痕，不能
默改旧决定。本节仅增加作者意图记录，不增加词项、别名、发音、语法或语言修订。

### 12.1 身份、来源与决定

- `CanonId`为项目内唯一、非空、有界ASCII本地标识，永不重用。确认只引用已经
  保存且当前存在的SampleId，并提交`expectedSourceHash`：以独立域
  `telysta-finite-canon-source.v1`对完整规范SampleRecord求SHA256。来源hash不是
  新SampleId或语言身份；显示文字、词形、注释均不作词项身份。
- 每条确认保存完整不可变SampleRecord快照、source hash、确认时的当前head与
  BranchId、OperationId/RunId、非空作者原因和显式binding。来源head/profile/
  dependencies/原分析仍取该样例真正来源，不能换成确认时head。确认时branch仅
  是决定来源；确认在项目workspace内有效，不随切支丢失，也不声称共享head由
  某分支独占。同一SampleId最多一条活跃确认。
- binding为闭集：`UndecidedSpelling`、`Lexeme { id }`、`Meaning { meaning }`。
  UndecidedSpelling仅适用于SurfaceText，明确含义及读音未定。Lexeme仅关联
  SurfaceText，typed id必须严格属于该项目LanguageId/profile/现有Lexeme；
  Meaning必须通过确认时有限profile的验证。MeaningRequest样例只能关联自身
  完全相同的Meaning，不得假借确认改写其typed输入。
- SurfaceText的显式词项/Meaning关联是作者意图，不宣称文本已可生成/分析。
  原文的独立gap/歧义必须同时显示；关联不能消除gap、导入词库或指定未给出的
  发音。拒绝foreign LanguageId/profile、未知词项/字段/版本、不支持Meaning、
  缺失样例、source hash失配和不适用的binding。telysta/weiser默认保持原拼写、
  未决含义/读音，不替作者自动选择任何语义格位。
- 撤销只引用已有且活跃CanonId，追加独立撤销记录，含撤销时head/branch、
  execution IDs及作者原因；旧确认和来源快照不修改。重复撤销拒绝；原key重试
  按原幂等规则返回旧receipt。撤销后可用新CanonId再次确认同一样例。
- 活跃确认的来源样例不能删除，语言/样例组合请求也不能暗中删除；必须先显式
  撤销，再单独删除。删除后仍保留决定及来源快照，SampleId/CanonId均不重用。

### 12.2 有界格式与唯一事务

- 首次确认显式使用`telysta-finite-command.v3`的`CanonConfirm`，后续可用
  `CanonRevoke`；沿用全项目幂等键、expectedAuthority、expectedHistory、
  必填expectedBranch（未分支也填main）和现有唯一事务。新v3不得用于新建根；
  未启用canon的项目首次v3必须是实际确认，不隐式提升普通语言/样例请求。
- 样例对象显式提升为`telysta-finite-samples.v2`，保留原samples，另含只追加
  的canon决定日志；首次确认前不写空日志。旧samples.v1字节及旧请求/ledger项
  保持，旧读取不自动提升；v1夹带canon或v2缺日志必须拒绝。
- 首次确认同时将ledger提升为`telysta-finite-ledger.v3`。新增CanonCommit receipt
  绑定当前language head、active branch、原/结果samples root和CanonId。确认/
  撤销仅改workspace与包authority，不新增语言revision，不改state proof、词项、
  原依赖锁或RNG。历史schema仍按是否有分支使用现有v1/v2，不因canon强行改史。
- 启用后的项目所有新请求用command.v3；旧v1/v2准确重试仍先lookup返回原结果。
  Canon全部撤销也不降级。之后fork/select照原规则显式形成history.v2，ledger
  保持v3；branch/head/authority检查及所有分支全图重放继续执行。
- manifest与authority域显式提升为`telysta-finite-project.v3`和
  `telysta-finite-project-authority.v3`，保留原有五个核心文档的内容寻址根、显式空
  usage corpus根和一个可变发布点。
  loader核对canon samples/ledger/manifest版本一致，按完整ledger从零重建所有
  确认/撤销、来源与分支，再比较五文档；不能信任缓存或仅验证活跃确认。
- 复用原lease/CAS/no-replace/恢复协议；pre v1/v2→post v3、v3追加与撤销均需
  故障矩阵。旧reader应明确拒绝v3，不自动丢canon后当旧项目打开。语言proof
  及既有language revision/Run对象不重写，不把作者决定混成语言学变化。

### 12.3 查询、客户端与验收

查询应明确来源样例/旧分析、binding、确认与撤销位置/原因和当前派生分析；
客户端从Rust获取source hash及可关联的typed词项/Meaning，不能自行推断语义。
确认使用实际选择的来源及所查看authority，写前进入原持久pending，未知结果先
恢复/原key重试。作者文字用textContent/安全fence；修改输入或项目使迟到结果失效。
旧纯读envelope和正式存储版本分开，不把envelope v3误称新manifest已启用。

验收：两profile的telysta/weiser未决原文确认→保存重开→切支/继续音变后确认
原文与来源不变→显式撤销→重开保留历史；合法词项/Meaning意图及独立gap并列；
伪绑定、重复ID/撤销、source hash/branch/authority失配、删除活跃来源、旧key重试、
篡改撤销/非活跃图、旧对象字节和升级/追加/撤销崩溃边界全部检查。D5-C2再把
已确认内容接入修改影响检查；本节不宣称canon形式约束编译、任意翻译或自然度。
