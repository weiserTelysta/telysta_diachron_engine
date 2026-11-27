---
document_type: adr
decision_status: accepted
implementation_status: in-progress
normative_scope: target
last_verified: 2026-11-06
owner: "ai:/root (implementation coordinator)"
reviewers:
  - ai:/root/lexical_formation_design_review
  - ai:/root/reference_scene_storage_review
---

# ADR-018：专名词形、个体指称与短场景

## 1. 当前授权与实际任务

**Accepted（有界设计，2026-11-06）。** 独立身份/来源/保存复审接受冻结v2，
授权按§8分片实施；纯内核、有界正式v6保存及完整新应用已完成本地独立复核
（§11/§12/§13），薄桌面仍在接续。隔离Rust原型
不授予正式身份、DAG或writer能力，也不作为新writer已通过的证据。
接续已接受的ADR-017有界词汇流程，按PDP §22.9推进专名、说话者/受话者和
短场景。ADR-014仍是Proposed，本文不实施State v3或替代其整体模型。

交付须能：明确声明角色/地点/物体等个体；创造实际有读音/历史的单词专名；
在相同词序下使用名字、第一/第二人称及已有名词表达；换说话者时正确理解
同一个“我”；在一个上下文中允许同名指不同个体；编辑并保存短场景、保留
原始行及上下文，重开/切支/音变后分别展示原文和当前读法；确认/撤销意图及
影响保护；导出同版注释台词和练习。不能仅把名字塞进label或给固定样句换词。

本片沿用两profile/四谓词/简单陈述句，先支持单词专名、单数个体指称与可选
独立一/二人称方案。多词专名/称号、群体/包括式、零照应、三人称回指、所有/
性质、问句/命令、情感/证据性和复句继续原主线；不称全面语法已经实现。

## 2. 依据和取舍

- [UD PROPN](https://universaldependencies.org/u/pos/PROPN.html)：名字词与普通词
  的用法分别考虑，不把首字母大小写当作身份，也不据英语给所有语言套同一结构。
- [UD Person](https://universaldependencies.org/u/feat/Person.html)及
  [PronType](https://universaldependencies.org/u/feat/PronType.html)：一/二人称与
  交际角色有关，人称还可由动词等表达；本片独立代词仅是一项有界创作方案。
- Lalox PDF p.19：区分专名与普通词及其显式转用；不复制分类字/专有词库。
- Hymmnos教程PDF pp.30–32：讲述人、命题主语和立场不能混同；当前实现说话者
  身份，不把“讲述人情绪”偷偷等同于主语有生性或新增时态。
- REON PDF pp.2–3的模块/主语表达：采用作用范围须显式的原则；不把参考中的
  符号当宿主可执行权限。三个原资料及提取范围沿PDP §1.5保留。

UD是注释框架，参考教程是特定创作语言，均不自证新生成语言的自然度。
普通名词Sense、名字词形、个体和说话者身份分别建模；英文/中文标签不参与
逆向猜义、确定指称或自动分配语法特征。

## 3. 身份及世界资料边界

| 对象 | 身份/所有权 | 权威范围 |
|---|---|---|
| Referent | 新typed `ReferentId {projectId, key}` | 项目作者的个体记录，不是词义/生物学本体 |
| 专名词项 | 沿用语言scoped `LexemeId`，独立ProperName类 | 语言中名字的完整词形和语法特征 |
| 一/二人称语法词 | 同一LexemeId体系、明确role | 可选单数独立方案，不与名词Sense混同 |
| Scene/Line | project-scoped typed key，行另有唯一source sample id | 场景及有序行的持久身份 |
| Context中的命名关联 | `(name LexemeId, ReferentId)`显式关系 | 此场景行可访问的命名用法，不是全语言唯一映射 |

Referent/Scene/Line的key均为1..128字节ASCII字母/数字/`-`/`_`的非显示键。
这些新typed wrapper不改变EntityId v1的kind parser或旧ID算法；不复用Sense
或Intent冒充个体。LexemeId仍由Rust现有factory派生，普通名词、名字和代词
的全图mint互斥；名字不能借另一容器重复使用已在兄弟支占用的LexemeId。

Referent有作者label/definition及版本。改显示资料保留同一个Ref，追加不可变
资料修订；不重新派生身份或改旧行的资料快照。Ref记录不含由物种推定的语法
animacy，也不因“地点/物体”标签自动禁止说话。当前有限语法需要的有生性
由名字或代词的语言特定记录明确声明，不从世界设定标签推断。

同一名字词可以在上下文中关联两个个体，同一个体也可以有多个名字。只改
上下文关联不改变语言state hash；创造/演变名字词形改变语言状态。不得把整个
角色资料库或SceneFacts放入语言状态，也不能由生成结果反写世界事实。

## 4. 名字及代词的语言实现

新`ReferenceLanguage`包裹已有词汇组件，维护专名词项与可选独立代词。
名字的来源为当前typed音段，或已有合法NominalExpr的当前单数完整形式。
后者是显式转为名字，不改变原Sense；与普通词表面相同会有真实分析歧义。
直接创造名字不自动插入一个同形普通名词Sense，避免使所有名字必然歧义。

名字为本片声明的单词、不变单数方案：无自动PL后缀/粒子，不接受调用方
把名字改成复数来暗示群体。它是本片选择，不是所有专名的类型学规律。
名字的ordered来源/实际形成head/branch/规则前缀、canonical base和语法animacy
均保存。当前形成后只应用未来规则；不把过去音变再施一次。派生来源、真词界、
全词投影、元音/长度检查和absolute trace沿用同一核心，不复制另一套音变器。

独立代词可显式禁用，或提供speaker/addressee两项当前typed词形及各自LexemeId。
不从SOV/SVO标签自动插入mi/ti，也不偷偷引入作者排除的祖语音。默认建议若有，
须展示实际参数，经作者显式选择；本片新词的typed当前音段不冒称祖语生成偏好。
禁用时请求Deictic返回明确gap，不能默默换成名字或省略主语。代词也有形成
前缀、完整词形及未来演变，词形失效使整个候选失败，不能留下只有部分可用的层。

旧LexicalLanguage保持旧组件关系和原输出。新层活跃后，公共generic evaluate/
analyze必须走完整关系；旧组件getter须明确标成component，不再次暴露“完整
语言唯一读法”实际上忽略名字/代词的通用API。

## 5. 指称、交际角色与分析

```text
Mention = Common { phrase: LexicalNounPhrase }
        | Named { name: LexemeId, referent: ReferentId }
        | Deictic { role: Speaker | Addressee }

ReferenceMeaning = subject: Mention, predicate: PredicateRef,
                   object: Mention?, polarity, tense, speechAct

ContextInput = speaker: ReferentId?, addressee: ReferentId?,
               names: [(name: LexemeId, referent: ReferentId)]
```

Context由独立的场景/操作输入提供，不能从目标Meaning自动合成。实际Ref必须
属于本项目并已声明，关联不得重复、指向外语词项或引用未启用的名字词。
新增名字仅语言定义，不在没有关联的情况下自动决定它是谁。
Context的语义规范值固定为speaker、addressee和按typed名字ID/Ref ID排序的
pair列表；空角色显式为null，相同pair重复拒绝。同名关联不同Ref合法。输入
顺序不赋予优先级；以下“Context相同”指此规范值相同，不比较Ref显示资料。

上述为创建来源时的验证。重开旧行/切支后的当前投影保留原Context，不因某个
未使用的名字关联在当前支缺席而使独立代词或其他仍可表达的台词失败；实际
Named路径用到缺席词时才给相应gap。上下文资料和当前可用词形分别校验。

Named要求其pair在Context中明确许可；Deictic按该行speaker/addressee求值。
同一句“I…”在换角色后可指不同Ref，词形不必变化；缺角色产生typed gap。
普通名词仍是原LexicalNounPhrase，不会因为它有生或label恰好相同而自动绑定
到某个角色。报告分开保留原Mention路径和解析的个体，不能以同一Ref为由抹去
不同名字、代词或普通词项的结构身份。

生成/分析共用实际句法贡献和词界，沿原配价、有生主语、SG/PL、PRS/PST、
NEG和Statement限制；不同表达仅替换相应NP槽，不复制词缀/时态/否定字符串。
新增分析须同时考虑普通名词/生产式、名字和代词，不先让旧analyze抢答。
文字分析只接收text和独立Context，不接收目标Meaning。多个名字关联、同音
或同形保留真实结构歧义；本片不做话语消歧。Context不足与词形未知分别报告，
不能过滤掉未解析路径后宣称旧普通词读法唯一。

缺指称的候选先保留为未解析路径，只有它通过其余句法/词形并形成完整句子，
才影响最终Context缺口；不能在某个不可能的局部NP上提前中止。例如名字与
否定粒子同形但没有命名关联，不能使一条结构明确的普通否定句失效。预算耗尽
不返回此前找到的部分唯一结果。

旧MeaningRequest/LexicalMeaningRequest仍保留原输入类型，仅生成时显式适配
为Common路径；独立读法用实际head的完整关系。旧SurfaceText不隐含新角色；
若新层出现名字/代词路径而缺Context，报告缺口/歧义。旧source head按其原
contract求值，原来源字节/原分析不随新层或当前角色改变。

## 6. 场景、资料版本与来源

Scene为有序行，每行可以是新的带Context原文/Meaning，或明确复用已有行的
原source。保存派生实际source head、语言contract、Context绑定及所涉Referent
资料版本快照，调用方不能导入cached evaluation或birth plan。说话者标签、场景
说明和作者备注不是台词语义的解析提示。

场景编辑追加完整SceneRevision，使用实际expected authority及expected scene
revision；新行或改输入得到新唯一source id，未改行明确复用旧source hash。
重排、删除当前行或移除工作样例不抹去旧SceneRevision/SourceRecord。当前场景
视图与原文/原Context/原资料版本分别展示，不把“改一句”变成改写所有旧行。
未知原文允许保留gap；typed Meaning不得被另一次确认偷偷换意思或换Context。

DeclareReferent提供新ID/label/definition；UpdateReferent提供实际expected资料
revision及新label/definition。SaveScene提供Scene ID、显式nullable expected
SceneRevision（创建必须null）、显示资料及完整有序行；Line ID必须未mint或
已属于此Scene。Ref资料revision及SceneRevision都是Rust从规范内容、实际parent
revision和DecisionContext派生的domain-separated SHA256，分别用
`telysta-referent-revision.v1`及`telysta-scene-revision.v1`，不接收缓存修订。
label≤256B、definition/annotation≤2048B；显示文本不能影响ID或语言分析。

### 6.1 SourceRecord及保留来源

新增两个SampleInput闭集variant：`ReferenceSurfaceText {text, context}`和
`ReferenceMeaningRequest {meaning, context}`。旧三个variant不加默认Context。
新输入保留规范Context，source增加`sourceReferenceContext`快照：schema为
`telysta-reference-context-snapshot.v1`，包含规范input及其中实际涉及的Ref
资料修订ID/完整记录。快照由保存时账本前缀中的registry派生，不接收调用方
的资料记录。仅实际source head已启用Reference层时增加
`sourceReferenceContract`；项目格式6并不意味着此字段存在。无层的原文输入
可记录`ReferenceLayerNotEnabled` gap；typed ReferenceMeaning不能在无层head
保存为一个伪成功结果。未知Ref、非法Context仍是无效请求。

旧SampleRecord的两个新字段absent，解析显式null拒绝，序列化不补null；旧字节/
`telysta-finite-canon-source.v1` hash保持。新Some字段及原Context、所用资料版本、
实际source contract和original evaluation都进入同一个完整source hash。资料
快照来自保存操作的实际资料前缀，语言求值来自声明的实际source head；两者
不是同一条历史轴，不能从语言head反推当时world资料。

Scene source复用这一SampleRecord和唯一全局source id，独立快照保存在场景
历史。统一resolver只查working samples和SceneRevision保留来源；同ID在多个
位置必须是同一规范SourceRecord、同一hash，否则拒绝整个对象。仅存在于已
撤销canon快照的旧来源不因此变成可再确认的来源。旧active canon来源仍须先
撤销才能从working samples移除，Scene保留不豁免此规则；撤销后移除的Scene
来源仍可通过明确的Scene保留记录再确认。非Scene旧来源沿旧移除语义。

`SaveScene`的每行明确选择`NewSource`或`UseExistingSource {sourceId,
expectedSourceHash}`。前者派生新Record；后者只锚定resolver中的实际来源，
不重新求值、不补Context、也不mint第二个同ID来源。Scene第一次锚定已有
working source即保存其不可变副本。改text、typed meaning或Context必须新建
source ID；同一Line可指向新source，但既有SceneRevision和确认不改写。

### 6.2 Canon闭集与两份Context

新增两个binding：

```text
NamedReferent { name: LexemeId, referent: ReferentId, context: ContextInput }
ReferenceMeaning { meaning: ReferenceMeaning, context: ContextInput }
```

这里的context是**作者显式提供的intentContext**，不是编辑器当前值或从Meaning
反推的默认值；它进入原请求hash。确认记录另存派生的intentContextSnapshot，
其schema/资料选择同§6.1，并保留确认时实际language head/branch。绑定及所用
词形按确认时head验证；Ref必须在确认时资料前缀存在。NamedReferent要求该
名字可用且pair被intentContext许可；ReferenceMeaning须在此Context下可生成。
它们都不证明原文已有此读法或读音，不能用intentContext辅助原文分析。

| 来源input | 允许的新增binding | Context及原意规则 |
|---|---|---|
| 旧SurfaceText（无Context） | 两种均可 | 必须独立显式给intentContext；不补写sourceContext |
| ReferenceSurfaceText | 两种均可 | 可明确选择不同于sourceContext的intentContext，记录作者意图，不重释来源 |
| ReferenceMeaningRequest | 仅ReferenceMeaning | Meaning及规范Context必须等于source原输入，否则拒绝 |
| 旧MeaningRequest / LexicalMeaningRequest | 两种均不可 | 保持v5已有binding矩阵，禁止增加原输入没有的个体/角色 |

ReferenceSurfaceText也可沿原文规则使用旧UndecidedSpelling/Lexeme/Sense/
Meaning/LexicalMeaning binding；无Context的旧含义仍是Common路径，不暗补Ref。
ReferenceMeaningRequest不允许旧binding降级丢掉Mention身份。旧typed输入中
Meaning→LexicalMeaning的既有显式builtin适配保持，不扩展为ReferenceMeaning。
作者要把旧typed台词改为个体指称，必须创建新contextual source，可复用Line。

typed相等比较不含Ref的label/definition/资料修订ID：同Ref改显示资料后可以
确认同一typed意义；原source仍保留旧显示版本，确认快照保留确认时版本。
撤销只要求原确认仍活跃，不要求当前支仍有原名字/Reference层；重放在原确认
前缀验证其合法性，不能用最终当前head否定历史确认。

具体反例：原文S的speaker=A、当前编辑器speaker=B，确认Deictic(Speaker)
只有显式intentContext=B才产生“意图B”；source及其当前语言投影始终用A。
若S是typed ReferenceMeaningRequest，此确认因换Context拒绝。旧无Context原文
可以在后来创造名字N后显式确认Named(N,B)，不因此获得“原文当时已读成N”的
证据。报告分列sourceContext/source reading、current-language reading（仍用
sourceContext）和intentContext/intent realization，不能以一个“当前含义”覆盖。

Referent改label不改变Ref；旧SceneContext保留所用资料版本。当前语言求值仍用
该行原Context，另列当前资料供作者对照，不自动采用当前编辑器的speaker。
切支缺名字/层时返回typed gap，原场景/确认保留，可撤销；不按同label重绑定。
“台词生成成功”不证明所述事实为真，不把场景执行成世界模拟或魔法代码。

## 7. 有界保存路线和兼容

### 7.1 首笔升级及层激活

仅在本ADR相应范围独立接受后实施正式v6后继；不新增v6 CreateRoot、不改
既有根或base dependency lock。任何现有v1–v5项目可由下列新command6首升：

| 首笔v6操作 | 条件 | 语言head及state hash |
|---|---|---|
| DeclareReferent | 新project-scoped Ref；尚无Reference层也可 | 不变 |
| SaveScene | 新Scene和合法来源；带Context原文可有无层gap | 不变 |
| EnableReference | 当前head已有Lexical层，尚未启用Reference | 新语言revision及Reference proof |

UpdateReferent、CoinName、SetDeicticWords及旧操作不能作为首升动作；不合法
首升不产生部分v6状态。已格式6的项目所有新请求均command6，包括旧支上的
EnableLexicon、普通样例/canon/分支/音变操作。请求仍必须有实际expected
authority/head/active branch（含main）。旧键精确匹配先于新版本要求/CAS，返回
原receipt和当前图，不用新版本改写旧请求。三项状态分别报告：格式6、实际
head的Reference激活、canon journal是否存在；workspace-first不激活任何语言层。

EnableReference可选择无独立代词或完整speaker/addressee pair；实际已激活head
再次Enable拒绝，继承激活的子支不重mint。另一个未激活旧支可独立Enable，
使用新的代词IDs及其实际形成点，不能重新mint兄弟支已用ID。新增
SetDeicticWords只在活跃层上显式设置新pair或禁用；新pair用fresh IDs，旧代词
留在历史并占用累计额度；禁用不关闭名字层。Same-value无变化操作拒绝。

### 7.2 对象与合同版本（规范）

以下是v6后继的精确格式路线；数字不代表已实现。旧对象内容寻址文件永不
改写，新manifest只选择本次完整对象roots。不是所有旧root都保持不动。

| 对象/域 | v6后继值 | 条件/保持项 |
|---|---|---|
| command | telysta-finite-command.v6 | 升级后全部新请求；旧receipt内仍原版本 |
| ledger | telysta-finite-ledger.v6 | 旧entries规范字节/顺序保持，新entry使用下述ReferenceCommit |
| manifest / authority | telysta-finite-project.v6 / telysta-finite-project-authority.v6 | 同一次发布；origin版本同manifest |
| history doc | telysta-finite-history.v5 | 首升即用；旧revisions/head/hash和branch table保持；仅外层版本不是语言修订 |
| samples doc及内嵌canon | telysta-finite-samples.v4 | 首升即用；旧Source/Decision新增字段absent，保持旧记录/hash |
| 旧head state/materialization proof | 原v1–v4 | workspace/格式升级不生成新语言证明 |
| 活跃Reference head proof / materialization | telysta-finite-state-proof.v5 / telysta-finite-materialization-proof.v5 | 覆盖完整Lexical组件、名字/代词及实际历史，不含world registry/Scene |
| Reference语言contract | telysta-reference-contract.v1 | 锁定kernel/relation/report/formation/字表/限制版本；source只按其实际head派生 |
| reference workspace | telysta-finite-reference-workspace.v1 | 首升必有，含schema/project scope、Ref资料修订及Scene历史/完整来源 |
| Context snapshot | telysta-reference-context-snapshot.v1 | §6.1；source及intent分别派生 |
| base dependency lock | 原telysta-finite-dependencies.v1或v2原字节 | 不给旧根换依赖；新contract由实际Reference层独立锁定 |
| usage corpus | 原telysta-finite-usage-corpus.v1 | 保持原root；本片不暗自生成usage事件 |
| recovery | telysta-finite-recovery.v2 | 新command6的准备记录，容纳v6完整root集合及old→6首升；旧v1仍可恢复 |

manifest在既有history/proof/dependencies/ledger/samples/usageCorpus六roots之外
新增必需`referenceWorkspace` root；旧v1–v5不得出现该字段。world资料写入
不改语言proof/root/hash；history/samples在首升时因外层版本改变root，之后若
内容不变则保留root。EnableReference/CoinName/代词设置/后继音变才改变相应
语言revision、history/proof；Scene及canon各按实际内容改变workspace或samples。

v6新增result闭集包装`ReferenceCommit {transition, activeBranch,
parentReferenceWorkspace, resultReferenceWorkspace}`。parent为首升时显式null、
其后为实际旧root；result必为实际候选root。transition保留现有四种LedgerResult
完整字段，并新增`ReferenceWorkspaceCommit {languageHead, parentSamples,
resultSamples}`用于资料/Scene写入。它允许samples不变但workspace必须变化；
旧WorkspaceCommit仍按原规则要求samples变化。所有v6提交均有此包装，分支
操作也绑定选中后的activeBranch及相同workspace root；世界资料不是分支私有。
语言提交保留实际parent/result head/state，workspace/canon则保持languageHead。
不把自身ledger/authority hash放入回执形成循环。before/after workspace、samples、
language状态由完整重放逐笔重新派生，不能信任客户端回执或cached projection。

正式loader按账本时间验证registry资料版本、source/intentContext、名字形成
head/branch、全图mint及receipt；还必须验证扩展前缀，不能只验证最后快照或
当前支。原lease/CAS、全部raw对象hash/闭集解析、完整重放和单一manifest发布
点保持；referenceWorkspace加入同一个preflight/写入/恢复图，不能先单独发布。

### 7.3 计数、所有权及预检（规范）

| 对象 | 身份/计数单位 | 上限和计数域 |
|---|---|---|
| 旧普通名词/Sense | 原LexemeId/SenseId | ADR-017的全图累计128/128保持，不被新名字/代词占用 |
| ProperName | LexemeId，一次mint | 全项目全支累计128；与所有类Lexeme ID互斥 |
| Pronoun | LexemeId，一次mint | 每head当前0或2，分别speaker/addressee；全图累计128（最多64次fresh pair） |
| Referent | ReferentId，一次声明 | 全项目累计128；资料修改不重mint，删除不释放 |
| Referent资料修订 | 声明及每次修改一个新revision | 全项目累计256；旧修订不可改写 |
| Scene | SceneId，一次创建 | 全项目累计16；修订保留同Scene，删除不释放 |
| Line | 项目全局LineId，固定所属Scene | 全项目累计256；同Line修改/重排/再显示不mint，禁止迁移到另一Scene |
| SceneRevision | 每次成功SaveScene一个revision | 全项目累计64（含创建）；每Scene当前最多16行，同revision不能重复Line |
| 场景来源 | 首次被任一Scene锚定的唯一source ID | 全项目累计128；新来源和首次锚定working来源都计1，复用相同source不再计 |
| Context | 每份规范命名pair | 最多16；speaker/addressee另为0..2 Ref，不消耗pair槽 |

全图ID互斥与分项容量是两项检查：普通名词已达128仍可创名字；旧满额并不
授权换容器重用同ID。名字来源深度、完整音段和句子限制沿已有有界内核。
source ID原有全图不重用规则保持；不在Scene中的工作样例不计入场景来源额度，
但仍受旧样例/字节界限。一个旧source可被同Scene多行或不同Scene引用，不改变
它的内容；不同Scene必须各有自己的Line ID。删除后重新显示同Line ID只能在
原Scene作后继修订，不是第二次创建；另一个Scene用该ID拒绝。

所有累计项涵盖不活跃分支及历史；原键精确重试不增计数，移除/禁用/切支不
释放。首升、mint及每次候选必须完整预检。字节界限保留manifest32KiB/
object8MiB/recovery128KiB；完整请求、所有准备阶段recovery及全部候选对象须
在任何准备记录/对象写入前过界限检查，超限拒绝整个候选，不截短/删旧来源。

应用新v8完整关系尚未接入时，旧应用须拒绝不完整投影；已提交回执不因报告
失败丢失。随后接入薄客户端：Ref/名字/Context选择、双角色台词、修改前影响、
来源与意图/资料对照、原请求pending/retry及同版教学/导出。JS不创建语言真值。

## 8. 实验及实施分片

1. 隔离Rust反例：复用现有真实词形/句法/transform，验证名字不强制普通词义、
   同名不同人、角色切换、旧名词PL、时态/否定真词界、形成前后和拼写，明确
   不自证项目DAG/正式保存。无正式改动时不刷新旧fixtures/锁。
2. 独立设计审阅，修正已复现模型/身份/来源问题。Accepted不代表实现已完成。
3. 生产纯内核/报告/教程，保持旧关系字节，真实生成/独立分析及独立实施复核。
4. 正式global refs/scenes/name history/source/canon writer与全图重放，旧字节/
   lease/CAS/精确重试/真实退出/恢复验证与独立复核。
5. 完整应用与薄客户端的实际双角色短场景，原文/Context/当前意图、未决输入、
   候选/保存/重开/切支及独立读法，不能只导出固定剧本。

必须反例：同名两人/同人多名；缺speaker；交换speaker/addressee；同标签不同
Ref；world label变化不改语言身份；与旧名词/代词合流；同长异支规则前缀；
晚生名字不回放旧规则；当前支缺名字但旧来源可重开；typed原意/原Context
不被确认改写；场景改行不改旧source/旧confirm；直接改值/迟到/丢响应不重写。

原型/设计证据后补实际命令、subject hash和独立结论，不预填通过或接受。

## 9. 当前隔离证据（2026-11-06）

`experiments/reference-scenes/run_probe.py`在新target目录复制当前core，离线
保留生产锁中的依赖版本/checksum，仅在副本query测试子模块注入probe。复用
实际名词/生产式路径、typed语法贡献和transform，以真正的NP槽替换组合名字/
代词；没有按表面字串找占位词，也不复制一张语法词缀表。

15项原型测试通过：名字不附送普通Sense、两profile roundtrip、同一“我”换人、
旧名词PL/时态/否定真词界、缺角色/禁用代词、同名两人/同人多名、普通词显式
转名的真实歧义、晚生名字及保守拼写/absolute trace、同长异前缀与无元音候选
拒绝、有生性与世界label分开、资料改名不换Ref、不可能局部路径不提前失败、
未使用缺席关联、外语/budget/长度及两行真实Rust场景报告。

实际产物`target/reference-scene-spike/run-medcr80k`，原输入/锁/日志另存
`target/reference-scene-design-closure/prototype-*`及prototype-input。第一轮缺少
隔离编译所需的既有data manifest，补齐后再跑；第二轮10/11通过，暴露原型
把结构Ref作JSON对象key的序列化错误，改为显式行列表后完成15/15。失败不算
通过，正式生产源码/锁/fixture全未改。本节是执行说明，所执行设计正文原字节
在prototype-input保留，不把后附证据文字冒称为此前执行的输入。

限制：原型只有纯输入/声明形成点，不自证项目DAG、全图ID/额度、WorldRegistry
资料版本、SceneRevision/canon、原子保存或应用/桌面；没有完整production
schema/import path。原型测试通过本身不授予设计接受，也不表示功能已正式交付。

## 10. 独立设计接受记录（2026-11-06）

冻结v1的66输入索引SHA256为
`b3b944df9399fcb83b72fdc9e5fe8fa7cdd161a862ade169a3143bf55cbfa30b`。
`ai:/root/lexical_formation_design_review`独立运行15原型及5新增反例，共20项
通过；纯语言方向未复现P0/P1，指出D-REF-01 Context/canon设计缺口。
该会话后来额度终止，没有v2接受结论；不代其签署或把失败当审阅通过。

`ai:/root/reference_scene_storage_review`独立完成两项现有v5基线实验，指出
F1逐对象升级/回执、F2 source/intentContext、F3跨支额度/Line计数三项P2。
修订后仅ADR正文改变，v2的66输入索引SHA256为
`b2e6d89a84872662446c73a6b79bd286c7db7cc02effd534926a52924282275b`，
所审正文SHA256为`a21c994031d6f79c0a2e4316eb871be520e8d930e1995a462eb723a7779a9b53`。
其本人定点复核source A/editor B、旧无Context晚生名字、typed相等/资料改名、
版本/回执和计数反例，关闭F1–F3，建议接受本文有界身份/来源/保存设计，无开放
finding。D-REF-01所指合同问题由该实际复审覆盖，不声称原语言会话已复签。

实际报告：
`/home/weiser/.cache/telysta-ai-reviews/reference-scene-storage-20261106-v2/review.md`，
SHA256 `4a728e2a526886e405cea8f61b24ae32e65068e394e2fd3af2797f7c7b14789d`。
初始报告/实验和v1/v2正文副本在evidence及target设计闭包保留。接受仅据实际
独立设计意见，状态注记/本节是审后增补；不冒称这些后增文字已被原报告读取。
没有以设计接受推导新kernel/writer/故障矩阵/应用/桌面、自然度或原生IPC完成。

## 11. 纯内核实施接受（2026-11-06）

`preview::lexical::reference`已实现本文纯ReferenceLanguage/Context/名字/独立角色
方案、完整生成与独立分析、后继音变、报告及同版教学篇。没有公开Deserialize/
import，没有正式registry/DAG/Scene/source/canon writer或v6保存；§7仍为后继
实施合同，不能从本片接受推导正式持久化完成。

v1完整core207项/20套通过。随后只改私有Slot为Box及教学可读性，v2定向115项、
Rust1.88 core all-targets严格Clippy及application check通过；8次CLI给12台词，
四份JSON报告与v1逐字一致。教学提供角色、主宾语、时态/否定、逐词用途及练习，
完整结构证据折叠保留；作者标签/定义/注释独立安全fence，不参与猜义。

独立`ai:/root/reference_kernel_independent_review`实际审阅v1，再对v2两项delta
复核，无开放finding，建议接受有界纯内核。其v1实际122项不重复测试/640句
有限oracle；v2按项目1.88另30 integration及private前缀、严格Clippy、8 CLI通过。
新工具链旧lint失败与v1/v2验证范围分开保留，不冒称v2全207或作者使用认证。

所审66输入索引SHA256为
`64c314d2cb00d8e7a55fd3601bb62edd328caed585e010f4616f8d0330ffe59c`。
实际v2报告SHA256为
`e8c215bead794245ca911a436d49b8647677e4bc40eb96b11796c8dcf3f2029b`，
原路径`/home/weiser/.cache/telysta-ai-reviews/reference-kernel-independent-20261106/review-v2.md`。
审前原字节、v1/v2源、原报告/失败/成功日志在target/reference-kernel-closure；
本节是审后实施注记，未假称独立会话已审到此增补。全目标保持进行中。

## 12. 有界正式v6 writer本地实施接受（2026-11-07）

§7的core/storage后继已实际接入：真实head/branch形成、全图ID/额度、独立
registry/Scene历史、来源及意图Context、完整重放、ReferenceCommit与第七root、
recovery2均由同一聚合和单manifest writer实施。旧应用在新完整关系接入前
拒绝v6投影，旧准确重试/恢复保留原回执及投影错误。本文整体仍in-progress，
尚未据本片宣布新v8应用、桌面、综合教程、原生IPC或完整语法完成。

冻结125输入索引SHA256为
`8018fe3bddf1ede5c7ce3d958c5a8e5c3a1e9f36552a1fce745a8ef62170b49f`；
原字节在target/reference-storage-closure/v6-source-v1。两个独立AI对该冻结
主体分别重新审阅完整语言/来源/canon/Scene语义及core/storage writer/旧应用
保护，均建议接受，无开放P0–P3，不是沿用私有reducer或pure kernel接受。

语言报告位于
`/home/weiser/.cache/telysta-ai-reviews/reference-v6-semantic-20261106/review-v6-semantics-v1.md`，
SHA256 `ba9be406826a13f62202304937ea025e463a08d3766d8b22e1c5e34e9afa9676`；
独立19项及两个保存示例通过。存储报告位于
`/home/weiser/.cache/telysta-ai-reviews/reference-v6-writer-v1-20261106/review.md`，
SHA256 `1bee17d24789af3f3a9f4c65d5d6d28196b8c37e9d8a83b20dc69f4a2b144345`；
独立core11、真实writer4、规范对象/回执重算hash篡改、旧应用保护及恢复/预检
反例通过。两者只在仓库外独立target执行，没有代签本会话长退出矩阵。

本会话341项常规、1项累计代词、6组退出为分开执行的348个不同Rust测试项。
旧126留存观测保持；退出共960次（原576+新384），两profile×16新操作×12
真实退出边界全部完成，六组exit0/2710.49s。执行文件前后SHA均为
`079c53378854125b1ce563086c2ed4e0ae6c2d594355a0071ea2db1ae99a48c7`。
精确1.88严格Clippy/fmt、Linux native workspace check、Python744passed及
8既有strict xfailed通过，范围分开记录。没有掉电、网络盘或跨平台外推。

本节及§1状态文字是审后注记，不属于上述独立会话已经读取的原字节；原文、
报告/反例和完整终态日志在evidence及target/reference-storage-closure保留。

## 13. 完整read6/response8应用实施接受（2026-11-07）

完整关系、原Context来源/独立canon意图、Scene/Ref历史及保留来源、全类当前
词形伙伴、真实LCA、全部typed候选、Rust命令草稿及正式同版手册已接入唯一
Rust application；未修改已接受core/storage或锁。read6只读进入旧项目不首升
格式；原open/submit/recover在格式6返回完整response8，旧不完整read5/audio
仍拒绝。Bridge仅适配已经完成的输出，解析器不获得目标意义或canon意图。

冻结134输入索引target/reference-application-closure/subject-v1.json的SHA为
`1b208dd8a332cd6ec57137ad850ea058d52389c5caa4f29bbb4acceb356dd48c`。
独立`ai:/root/reference_kernel_independent_review`建议接受，无开放P0–P3；
报告`/home/weiser/.cache/telysta-ai-reviews/reference-application-independent-20261107/review-application-v1.md`
实际SHA为`c7fbfc0ead261c2587c9f639d640f04108e927e10e30f7d7afd7324f713670ef`。
独立69既有+五新增为74个不同Rust项，另两项oracle补强复跑、严格Clippy、
140新stdio及76旧stdio实际通过。旧76原始响应及四手册等于冻结前旧producer
档案；reviewer独立运行新producer，未冒称其重建旧producer。根会话实际
运行/新旧producer字节比较及Python744+8既有strict xfail另有完整日志。

应用接受及单独两文件历史桌面guard接受均不覆盖随后开发的完整Scene UI。
原字节、报告/反例、索引及日志归档target/reference-application-closure；
本节与接口状态是审后注记，不假称reviewer已读取。本ADR整体仍in-progress，
桌面、综合渐进教程、更多语法、native IPC/下载、跨平台和真人体验继续交付。
