---
document_type: adr
decision_status: accepted
implementation_status: implemented
normative_scope: target
last_verified: 2026-11-05
owner: "ai:/root (implementation coordinator)"
reviewers:
  - ai:/root/canon_contract_storage_review
  - ai:/root/canon_contract_language_review
  - ai:/root/impact_preview_independent_review
---

# ADR-016：作者声音设计与确定性词根生成

## 1. 产品任务与接受边界

**Accepted for AI-reviewed local implementation（2026-11-05）。** 两名独立AI已接受
该有界设计；后续分片实现的已审范围与未完成项见§9，设计接受不代表整片产品
流程已交付。输入hash与实际检查见
[本地开发记录](../evidence/AI_LOCAL_DEVELOPMENT_V1.json)。作者选择音段、排除不想出现的音、调高出现
倾向，选择并编辑“精灵语”“北方语”等创作预设，生成词句、查看实际分布、保存
重开并继续历史。预设是公开参数的创作选择，不是物种/地域决定语言的经验结论。
本片不是又一个固定词序方案：参数实际参与词根生成，而两种既有语法继续执行。

本ADR仅扩展ADR-015的**显式配置新根**。旧profile/seed/默认生成与已存项目冻结；
不改旧Lexeme枚举的含义、语言身份或RNG路径，不把旧名字自动词汇化。新根仍有
16名词/4谓词，完整开放词项/义项、复合/派生和扩展语法是PDP §22.9的后续主体。
本片不代替三参考综合教程，须同步给出可检查的声音/构词形状教学页。

本片的两种profile只是当前可执行起点，不是完整类型学设计。词序、语言特定
表达义务、词界/宿主、特征累积及线性/非线性实现须分开。当前两者否定均为独立
nu；SOV的-mi/-ta不等于所有语言都要改变动词/名词。助动词支持、融合、多重
标记、词干/声调/重叠及词槽见PDP §1.6及§22.9后续合同，本片不得宣称已经覆盖。

## 2. 概念与输入

- 语法profile保持两个既有版本；声音生成配置是独立轴。无配置时仍执行原有限
  生成合同。有配置必须显式采用本节新版本，不允许旧命令默选新算法。
- `SoundDesign`是封闭DTO：`schemaVersion:telysta-sound-design.v1`，`phonemes`
  与`rootShapes`为按typed enum顺序规范序列化的非空BTreeMap，权重为整数1..16。
  未列出的音硬排除；不接受0/负数/小数/未知音/重复键/额外字段/null代替缺省。
  原始JSON必须先全树拒绝重复键，不让map覆盖掩盖作者输入。
- 新配置可用typed音段为原P/T/K/M/N/S/A/I/U/B/D/G加L/R/E/O；共16项。L为浊
  齿龈边近音，R为浊齿龈颤音，E/O为中高前不圆唇/后圆唇元音（IPA e/o）。
  不是任意IPA解析器；不将英语r或任意拼写自动转为该R。旧音段定义不变。
- `rootShapes`限CV、CVC、CVCV、CVCCV、CVCVC，每项权重1..16。C/V按typed特征
  类展开；模板描述**裸词根**，不声称是完整音节/重音/音位配列编译器。语法词素
  可增加音节/改变完整词形长度；完整词形仍须服从音段硬排除。
- 配置针对祖语生成。后继音变可合法引入新音；报告必须分别列祖语允许集和当前
  实际音段，不声称祖语排除就是所有未来阶段的约束。后继目标约束另行设计。
- 配置只用于新建语言，保存后与seed/profile一样不可变。改预设不重写既有历史；
  页面打开项目后恢复并锁定配置。以后新增词项的生成/借词仍需其独立合同。

## 3. 硬约束、软权重与完整词形

词根选择前验证至少一个辅音和元音、候选空间不少于20、输入与算术边界。所有
**所选profile**已支持的语法格位所使用的音必须包含在允许集，不能在生成后偷偷补音。要求从同一
语法实现的有限范式/词素贡献求得；不得用第二份客户端词缀表裁定。
当前SOV需要m/i/t/a/n/u，SVO需要m/u/t/a/n，缺失时错误明确指出音与语法来源。
最终生成还须遍历完整有限范式及独立语法词，实际typed音段全部通过允许集。
以上必需音只属于这两个已选固定语法；不能作为跨语言常量。以后语法选用不同
词素、助动词、非线性操作或不强制某范畴时，必须从该语法的实际realization
重新求约束，而不是继续要求mi/ta/nu。输入冲突解释须注明具体profile/贡献来源。

权重是抽样的相对倾向，不是20个词根或整篇文本的严格配额。词素频率、词长和
不放回抽样也影响实际分布。报告至少分别列：配置权重、候选空间大小、20词根
的实际音数/根型数、完整范式的实际音数及语法贡献；不得把这些计数当自然语料
词频。改变权重的统计检验与单seed重现检验分开。

## 4. 生成算法与RNG锁

新算法标识`telysta-weighted-root-selection.v1`。候选按rootShape枚举顺序
CV/CVC/CVCV/CVCCV/CVCVC，然后每槽音段enum顺序枚举，保留稳定顺序。所有
16音启用且五根型启用时最多70235个候选；typed C/V不相交且根型互异，无重复根。

算法内部先分别将辅音、元音、根型权重各除以该组的最大公约数，存档仍保留
作者的原权重。按组同比缩放且未越输入边界时，同seed得到同样词根和draw数；
配置/请求hash仍覆盖原参数。设归一后的辅音权重和C、元音权重和V；根x有c个辅音、v个元音，其模板权重q，所用
音权重乘积p，赋整数质量：`q * p * C^(3-c) * V^(2-v)`。五根型共同分母为
`C^3 * V^2`，故初始各模板的总质量正比于q，不因模板长度/候选数量被额外放大。
选择后删除该根，再从剩余质量抽样；这是不放回条件分布，不承诺后续各轮模板
边际不变。完整质量上界为`80 * 176^3 * 80^2 = 2791309312000`，小于2^53，
实现仍用checked u64算术。错误不得通过截断、浮点、静默均匀分布或换seed修复。

按既有20个typed词项的固定顺序分配，每次通过ADR-013的budgeted
`telysta-rng-uniform-u64.v1`选择区间，线性累加质量、`draw < cumulative`选中。
删除保留其余候选顺序，不用swap_remove。无需猜词或逐根无限重试；预算包含
uniform内部拒绝的raw draws。预算4096，耗尽为稳定错误，不换seed或扩大预算。

新固定RNG路径按profile分别为`preview.sound_design_v1.agglutinative.lexicon`与
`preview.sound_design_v1.isolating_svo.lexicon`；不移动或复用原路径。RootSpec和
物化证明绑定完整配置，依赖锁绑定算法/16音定义版本/路径/预算。raw树及旧
uniform分布不变，不能借新功能改写旧known-answer。

## 5. 唯一语言内核与物化

配置生成完成后仍进入同一个PreviewLanguage、WordAnalysis、有限语法/analyzer、
音变和正字法实现。不得新增JS/Python语言真值或第二套生产词根类型。
原型可在`experiments/sound-design/`使用隔离候选音类型；生产落地时统一进入
既有Segment，不让原型成为独立writer/导入器。

旧Segment::ALL的12项范围和既有proof字节须显式冻结；新完整16音表用于配置
校验及新证明。旧Segment::INVENTORY九音与324根Fisher-Yates路径不变。新增
音不自动加入旧proof的定义列表、旧说明音表或旧生成候选。

配置根使用materialization-proof.v3与finite-state-proof.v3，覆盖实际完整词形、
新音定义、参数与算法身份、全部范式和独立分析。生成句可合法歧义，但不得丢失
目标读法、伪称唯一或全部gap。运行证据锁定新路径及真实raw draw数。历史之后
只应用后继规则，不重新抽词根。拼写与实际读音继续分开。

## 6. 版本矩阵、保存和兼容

| 对象 | 无配置的原语言 | 新配置语言 |
|---|---|---|
| RootSpec | 原四字段，字节不变 | 增加非空`generation:SoundDesign`，显式hash绑定 |
| command/ledger | 原v1/v2/v3规则 | v4，首次仅CreateRoot；后续始终v4 |
| history | 原v1/v2分支规则 | v3，线性/分支均保持；branches字段仍按实际分支存在 |
| dependencies | 原v1 | v2，锁新生成算法与音定义版本，其余语法/规则仍锁定 |
| materialization/state proof | 原v1/v2 | v3 |
| manifest/authority | 原v1/v2/v3 | v4，所有后继包括确认/撤销/分支均不降级 |
| samples | 原v1；canon后v2 | 同左，启用canon仍由真实确认触发 |

`RootSpec.generation`缺失与null不等价，旧根显式null拒绝；Some时v1/v2/v3根
命令拒绝，v4根无配置也拒绝。v4根expectedAuthority/history/branch均无；后继
v4必须显式expectedBranch并核对authority/head，未启用分支时为main。v4不能
用作旧语言隐式升级。Ledger v4允许所有既有Language/Workspace/Branch/Canon
结果；是否有分支/确认从实际文档判断，不再拿版本号单独推断这两种事实。

依赖/历史/schema/root配置跨对象一致性和完整图重放仍强制；同一manifest发布
五核心对象与usage根，无第二writer/新发布点。旧键查找仍先于当前CAS/版本
判断，原键/hash重试返回原结果；新请求不得版本降级。不增加格式自动转换器，
旧reader明确拒绝v4；旧项目打开和继续写入保持原算法、原格式及原字节。

生产实现前须捕获当前无配置v3 canon档案的实际字节，与现有14状态/24状态基线
一起保护。新v4创建、追加、确认/撤销、分支/选择、恢复、幂等、篡改与真实进程
退出均须实际测试；设计接受不等于这些已经通过。

## 7. 应用协议、预设与作者界面

- 新只读`language_creation_options`命令采用独立封闭request/response.v1，不接
  项目路径或保存输入。Rust返回16音的特征/符号、两个profile的语法必需音及原因、
  五根型、权重边界和完整可编辑预设参数。预设包括elven.v1和northern.v1；名称
  仅为创作标签，存档保存实际参数。编辑后不伪称仍等于原预设；标签可由参数精确
  匹配派生，不能靠客户端发一个名称就证明参数。
- 新预览request.v4必须带profile与generation，返回report.v4的同版声音配置/
  分布/读音说明。原v1/v2/v3请求及其报告字节不变，不接受夹带配置。纯预览可以
  使用同一有界算法，但不产生正式项目或权威hash。
- 有配置的正式响应v6增加必需`writeContext {commandSchema,hasCanonHistory}`和
  声音设计报告；旧响应不添空字段。即使单独句子投影失败，仍保留v6写入上下文。
  thin客户端据此路由v4命令，不能误用“response.v5代表canon”的旧快捷判断。
  inspectCanon仍为其只读envelope v4/response v5；比较/影响报告沿用现有各自
  envelope，不能覆盖正式state。影响v1/v2仍按实际canon历史选择。
- 创建前可预览/调整参数，保存后的配置恢复且不可编辑。输入变化使句子/比较/
  影响/导出失效。预设/音权重/根型由Rust校验，UI只传递作者选择；不能自己
  生成词根或静默填回禁用音。创建进入现有durable pending/重试/lease/CAS/恢复。
- 手册讲明每个音的读音/转写、根型含义、语法必需音、权重与实际分布的区别，
  至少一个用实际词根/词缀组成完整词形的例解，并绑定profile/head/配置。
- 音频按用户要求后置。新音的typed读音和词句发音表示必须完整；旧12音WAV
  仍用原算法，新音若未实现必须在plan阶段返回明确unsupported_segment，不得
  伪造旧声学表或在render时panic。此片不声称其发声自然度或听辨验证。

## 8. 验证与不宣称的结论

1. 隔离原型：独立整数质量/区间边界oracle、多个seed、预算耗尽、输入拒绝、
   足量空间、权重缩放/根型归一与分布敏感性；正式集成删除原型双重实现。
2. 生产模型：16音特征/音变、全范式硬排除、未列出词句实际生成和独立分析、
   新phones/gaps、同形/同音/保守拼写、同版手册；不能只测随机词表。
3. 回放与格式：旧字节、真实v3预基线、全图/ledger重放、版本负例、四类提交的
   CAS/幂等/崩溃恢复；查询不写对象、历史前缀不可改。
4. 作者任务：选/编辑两个预设、调权重与禁音冲突、同seed复现、创建→音变→分支
   →canon→影响预览→保存重开→同版导出，桌面/390px与迟到响应、原请求重试。
5. 独立AI审阅覆盖实际设计和实现，软件门通过才更新supported；Windows/macOS、
   原生IPC/下载、真实作者使用、自然度及社群演化仍分别取证。

参考了[Lexifer定义文档](https://github.com/bbrk24/lexifer-ts/blob/master/docs/grammar.md)
及其[wordgen](https://github.com/bbrk24/lexifer-ts/blob/master/src/wordgen.ts)、
[WeightedSelector](https://github.com/bbrk24/lexifer-ts/blob/master/src/WeightedSelector.ts)
的参数组织思路。Telysta自己定义上述整数分布与确定性锁；不引入其Math.random、
浮点默认权重、词库、DSL或运行依赖。

## 9. 实施注记（2026-11-05；不扩大上述合同）

纯生成内核、16音/完整范式约束、祖语/证明/说明与音频拒绝边界已实现，并经独立
AI反例复核。正式配置根、v4发布/完整图重放、依赖锁、canon/branch独立状态及
Linux进程退出恢复随后实现，独立存储审阅未发现开放P0–P3；168次退出场景实际
通过。旧14+20状态精确字节及原24状态基线保持。此前审阅的设计源hash与接受
注记分别保留于AI本地开发记录，不用当前注记反向改写原审阅输入。

应用preview request/report.v4与formal response.v6/writeContext已实现，并由
独立AI实际反例复核接受；此前一次审阅服务额度中断仍不计作接受。完整
workspace260项、Clippy/fmt/Linux原生build、JS46及Python744+8既有strict xfail
通过，具体日志、源hash和审阅范围见WORK_LOG及AI本地开发记录。

§7的creation-options、可编辑预设及桌面配置/恢复/锁定已实现，并经独立AI实际
反例复核接受。catalog语法要求来自core，无seed/RNG/store；最终两profile分别
选择并编辑elven/northern预设，48次真实Rust页面任务、旧全页面及迟到/草稿/
旧档字节探针通过。本地application47、JS56、Clippy/fmt及Linux原生build通过。
本ADR在上述本地软件范围注记implemented；未宣称原生IPC/下载、跨平台、断电、
真人使用或语言自然度已验证。实际源hash/原始结论继续按切片留存。
