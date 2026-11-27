---
document_type: adr
decision_status: accepted
implementation_status: in-progress
normative_scope: target
last_verified: 2026-11-06
owner: "ai:/root (implementation coordinator)"
reviewers:
  - ai:/root/lexical_formation_design_review
  - ai:/root/impact_preview_independent_review
---

# ADR-017：可扩充词项、义项与有形成时点的构词

## 1. 任务和范围

**Accepted for AI-reviewed local implementation（2026-11-05）。** 两个独立AI已
建议接受所审有界设计，范围和原输入hash见§11；这不代表内核/保存/客户端已
实现。本片扩展ADR-015/016有限语言，不实施
LanguageState v3、RegistryBundle、通用ChangeSet或替代ADR-014。ADR-014保持
Proposed；本文只采用其身份/有序实现/查询纯度原则，按PDP §22.9收口本地有限
合同。生产实现仍须按§10分片执行、实际验证及独立复核。

交付必须能：添加自选typed读音的名词；为词项增加独立义项；把新词用于原有
SOV/SVO句子；对未登记的合法构词进行生成与独立分析；显式词汇化；保存、历史
变化、分支、canon影响、重开与同版教学材料。不能用另一张固定词表或只导出
字符串的造词小工具代替。先扩展名词和名词构词，四个既有谓词/句式范围保持；
下一片再扩展谓词配价、助动词构式和非线性实现，不称完整开放语法已完成。

本版两项构词选择：有显式中心/材料关系的N+N复合；以既有谓词主语参与者为
义的名词化。是有限创作规则，不是类型学定律；同一SVO方案可以有绑定派生，
词序、屈折实现和构词分别决定。三个参考的其余机制继续保留为后续目标。

## 2. 研究与取舍

- [foma教程](https://fomafst.github.io/morphtut.html)及
  [GitHub组合例子](https://github.com/mhulden/foma/blob/master/foma/docs/simpleintro.md)：
  借鉴分析关系和表面实现分层、保留合法歧义的做法。
- [HFST官方教程](https://github.com/hfst/hfst/wiki/HfstLexcAndTwolcTutorial)：
  借鉴词汇/形态路径与音形对应分离；这不使历时规则自动成为当前共时规则。
- [CLDF Entry/Sense定义](https://cldf.clld.org/v1.0/terms.html)：借鉴条目与义项
  分开、显式引用的组织方式；不把外部概念/gloss当作语言内部意义。
- Lalox PDF pp.10、23–24、30的词根族、关系间缀及意义未决提醒；REON的组合/
  作用域；Hymmnos的词槽与局部定义。采用结构/关系明确和限制可教的思想，不
  复制参考词库、字形、执行式魔法或其专有词缀。

不引入FST运行依赖或第三方词库/源码。Rust先以有界词典索引和typed构词计划
实现；FST可作以后独立后端。英语/中文标签和作者释文不参与形式逆向猜义。

## 3. 身份和义项

- 现有20个Lexeme枚举、FiniteLexemeId、旧Meaning与旧字节冻结。新增`LexemeRef`
  为`Builtin(FiniteLexemeId)`或`Authored(LanguageId, LexemeId)`；`SenseRef`为
  `Builtin(FiniteLexemeId)`或`Authored(LanguageId, SenseId)`。builtin sense只
  适配原封闭意义，不分配新ID或重解释旧记录。
- 新LexemeId/SenseId使用既有EntityId v1的lexeme/sense kind，加typed wrapper
  和LanguageId所有权核对；不扩展原parser。键来自非显示性stable key，不能从
  拼写、gloss、排序、音段或post-state hash生成。每个Sense恰有一个owner Lexeme。
- 一词多义使用同owner的不同SenseId；同音词不同owner。两者都不按相同表面/
  释文合并。新增义项不改变旧义项，不让旧请求切换到新解释。规则音变、拼写
  策略或增加义项不更换Lexeme/既有WordForm身份。
- 原子新义由独立SenseId指称，作者提交label/definition与显式名词语法有生性。
  释文是作者声明，不是机器理解的逻辑；系统只据typed身份和特征处理。组合义
  是下面的结构式，不允许用一段新gloss覆盖它。标签/释文/来源进入版本化记录，
  不作为候选匹配或语法真值。每项label≤256B、definition≤2048B，原UTF-8保留。
- 本版只新增名词义项，允许给已有名词Lexeme增加义项；新动词/义项删改/合并/
  退休及跨支adoption以后另定。项目全图累计最多128个新增Lexeme、128个新增
  Sense，ID全图只mint一次且不重用，切支不释放额度；不是每支分别重用ID。

## 4. 生产性表达和词汇化分别存在

```text
NominalExpr = Sense(SenseRef)
            | MadeOf { head: SenseRef, material: SenseRef }
            | SubjectParticipantOf { predicate: BuiltinPredicateRef }
```

`MadeOf`两项必须是当前快照可用名词Sense；意义为中心义所指的一类对象，其
材料关系指向材料义。线性顺序固定`material + head`，一个完整词、有序两次
occurrence；中心与材料为同一义项时仍保留两次。结果继承中心的语法有生性。
不从有生性猜材料资格，不把Tree自动翻译成wood，不验证世界观中的物理可能性；
关系可能无现实指称仍不等于自动发现了另一词义。错误POS/未知或外语引用拒绝。

`SubjectParticipantOf`为以该谓词主语角色的经常性参与为特征的有生实体，其余
角色按存在解释；不称普遍的意向Agent。用四个既有谓词的**当前现在时词形**加
名词化`-na`（N/A，有独立construction/morpheme身份和版本）组成名词。不是
被动、事件名词、自由关系从句或通用配价推导。`-na`在两种方案相同，是此版
选择；未来可改为独立词/其他机制，须另锁realization合同。

查询可以对任意合法参数生成/分析这些表达，不为它们创建词项/义项ID。表达的
analysis key包含操作符、角色、来源Sense及快照；与已词汇化条目的身份不同。
本版不直接嵌套productive操作；词汇化后的Sense可作为后续构词输入，来源DAG
最大深度8，禁止循环/前向/缺失引用。不得为查询结果自动插入词库。

显式`CoinNoun`创建新Lexeme及初始Sense：来源可以是typed新根，或上面两种
构词表达。组合条目的义项保留精确结构定义，原子条目保留作者定义；另行
`AddNounSense`可为名词owner增加独立原子义项。未来非组合义另以新Sense声明，
不能反写旧构词记录。`WordFormKey=(owner Lexeme, SG/PL)`稳定，不随多义更换。

## 5. 形成时点与完整词形历史

**当前再造的词与历史上已存在的词不是同一算法。** 启用时点和每次Coin的
parent head、选中支、source WordForm/词义引用、规则前缀必须可验证。

1. 生产性构词在当前快照取名词的**单数自由词形**、谓词的现在时词形作为
   combining forms；不假装它们是所有语言的抽象词干。只拼接当前形式及当前
   名词化实现，不把过去的历时规则再作用一次，更不回抽随机根。
2. Coin的root输入是当前阶段typed音段，不能偷偷当作祖语输入。组合Coin从
   当前真实来源词形求得birth parts；请求不携带可导入的缓存。Birth记录含
   精确parent head/来源/规则前缀，不能仅凭规则条数接受另一支的同长历史。
3. 同次编译birth SG/PL完整词形计划：SOV在词内附出生阶段的PL实现，SVO的PL
   独立成词。必需用原语法贡献的实际投影；不复制mi/mu真值表。SG的零贡献保留。
   当前三项builtin历史规则下，PL和`na`可独立求出生阶段实现；这是本版有界
   性质，不扩称任意共时异形推导。新规则/语法必须先重审该性质并更换锁。
4. 词汇化以后每个SG/PL完整词形，只接受birth之后的规则。不能先算当前SG再
   给它加后缀：词末i删除会使SG末i消失，而同一根在SOV复数中处于词内可保留。
   同一步以未变输入匹配，跨词素但不跨词界，与原transform一致。
5. 新coin不改变已词汇化条目。来源词后来变音，不自动重新拼接旧复合词。新
   productive表达可使用新来源形式；需要解释差异，而不是把其中一个修成另一个。
6. 任一当前/候选快照的字典SG/PL完整词和语法词都须非空且有元音；任一失败
   则整个修改拒绝，无silent修复、重试seed或只验证当前例句。原literal根≤32
   音段，字典birth combining form≤128，productive双基底≤256；数标记后单词
   ≤258。引入现有16音域内的新音是显式创作行为，不假定祖语排除约束覆盖后来
   新词；域外音拒绝，不伪造声学支持。

出生缓存只由私有构造/重放求得，不可反序列化为有效语言。权威来源是history
命令/定义/anchor；proof的birth/current投影必须重算，不成为第二写入真相。

## 6. 正字法

Coin写入时从同一配方的**来源canonical正字法base**和锁定语法base编译新词
的SG/PL base，独立于当前显示选择Phonemic/Conservative。原子新根的初始base
在该次mutation由typed音段编译。历史音变不重建这些base；保守拼写读回当前
词形及读音，不能逐字母恢复旧发音。

productive查询只组合已有base/锁定实现的spelling plan，不创建正字法实体。
例如音变后新造词可能沿用源词的旧字母而不沿用其旧音。任意字形、借词拼写
覆盖和独立variant暂未实现；原文含义/读音未定的canon不自动变成新词。

## 7. 句子和独立分析

新增`LexicalMeaning`沿原Statement/SG-PL/PRS-PST/全句polarity/四谓词范围，
NP改为`{nominal:NominalExpr, number}`；新词必须真正用于主宾语，受原配价/有生
主语约束。不能只列字典或导出名称。word plan保留Sense/owner/构式/角色、有序
occurrence、贡献、词界、source head、birth与实际生效的绝对规则步骤。

当前语言只有一份有效生成/分析关系；激活lexical层后不得用bootstrap-only
分析器宣称一个表面唯一。旧Meaning可明确适配到builtin Sense的新关系，旧
profile/旧head仍执行原实现及原字节。新的语言快照/查询类型必须显式分派，
不允许返回不带扩展字典的“完整语言”或把report JSON反序列化作语言状态。

分析不接收目标Meaning作为答案。先由字典完整范式索引及已版本化构词逆向路径
找候选，再用实际句法/配价筛选；两个不同合法analysis即报歧义，哪怕英文标签
或结构义相同。固定输入≤2048B、≤7词；全图新增Sense128时单个名词词形的候选
上界受词典/操作符限制，使用65536有界预算，不能按第一个候选返回成功。预算
不足明确gap，不能随机选义。query不增加词项、缓存实体、修订或authority。

## 8. 有限保存与兼容

首次必须显式`EnableLexicon {spec: word-formation.v1}`，作为语言修订启用此层；
随后才接受CoinNoun/AddNounSense。各支是否启用由实际head的状态判断，不由
项目格式猜测。回到旧head可用旧语义，再显式启用；不是全项目追溯改义。

| 对象 | 首次启用及后继 |
|---|---|
| command/ledger/manifest/authority | v5；新命令显式expectedBranch/authority/head；无v5 CreateRoot |
| history | v4，原修订/action/hash/父链保持；新增语言action不改旧枚举意义 |
| dependencies根 | 原base v1/v2原字节不变；不替换旧样例的sourceDependencies |
| lexical contract | 状态中锁word-formation.v1、lexical-snapshot.v1、segments.v2及具体参数/预算；进入新修订hash |
| state/materialization proof | 有lexical层的状态用v4，含未改的bootstrap proof及字典/出生/当前范式和构式锁；未启用支保持旧state hash |
| samples | 项目升级v3，旧sample/decision字段原字节值保持；实际canon存在独立判断 |

`sourceDependencies`始终指原base锁。新sample另锁**来源状态实际lexical contract**
（无层时缺失），验证source head；不把当前锁强套给旧来源。SurfaceText在来源/
当前各自完整语言关系中分析，原始结果保持；旧MeaningRequest适配为builtin
引用但不丢掉激活后的新同音歧义。新增LexicalMeaningRequest与Sense canon
绑定仅新格式允许，linked intent仍不作为原文读音证明。canon/分支已有状态
不从samples/ledger版本号推断，全部撤销仍保留日志。

项目级workspace/canon跨支保留。其来源分析按原source head重验，Sense绑定按
确认时head核对（可以晚于原文的source head），不是要求该义项在每支都存在。
切到未启用的支返回`LexicalLayerNotEnabled`；已启用但缺该Sense返回
`SenseUnavailableAtHead`，不自动导入、替换为owner的builtin义项或使档案/切支
失败。比较的两端和LCA、影响的before/after各自允许typed gap而保留head/来源。
候选Coin新Sense可在after可用、before未出生；只读候选内的新引用不当作损坏的
原档案。未知/外语引用在写入时拒绝，缺席的当前投影不反向破坏有效来源证据。

全图重放校验ID全局mint/引用/owner/深度/birth source/前缀/所有范式；同长另支
不能伪装来源。新格式仍发布原五核心对象及usage根，不增加writer/发布点。
旧键精确匹配继续先于当前版本/CAS；旧请求重试返回原receipt和当前档案。新
请求不能降级；旧reader拒绝v5，不自动转换。升级须可在原lease/CAS/恢复和
实际退出边界验证，不能只构造新manifest而不重演旧ledger。

实施前须捕获当前v4配置根、canon/分支/音变的真实字节，连同已有v1/v2/v3
基线保持。设计接受不意味着这些新writer/恢复格式已实现或通过。

## 9. 应用和作者任务

沿用原submit/open/recover envelope.v1，新正式response.v7含明确writeContext
（command.v5、canon历史及当前head是否激活lexical层），不能误将v5当canon。
新封闭只读envelope.v5处理LexicalMeaning生成/分析及构词预览；带项目身份/
expectedAuthority，不写状态，也不作为导入器。旧读envelope继续有界语义，
激活后需新关系时明确分派/拒绝，不输出丢失扩展的完整报告。

impact/comparison/canon报告扩版覆盖新Sense、完整词形、来源与独立读法，不能
只遍历原Noun::ALL。辞书和选词器显示同版所有可用义项/生成式；造词预览可
填未登记的输入组合。明确“临时表达”和“词汇化保存”，作者确认走原pending/
exact retry/lease/CAS；不能把canon确认当作Coin。输入或head变化使结果失效。

教程同片加入：词项/义项与同音例；实际读音/分段；带中心/材料角色的两根配方；
主语参与者名词化；未登记组合；两种词序下SG/PL对比；形成先后影响读音/拼写
的最小对比；用真实快照生成并独立检查的例句和练习答案。不能只改排版标题。

## 10. 实施和独立验证

1. 先以隔离原型复用实际Rust transform，覆盖构词前/后音变、SG/PL分歧、词界、
   source prefix拒绝、保守base、重复来源、有序边界和同音；不新增正式writer。
2. 独立AI分别审阅语言/实现语义与升级/回放风险。闭合反例后才将本文接受；
   不要求额外用户审批，不把作者自测代替独立接受。
3. 生产纯内核先落typed图、query、全范式与独立分析；然后显式v5事务/兼容/
   全图/恢复/实际退出；最后桌面造词/义项/句子/历史/导出任务。每片记录实际
   范围和未实现项，不以设计或原型代替产品功能。
4. 测试包括两profile、两拼写、字面新根/复合/派生/多义、非法引用/POS/循环/
   重用ID/容量、未列出生成式、碰撞歧义、前后形成最小对比、跨支源伪装、原
   字节/重试/同head CAS/篡改。科学自然度、真实作者、发行平台仍另外取证。

## 11. 设计接受与当前实施断点

两个独立AI审阅的修订源SHA256为
`b7b536f9b8c14ebfb090bac6b9b77f7c1942a4c35c37d5fceadec8f3dc25b282`，原字节
保留在`target/lexical-design-closure/reviewed-adr-017.md`及审阅记录。当前状态/
实施注记不反向改写该输入。

- `/root/lexical_formation_design_review`：建议接受有界语言/形式/历史设计，
  无开放P0–P3；独立复用真实transform枚举9841条≤8步builtin序列，校验所限
  PL/na性质及形成/完整范式/保守拼写反例，并检查8条既有core句子。未把旧
  句子/合成实验当作新LexicalMeaning或writer已实现。
- `/root/impact_preview_independent_review`：建议接受身份/升级/来源/兼容
  设计，该范围无开放P0–P2。一项跨支缺席P2已在§8修订并独立关闭；未运行
  不存在的v5 writer或宣称退出恢复通过。

作者隔离原型`experiments/lexical-expansion`在仓库外的core副本调用实际私有
transform，9项检查通过；它没有生产ID图、句子关系、writer或客户端。当前
Rust1.88 CLI真实捕获20个v4保存状态（两profile/配置/canon/分支/音变），新
fixture与旧14+20状态精确字节重放3项测试通过。以上是设计接受时的断点；
当时生产格式/内核未改。后续实施见§12，不以原型结果代替实现验证。

## 12. 生产纯内核切片（2026-11-05）

`crates/telysta-core/src/preview/lexical`现实现独立的`LexicalLanguage`，显式
启用、造名词/增义项、出生SG/PL、未来音变、当前生产式、LexicalMeaning生成/
无目标独立分析、全owner范式报告和同版手册。它复用原grammar贡献及transform，
不修改旧PreviewLanguage/有限档案，不复制一张新的mi/mu词缀真值表。

声明的`FormationPoint`绑定纯内核指纹和birth计划；此处不验证真实项目DAG、
branch可达性或跨支ID/容量。未来v5 aggregate必须从实际parent选取该上下文，
按全图校验来源和累计保留ID，不能将此纯对象或报告反序列化为正式语言。
报告`telysta-lexical-kernel-report.v1`不冒充尚未实现的finite proof.v4；原
bootstrap proof作为有显式scope的组件保存，其旧读法不是激活后的有效分析关系。
所有实际见证均使用扩展关系重新分析，多义/词汇化与临时表达重合时报歧义。

2048B/7词限制适用于句子输入与生成的实际拼写；生产式本身可以生成合法的
较长词形，若放进句子超过该界限则返回`InputTooLong`，不能成功输出却无法
交给同版分析器。手册中的绑定复数从完整范式的贡献投影，不在错误的独立词界
重施音变；过去时也按所选语法展示完整词。

可运行的纯内存示例（不保存语言项目）：

```sh
cargo +1.88.0 run --locked -p telysta-core --example lexical_tutorial -- svo conservative
```

可选`sov|svo`和`phonemic|conservative`。四份实际运行产物位于
`target/lexical-kernel-closure/tutorial-*.md`，均有发音/书写、实际词库与SG/PL、
构词角色、名词化、形成/当前最小对比及四题例句/结构答案/实际独立读法。
旧隔离原型的代码/锁/9项输出原字节已移至
`target/lexical-design-closure/prototype`，生产及例子只有一个构词内核。

两位独立AI均建议接受冻结14源的纯内核切片，无开放P0–P3。语言审阅复现的
手册绑定PL词界panic（P1）及超长保守生成（P2）已修复并独立关闭；独立完整
表面关系oracle分别检查41088及10624+384个表面，未将它们称为科学自然度。
root最终core174项、Clippy/fmt和54旧状态3兼容测试通过；具体源hash、原始
结论与范围见WORK_LOG和`extensible_lexicon_kernel`证据。
正式v5启用/造词/增义项事务、全图重放、跨支缺席、保存恢复/退出、应用查询和
桌面造词仍未实现；本ADR保持in-progress，不能据纯内核声称作者已能保存新词。

## 13. 正式v5保存实现（2026-11-06，独立实施审阅已接受）

本节接续§12的历史断点。core/storage现实现显式EnableLexicon/CoinNoun/
AddNounSense、history.v4、ledger/command/manifest/authority.v5、samples.v3及
有词汇层的state/materialization proof.v4。只在实际启用修订后升级；不新增v5
CreateRoot。旧根、旧修订和base dependencies原字节保留，旧键精确重试仍先于
版本/CAS检查，返回原receipt及当前档案。

私有HeadState逐head保留Bootstrap或Lexical状态，格式升级不追溯激活旧支。
形成位置只从实际prior.head和active_branch取得，请求不能导入birth cache。
全部修订累计保留词项/义项ID与128上限；来源必须存在于当前实际祖先状态。
完整账本重建图、源词形、范式、证明和全部回执，含非活跃支。未启用/缺Sense
的当前投影分别返回typed gap，不使原有效来源和canon确认无法重开。

新样例锁其source head实际LexicalContract；旧sourceDependencies及旧记录值
不改。MeaningRequest在扩展层适配builtin引用；LexicalMeaningRequest可以保存
真实新词句子。Sense/LexicalMeaning canon在确认head验证，晚确认不要求义项在
原文source head已经存在；typed请求不得被重新释义。撤销后仍保留完整日志。

公开的无限定language()/language_at()已移除，祖语组件显式命名为
bootstrap_language()/bootstrap_language_at()；evaluate()/evaluate_at()分派
到实际完整关系。旧应用接口拒绝v5新写入及不完整读投影，新v7应用/桌面仍未接。
已知成功的旧键回执不因派生投影失败而丢失；不能把该回执当作完整新语言报告。

内部bootstrap证明改为私有Arc派生缓存：enable时求值，coin/add-sense共享未变
组件，实际base变化的evolve重建。它不入identity、不允许导入，重开由原命令
重新求值；全部新词范式和来源仍重算。本轮审阅须覆盖该delta，不能沿用§12
旧14源hash的结论。缓存前后真实SOV/SVO项目各21个manifest/对象文件逐字节
相同，另有针对历史/拼写改变的fresh proof对照回归。

可运行真实保存/重开示例（参数须为尚不存在的目录）：

```sh
cargo +1.88.0 run --locked -p telysta-storage --example lexical_project -- target/my-language svo
```

也可选sov。示例实际创建祖语、启用词汇、造词、保存新意义样例、确认旧原文的
Sense意图、追加音变，再用新store重开并逐对象比较。示例不接入旧桌面，输出
和文件在target/lexical-v5-closure留存；自然度、教学效果和发行平台仍另取证。

当前冻结87源索引SHA256为
`21d63ee90bcb222d5c1bb29b7b4332d92f4365fbf930f35d95f3739b51ca854a`。
root完整三crate测试294项/31 suites通过，含旧384+新192实际退出、54真实旧状态、
跨支128Sense额度、query关系和缓存失效。首次退出矩阵因作者在运行期间重编译
同一测试exe造成ENOENT，保留为编排失败；只有冻结产物重跑才计通过。
两位独立AI已在额度恢复后核实原实验终态并重算全部87源，均明确建议接受本
core/storage＋旧应用guard切片，无开放P0–P3。语言审阅复现的通用getter不完整
关系P2已独立关闭；存储审阅独立完成192退出、128Sense容量、54旧状态及缓存
前后32状态/224文件字节对照。原始结论和hash见本轮WORK_LOG及
`extensible_lexicon_persistence`证据，不能沿用此前设计/纯内核接受。新v7应用、
客户端、原生IPC与自然度不在本接受范围，ADR仍保持in-progress。

本片重读[Git update-ref](https://git-scm.com/docs/git-update-ref)的旧值核验和
[SQLite atomic commit](https://www.sqlite.org/atomiccommit.html#testing_atomic_commit_behavior)
的恢复测试说明，用于检查已有CAS与真实退出边界；没有引入其源码或扩大本地
文件协议的支持平台和掉电保证。

## 14. 完整v7应用关系（2026-11-06，独立实施审阅已接受）

§13完成时的旧应用guard现由完整v7投影接续。新增封闭只读request.v5，
实际v5项目的open/submit/recover及旧比较/影响/canon请求均转完整response.v7，
无词汇扩展的旧路径不加字段或改字节。命令草稿ID只在Rust派生；启用、造词、
增义项及样例/canon继续经原core/storage writer，不改变§13持久化语义。

完整词典包含全部当前Sense与owner、SG/PL、谓词完整PRS/PST及跨数/时态/词类
的已登记全词形伙伴。句子用实际完整关系独立分析；临时构词不登记身份。
来源/原分析、当前分析与作者意图分别投影，旧Meaning与新LexicalMeaning输入
类型贯穿历史求值和对照，跨支缺层/缺Sense返回typed gap而不重释或自动adopt。
比较取真实LCA/三方并集；候选修改只作纯事务，保留同一正式请求/结果/影响。

正式手册按实际head生成，有完整词典/构词/独立读法，空项目也有四个经验证的
教学句，保留未保存查询和未知原文。纯对象manual的四种既有输出字节保持；
正式保存材料不误带纯对象“尚未保存”的提示。详细wire合同及运行方式见
[词汇应用接口](../architecture/FINITE_LEXICAL_APPLICATION.md)。当前Rust应用
最终套58项、core184项、54旧状态兼容3项及四种组合76次实际stdio请求通过。
两位独立AI已重算冻结94源，均建议接受本片范围，无开放P0–P3；不是沿用此前
v5或纯内核结论。独立检查包含完整槽位/构词伙伴、来源与意图、旧输入类型、
252份旧响应及四份pure手册字节保持、独立76请求和40次投影故障调用。
故障调用仅对外部副本注入显示错误并重建合法已发布协调记录，不是新退出/
掉电矩阵。具体原始结论、hash和各自执行范围见WORK_LOG及应用证据记录。

本片未接入桌面词汇操作，未实现新谓词、助动词/非限定形式、复句、非线性
形态或三参考完整综合教程。当前两个方案均有独立nu；词序和否定机制继续按
PDP §1.6分别扩展，ADR保持in-progress。

## 15. 薄桌面词汇作者流程（2026-11-06，有界Web实施审阅已接受）

在§14的应用合同上接入专门v7词汇工作区：显式启用、当前音段新根、材料复合/
参与者名词化、新义项、实际主宾语/数/时态/否定句、独立原文分析和完整范式。
来源/当前读法/作者意图、确认撤销、真实LCA/缺席及修改影响分别显示；导出
直接采用同次Rust报告的正式手册。纯构词不登记，Rust草稿不表示ID已预留。

finite.js仍协调唯一客户端提交路径，复用完整JSON的durable pending/恢复和
原键重试；显式Enable才升级5，其余按实际writeContext，读版本不改写格式。
全部新语言/历史/身份/存储语义仍是已接受core/application，没有新持久化合同。
查询不覆盖正式state；版本、实际快照、同一请求和UI输入分别验证。事件或直接
改值、同根重开/切支、迟到结果均不能复用旧候选/导出。

独立AI复现同owner/label、不同定义的义项选择不可辨P2。v2以Rust定义摘要、
纯显示目录序号及选中项完整定义/ref/owner/来源修正；owner给所属全部义项，
canon关联也明确语义。值仍为真实Ref，目录序号不是身份，不按名称合并义项。

v2本地61 JS项、四种profile/配置组合192次实际Rust请求的Chromium任务及
Linux原生build通过；v1既有完整页面/Python结果分别保留。本片125源保持94源
应用原字节，独立AI逐项重算最终v2，原反例26断言及61JS实际复跑后关闭P2，
建议接受有界Web范围，无开放P0–P3；v1另外完成旧typed输入、六句用/词界及
导出/迟到检查，未冒称全部在v2重跑。额度错误不计接受，没有原生IPC/真人
任务或发行结论，也没有新增助动词或完整综合教程，ADR继续in-progress。
