# 音变的伴随现象与历史路径 · 文献索引 1

[工作台用法](guide/zh/01-quickstart.md) · [实施与验收](LINKED_CHANGES.md) · [内置示例](../apps/desktop/src/lib/linkedPresets.json)

## 如何读这些选项

“协同音变”是工作台里对几类关系的合称。至少要分清同一次发音中动作的配合、跨世代的线索转移、同一输入的不同历史结果，以及语言系统中多个对立的联动。下面按**可验证的具体关系**编目。一个案例可能有几个分析，几个案例也可能来自同一研究。条数不等于独立语言数、发生次数或可估计的覆盖率。这是有针对性的文献梳理，尚无穷尽所有协同现象的统一目录。

- **观察**包括发音、气流、声学、感知、共时变体。可支持“这种组合有人使用”。
- **历史**包括比较重建、文献记录、表观时间变化。记录中如有多种结果，试演允许作者选择其中一条。不能据此断言动作发生在同一年。
- **解释**包括机制假说、分析方案和便于造语的离散化。工作台内的具体符号、匹配跨度、主变化对照和整轮压缩均是实现选择。没有把词例当作论文逐字转录。
- **参数**由作者指定。表中没有一项能单独提供跨语言通用的 `P(伴随 | 主变化已发生，环境合格)`。默认关闭伴随。启用后初值 100% 用于检查结果。研究所给的样本比例、共现比例和感知错误率绝不能直接填入。

## 已可试演的 13 种结果

在主编辑器选规则，展开“概率与伴随变化”。第一列对应内部示例 ID。两项古希腊语结果共用一个主规则。元音间浊化在常用预设中，其余主规则在“更多音变规则”。输入以空格分音段，简写的词形仅用于阅读。

| ID 与可尝试结果 | 对象与证据 | 建模限制 |
|---|---|---|
| `nasal` 词尾鼻音脱落，`pan → pã` | [Beddor 2009, Language 85, 785–821](https://doi.org/10.1353/lan.0.0165) 以发音和感知实验讨论元音鼻化与鼻辅音时长的线索交易。另参[法语鼻化的历时模型](https://linguistics.berkeley.edu/~bls/previous_proceedings/bls37.pdf#page=161)。 | 先有鼻化，鼻辅音减弱时元音可保留鼻化。一次替换压缩了可能的多个时期。只匹配词尾 `a n`。 |
| `click` 搭嘴音声门化，`ǃ → ŋ̊ǃˀ` | [Miller 等 2009，Nǀuu，`4.3](https://bpb-us-w2.wpmucdn.com/u.osu.edu/dist/4/25187/files/2016/01/JIPA_AMiller_published-1u7kmdn.pdf) 描述闭塞阶段鼻化在语者、语境及语次间有差异。[Demolin、Ghio 与 Harvey 2023，Hadza](https://www.internationalphoneticassociation.org/icphs-proceedings/ICPhS2023/full_papers/916.pdf) 区分伴随类型。 | 共时发音。声门闭合与软腭下降可协调，鼻腔气流还取决于时序。仅模拟一个复合音段。没有推导普通喉音、邻元音鼻化或历时出现率。 |
| `palatal` 软腭音腭化，`ki → t͡ʃi` | [Guion 1998, Phonetica 55, 18–52](https://pubmed.ncbi.nlm.nih.gov/9693343/) 研究软腭塞音和龈后塞擦音的声学相似与感知混淆。 | 实验支持路径的可解释性。显式中间项 `kʲ` 是作者建模。初始已有 `kʲ` 的位置不会被本轮重扫。 |
| `vowel` 韵尾 s 脱落，`esmi → eːmi` | [Kiparsky, Compensatory lengthening, `1.1 (1)](https://web.stanford.edu/~kiparsky/Papers/newyork.syll.pdf) 对比古希腊语方言的前接元音延长。 | 历史分析。仅建模 `e s m` 在 `i` 前的局部结果。无代偿的 `emi` 为创作基线。 |
| `geminate` 相同起点，`esmi → emmi` | [同一研究 `1.1](https://web.stanford.edu/~kiparsky/Papers/newyork.syll.pdf) 列出另一组方言的后接辅音延长。 | 两条路径互斥，当前须选一条。不能把两项当独立证据或同时延长两侧。 |
| `register` 词首浊塞音清化，`da → tà` | [Michaud 2012，表 1 与第 3–4 页](https://www.isca-archive.org/tal_2012/michaud12_tal.pdf) 综述越南语等语言的声调起源和后续调域分化。 | 历史简化。à 是较低调域的工作记号。既有调类、嗓音、入声环境都可能影响实际结果。 |
| `opening` 词尾 s 脱落，`mes → mɛ` | [Herrero de Haro 与 Hajek，Eastern Andalusian Spanish](https://doi.org/10.1017/S0025100320000146) 描述东安达卢西亚西语元音开化，也讨论分析分歧。 | 仅编码终点。没有推断所有尾辅音都触发开化，也不预设已成新音位。 |
| `backing` 辅音咽化，`tæ → tˤɑ` | [Jongman 等 2011，城市约旦阿拉伯语](https://kuppl.ku.edu/sites/kuppl/files/documents/publications/Jongman_Herd_AlMasri_Sereno_Combest_emphasis_JPhon_2011.pdf) 测量元音第二共振峰与强调音的关系。 | 共时声学差异的离散近似。只处理右邻元音，距离、方向和具体舌位仍有差异。 |
| `yod` 滑音脱落或合流，`tju → t͡ʃu` | [Beal 等 2020，十八世纪英语发音词典](https://doi.org/10.1017/S1360674320000258) 记录滑音合流与脱落的变异。 | 历史竞争结果。可理解成“独立 j 消失时是否保留其腭化线索”。不假定先删 j、再无条件塞擦化。 |
| `aspiration` 辅音群简化，`asta → atʰa` | [Ruch 与 Harrington 2014](https://doi.org/10.1016/j.wocn.2014.02.009) 以安达卢西亚西语两地、两年龄组分析 `st` 前后送气时长。 | 进行中的时序变化。二值符号无法表示同时存在的前、后送气和各自时长。 |
| `length` 擦音前鼻音脱落，`munθ → muːθ` | [Goering 2025 关于北海日耳曼语鼻音脱落的讨论](https://doi.org/10.1017/S1360674325000164) 对比相邻和非相邻的代偿延长。 | 本例隔离 `u n` 在 `θ` 前的变化。该文质疑另一项古英语 h 脱落分析，不能把两者混用。 |
| `coda` 词尾喉音脱落，`tah → taᶜ` | [Michaud 2012，表 1a–b](https://www.isca-archive.org/tal_2012/michaud12_tal.pdf) 给出越南语历史分析中尾 h 与 C 类的对应。 | ᶜ 为示意性的词源调类标签，不指定高低升降。与后来的调域分化分列。 |
| `lenition` 元音间浊化，`apa → aβa` | [Broś 等 2021，Phonology](https://doi.org/10.1017/S0952675721000038) 对大加那利岛西语元音后塞音的研究记录连续弱化和不同变体。 | 选择两个元音之间的 p，进一步弱化写作 β。所用语境、离散符号与同轮发生均为创作简化。 |

## 另 17 项应当区分的关系

以下是研究与实现候选，尚未提供内置开关。可复用部分文献的不同观察。新开关先验收适用范围、反例、表达能力，再进入工作台。

| 关联与证据 | 建议处理及反例 |
|---|---|
| 01 搭嘴音的喉塞释放、送气及鼻腔气流时序。[Hadza 仪器研究](https://www.internationalphoneticassociation.org/icphs-proceedings/ICPhS2023/full_papers/916.pdf) | 先做发音注释。鼻化时段与发声起点独立，单个鼻化特征不足以表达二者。 |
| 02 声门辅音邻近元音的鼻化。[泰语实时 MRI](https://www.sciencedirect.com/science/article/pii/S0095447018301384) | 研究中低元音跟在 h 后与跟在 ʔ 后有差异。不得把两个环境合并成一条通用喉化规则。 |
| 03 浊音的维持与后部成阻。[Ohala，Aerodynamics of Phonology](https://linguistics.berkeley.edu/~ohala/papers/SEOUL2-aero.pdf) | 发音条件提示。后部浊塞音仍可存在，不能自动加前鼻音、内爆或清化。 |
| 04 颤音维持与气压窗口。[Solé 2002](https://www.sciencedirect.com/science/article/pii/S0095447002901798) | 诊断建议。气压与气流实验的样本有限，不能推出所有鼻化或延长的颤音必然擦化。 |
| 05 鼻音后的塞音浊化。[Hayes 与 Stivers](https://brucehayes.org/papers/HayesAndStivers1995PhoneticsOfPostNasalVoicing.pdf) | 需要区分原有鼻音和上一事件新产生的鼻音。后者才是指定父事件的伴随。 |
| 06 表面相反的鼻音后清化。[Beguš 对历史路径的分析](https://scholar.harvard.edu/files/begus/files/begus_post-nasal_devoicing.pdf) | 分步保存中间环境，用来检验多步结果能否与单步假说区分。 |
| 07 鼻音与擦音间的过渡塞音。[空气动力与声学研究](https://doi.org/10.1159/000259949) | 可先试同一跨度的 `ns → nts`。需区分可听过渡、独立音位和真正插入。 |
| 08 唇软腭音的双重线索。[Ohala 与 Lorentz](https://pubs.aip.org/asa/jasa/article/61/S1/S32/743522/Acoustic-reasons-why-labio-velars-are-both-labials) | 机制候选。双重部位、唇化和双重闭塞需要分开，不能据此直接预设 `kʷ → k͡p → p`。 |
| 09 发声起始时间与元音基频的线索转移。[Kang 2014，首尔韩语](https://www.sciencedirect.com/science/article/pii/S0095447014000357) | 属于对立线索重分配。既要看受影响的音，也要看对立的另一项。 |
| 10 声母与元音音质、音高、发声态组合。[Chrau 调域研究](https://www.internationalphoneticassociation.org/icphs-proceedings/ICPhS2019/papers/ICPhS_2143.pdf) | 多个连续线索需联合建模。不能让气声、低调、音质各自无条件抽签。 |
| 11 塞音清化与调域建立的不同步。[Chru 研究](https://assta.org/proceedings/ICPhS2019/papers/ICPhS_566.pdf) | 用独立阶段记录源对立残留，避免一旦有调域就强制抹掉声母差异。 |
| 12 韵尾声门收紧与另一词源调类。[Michaud 表 1](https://www.isca-archive.org/tal_2012/michaud12_tal.pdf) | 先标记 B 类，另测塞音尾 D 类。没有依据给所有喉塞尾一个固定升调。 |
| 13 词尾变化后的远距元音开化或和谐。[Jiménez 与 Lloret 会议材料](https://roa.rutgers.edu/files/901-0207/901-JIMENEZ-0-0.PDF) | 需有韵律域、阻断和方向。相邻开化并不推出所有前序元音都改变。 |
| 14 后续高前元音与前一音节的变音。[Umlautless Residues in Germanic](https://www.cambridge.org/core/journals/journal-of-germanic-linguistics/article/abs/umlautless-residues-in-germanic/834EEE16DF84E4EB1D7F08ACB2E317B2) | 先保存触发条件，再考虑弱化或脱落。不同元音有残留例外。 |
| 15 异化与相邻音节送气的相互制约。[Grassmann 定律的希腊语限制](https://dingo.sbs.arizona.edu/~langendoen/GrassmannsLaw.pdf) | 要明确音节、形态域和方向。两处送气不能简单随机删除其中之一。 |
| 16 特征时序的重新分析与换位。[Blevins 与 Garrett，The evolution of metathesis](https://linguistics.berkeley.edu/~garrett/Blevins-Garrett-2004.pdf) | 应保留每段的来源和次序，防止把插入、删除和真正换位记成同一操作。 |
| 17 元音系统的链移。[Labov、Yaeger 与 Steiner 的定量研究](https://danielezrajohnson.com/labov_et_al_1972_1.pdf) | 系统级事件可能影响完全不同的词。应另作对立系统诊断，不能套用“只改主变化命中跨度”。 |

## 什么证据能支持概率

[Garrett 与 Johnson](https://linguistics.berkeley.edu/~kjohnson/papers/Garrett-Johnson_2012.pdf) 对发音与感知偏差的分类有助于提出路径。[Bennett 对搭嘴音的分析](https://roa.rutgers.edu/content/article/files/1622_bennett_1.pdf) 可作为气流调节假说阅读。即使一种解释成立，发音组合出现的比例也不能回答一个历史事件发生之后，另一个事件有多大概率出现。

历史资料要先明确分析单位、时间窗、合格环境和未发生案例。参考 [Beguš 对历史概率估计的讨论](https://www.cambridge.org/core/journals/phonology/article/estimating-historical-probabilities-of-natural-and-unnatural-processes/CAC83CE585B82836CBC0D3A4BCDF17EB) 与 [Bybee 关于词频和语境的讨论](https://www.unm.edu/~jbybee/downloads/Bybee2002WordFreq.pdf)。[UNIDIA](https://benjamins.com/catalog/cilt.308.21ham) 和 [Index Diachronica](https://chridd.nfshost.com/diachronica/) 适合寻找原始个案。缺乏可比的分母、未发生记录、亲缘与接触控制或样本外检验时，保留“未知”。

未来每条资料记录语言与方言、例词及原记音、证据类型、原文定位、主张及反例、符号近似、适用环境、出处与版本、审校状态。先由维护者核对能否表达，再独立审阅。仅收录自主撰写的说明与引用信息，不打包第三方论文或未授权词库。
