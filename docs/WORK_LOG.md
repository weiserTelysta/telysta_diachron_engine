---
document_type: runbook
decision_status: not-applicable
implementation_status: in-progress
normative_scope: current
last_verified: 2026-11-04
---

# 执行记录与恢复入口

本文只记录实际执行、验证和下一断点；工作包与启动门仍由
[执行计划](./PRODUCT_DEVELOPMENT_PLAN.md)决定，Gate 状态只读
[证据](./G0A_GATE_EVIDENCE_2026-07-17.json)。不得把本记录当成评审批准。

## 跨系统续作断点（2026-11-04）

本节是本次换系统的交接入口；下面按日期排列的旧“下一步”只代表当时记录。
当前产品队列只读 [PDP §22](./PRODUCT_DEVELOPMENT_PLAN.md#22-当前执行队列)，
实现状态只读 [CURRENT](./architecture/CURRENT.md)，不要从早期 Gate/历史路线另起队列。

### 同步位置与范围

- 远端：`git@github.com:weiserTelysta/telysta_diachron_engine.git`。
- 续作分支：`task/morphology-architecture-upgrade_2026-04-08_1`，不是默认分支。
  本次将此前未提交的本地开发、文档整理及 D1–D5-B2 一并形成阶段快照；实际
  提交号以该分支的 `git log -1` 为准，不在提交正文里伪造自引用 SHA。
- 用户本次明确授权把 `references/` 一起同步（约295 MiB，含PDF/教程/字体及设备
  排查笔记）；它覆盖上文历史记录中“references只留本地”的旧提交范围。
  这些是作者提供的参考材料，不是生产词库、已校验语料或自动进入语言真值的来源。
  `.gitattributes`将参考目录设为binary，防止跨系统换行转换改动原始PDF/RTF/文本字节。
- Git 不同步 `target/`、`.venv/`、工具缓存、真实 `.env*`、本机运行日志与浏览器
  profile。`target/finite-project-browser/` 内的档案/截图是本机测试产物；新系统
  可以重新执行脚本生成。真实作者项目若另存于仓库外，需要另行复制完整项目目录
  （包含 `project.json`、`objects/` 和已有恢复记录），不能只复制 manifest。
- 仅做 Git 存储同步，**不远端执行**。活跃 `.github/workflows/ci.yml` 已删除，历史
  示例在 `docs/archive/`；不要因允许 push 就恢复 CI、部署或远程执行环境。

### 已完成与当前边界

| 范围 | 交接状态 |
|---|---|
| D1/D2 | Rust有限语言生成、文本独立分析、音系/词句读音、有序词内音变、保守拼写和同版说明已实现 |
| D3 | 本地正式项目、完整重放、样例来源/当前结果、幂等/CAS/lease/单发布点与恢复已实现 |
| D5-A | 两个固定版本方案：SOV黏着型和SVO分析型，实际词界/词素/读音和旧字节兼容已验证 |
| D5-B1/B2 | 指定保存修订分支、独立后继/切换/重开、实际LCA的三方词句/读音/词项/规则对照及完整导出已实现 |
| 音频 | 源滤波/WAV试验保留，按用户要求后置；音系、发音表示、音变与拼写对应继续是主体必需 |
| D5-C1 | **尚未实现，尚无新的已接受ADR或持久化格式**；本轮中断前仅阅读现有样例/事务与意义权威边界 |
| 发布/体验 | 原生Tauri IPC/下载、Windows/macOS写入保证与真实作者研究尚未验收；Chromium不替代这些结论 |

正式客户端由Rust core/application/storage提供能力；Python用于旧引擎、研究与回归，
不要恢复Python sidecar作为生产writer。当前有限方案不是任意Blueprint编译器、
自由翻译器或已证明自然的社群演化模型。Rosé Pine视觉方向保留。

### 下一步可直接接续的工作

1. 读取 `crates/telysta-core/src/finite/{samples,transaction,model}.rs`、
   `crates/telysta-storage/src/finite.rs`、application的`finite.rs`及网页`finite.js`。
   既有样例是来源绑定的workspace材料，**不自动等于作者canon**。
2. 完成D5-C1必要合同并交独立新上下文AI审阅，再实施作者确认的完整本地流程。
   用户已授权专业AI代替人工/专家审核，不要重新等待专家招募。语言学审阅风格见
   `.agents/reviewers/` 三份 `AGENT.md`；作者不得自审替代独立结论。
3. 产品验收首先使用真实约束：`telysta`、`weiser` **原拼写保留、含义未定、读音未定**。
   留存原文→明确选择保留拼写/未决，或显式关联当前支持的词项/意义→确认→重开仍能
   区分来源、作者决定与程序分析。关联表达作者意图，不使未知词自动成为合法词条，
   也不能消除独立分析的歧义或修改语言结构。
4. 待审设计方向：确认绑定不可变SampleId及来源内容、确认时的head/branch/原因；
   撤销显式记录、身份不重用、旧决定不悄悄改写；活跃确认的来源不能无声删除。
   复用现有ledger/CAS/发布/恢复；仅在确有必要时显式分版，保留旧请求/对象/重试字节。
   **这些是待审方向，不是已接受schema**，不能直接依据聊天草案宣布v3已授权。
5. 再做D5-C2修改影响预览，然后命名/短场景、语言能力扩展和本地发行，具体仍随
   PDP更新。不要把本次Git交接当成产品最终完成。

协议容易混淆，接续时先确认：preview用例envelope已有v3；finite open/recover/submit
仍是request envelope v1（内部可装command v1/v2）；三方对照是request envelope v2
和response v3；**这些不等于持久化项目已到v3**。现有有限manifest/history/ledger
为v1或分支v2，state proof按profile使用v1/v2，旧读取不自动提升。

### 验证证据与换系统复验

D5-B2最终本机结果：Rust workspace **213 passed**（含storage50及120次真实进程
退出）、桌面JS **33 passed**；Python **744 passed +8既有strict xfailed**，752项
实际执行；fmt、all-targets clippy `-D warnings`、desktop locked build通过。
两profile真实Rust stdio驱动页面的三方对照、相同Markdown导出及陈旧失效任务通过，
390px/桌面截图已查看。两个独立AI审阅均无未关闭finding。

旧机环境：Linux 6.12.111+deb13-amd64、Python 3.13.5、Node v24.21.0、
Rust/Cargo 1.88.0。迁移整理后再次运行Python完整门，仍为744 passed/8 strict
xfailed，文档检查通过；本次没有功能源码改动，不把整理文档说成重跑了Rust全量。

这是上一开发机的已运行结果，不是新系统验收。源文件SHA/评审范围/ADR反向恢复链在
[AI证据](./evidence/AI_LOCAL_DEVELOPMENT_V1.json)，最近切片
`saved_branch_three_way_comparison`。ADR-015当前接受注记SHA256为
`1ad8766169c473b1aad21c5b6ac75fbc2760aea767d9734d3d84f2f736099d25`。
原始日志在旧机`target/d5-branch-comparison/`，不随Git上传；可依
[开发指南](./DEVELOPMENT_SETUP.md#跨系统恢复)重建环境和重跑。
历史G0A仍为blocked，不能将开发自测或本次push改写成Gate/远端attestation通过。

本机曾把native依赖装在用户目录，PATH和PKG_CONFIG_PATH补充如下；这些是旧机路径，
新系统应安装自己的Tauri前置依赖，**不要照抄绝对路径**：
`/home/weiser/.cargo/bin`、`/home/weiser/.local/share/telysta-tooling/native/usr/lib/x86_64-linux-gnu/pkgconfig`。
真实`.env*`不入Git；`.env.example`只预留未来可选LLM配置，当前未加载，默认关闭。
LLM继续只作辅助提案，不成为语言状态或生成内核的替代。

## 用户目标

本地客户端生成可使用的架空语言，解释音变历史、词源、语法与类型，支持句子
创作、基础读音和同版本语言文档。视觉采用 Rosé Pine；保证可读性、健壮性与
可访问性。每个阶段按评审、计划、执行、测试、复审循环推进。

## 当前循环：2026-10-12

- 起点：`9ff7e5e`；用户新增未跟踪的 `references/`，原样保留。
- 已核对：产品计划、路线图、能力地图、当前/目标/迁移架构、ADR 索引、存储
  与会话合同、审计台账、Python 和桌面入口。
- 评审结论：保留 Rust/Tauri 唯一权威与最小语言纵切；收敛重复进度描述；
  把基础读音和语言手册落实为有依赖的交付验收，而非无限后置的可选愿景。
- 环境已建立：Python 3.13.5 + Poetry 2.4.1 锁定虚拟环境、Rust 1.88.0、
  官方 Node 24.21.0。无 sudo，原生开发包解压在用户目录，链接系统运行库。
- `R0A-09 / COR-08/09` 进入本地复审：保持 v1 schema、身份和 replay 语义，
  已修复 lease 内 create-if-absent、core history extension、session/disk 双重
  revision 检查、publication snapshot、迁移 archive/primary/link 边界与 index
  authority。公开 save 保留签名但收紧为初始创建/相同重试，合同已明示行为变化。
  本地独立 AI 复审完成；正式 Gate 关闭与跨平台证据仍待完成。
- 桌面基线补齐 Linux RGBA 图标及 global command bridge；会话命令串行，
  不可编译的 Blueprint 明确提示。Node 处理函数测试已通过，不冒充 WebKit E2E。
- `R0A-10` 本地材料采集进入复审：`scripts/legacy_evidence.py` 逐项真实执行
  八个回放失败，保存原始字节、源码、JUnit、环境与 hash；五个黄金场景与原
  semantic hashes/hard errors 一致，未修复旧语言模型。旧 CLI/Streamlit 已
  标注研究边界。尚无 clean reviewed subject，不称正式冻结或 Gate closure。
- `R0B-06P` 初版位于 `experiments/meaning-workbench/`：Rosé Pine、canon
  输入、八项意图、两种方案概念、缺口提示和研究草稿导出；无权威状态或网络。
  已做浏览器自测，真实作者研究尚未采集，不计为 ProductUsabilityEvidence。
- 完整 evidence 刷新发现 `R0A-08` 的 Linux 验证遗漏：Python launcher 被
  `resolve()` 解到系统解释器，且定向 pytest 路径写死 Windows 分隔符。
  三个故障测试复现后修复；解释器还必须具有仓库 `.venv` 的 prefix，不能
  仅靠相同软链接目标冒充。前次失败已由生成器记录，未保留历史 pass。
- `R0B-01A-D/04B-D`：ADR-014 §4.4A 已提出 WordForm/occurrence + explicit
  orthographic base 决定，补齐 owner、hash、revision、normalization、迁移与
  保守拼写边界；22 个 mutable review vectors 在
  `tests/fixtures/orthography_review_vectors_v1.json`。仍 Proposed，reviewers
  为空；未写生产 schema、normalizer、realizer 或 analyzer。
- `R0B-05` 只新增 DataManifest 原始 payload checksum 验证，缺 hash 或字节不符
  均拒绝；不等于记录成员验证。Concepticon format 纠正为 CLDF Wordlist；
  PHOIBLE 的网站/CLDF 版本许可冲突已标注，尚未解决，不能仅补 hash 就放行。
- 用户要求已落实为三份专业 AGENT.md；新会话分别审查形式、实证与历时使用。
  已修订角色绑定/异拼写串读向量、真实材料意图关联、R2 手册与 R3 必需试听的
  验收链。生产手册、音频和真实作者研究仍未实现，不冒充规划已执行。
- G0A 仍 blocked；独立 ADR 接受、跨平台 attestation 和真实责任分配未完成。

### 本次续作：真实数据 → 意义反例

- `R0B-05` 研究切片完成并进入 Review：原包 DOI 14923561 的 MD5 与发布记录
  相符，SHA-256 `a385f04140540582222d6a57f596d38b28e4f5a39c02a828d9223f9cb540fc6e`。
  [切片](../experiments/concepticon-slice/README.md)保存 12 个定向源条目、12 个
  concept sets 和一个源词表记录；原字段逐列保持。离线重现、成员/映射验证
  与 15 项拒绝/完整性测试通过。独立复审发现并修复 `0/<NA>` 占位映射；真实
  数据与转换锁再次复查，无未解决 finding。不升级 Rust registry 的能力声明。
- `R0B-04` 轮换执行：独立审阅复现 SEM-N01 把 candidate 设为 required 后仍
  通过结构检查。补充 reading 定义、明确等价策略、identical/alias 阳性对照及
  矛盾突变回归；先见缺定义失败，再修正通过。新增四个 scope/commitment/report
  [review vectors](../tests/fixtures/meaning_review_vectors_v1.json)及有限模型见证，
  4/16 种关系赋值的 alpha 对照与捕获/角色/常量/域负例。仍属 mutable planning，
  不称 production IR、自然语言等价判定或 Rust round-trip 通过。
  复审继续发现预设条目丢失、问句 alternatives 非互补及 truth 标签未校验三个
  一致性缺口；补齐基线承诺、每个 polar issue 和标签检查及突变回归，独立重跑
  原反例全部拒绝，复查无遗留 finding。相关测试合计 32 passed。

## 独立 AI 审阅与复查

所有会话以 `fork_turns=none` 启动，自行读仓库，只读审查；修复由主维护会话完成。
不同方法不表示不同人类资历；未将本记录或会话名称写成 ADR/Gate 批准。

| 会话 | 范围 | 发现及复查 |
|---|---|---|
| `/root/architecture_review` | v1 storage/runtime/data/API | 复现写后 load 抢锁失败、pending migration 覆盖其他合法 legacy primary；后续确认 session hash 与 unconditional save 缺口。均修复并复查；创建/提交各 100 次真实锁竞争、迁移与剩余 authority probes 通过 |
| `/root/migration_review` | archive/journal、证据脚本、客户端边界 | 复现 archive 与 migrations 目录链接越界；修复后 unpublished/published/首次归档/恢复探针拒绝且保留字节。Windows reparse 仅源码复查。failure fingerprint 不认证缺陷机制的限制已写入合同 |
| `/root/linguistics_review` | 初轮领域/正字法/原型 | 人数冲突、试听前置漂移、保守拼写回析、跨贡献 NFC 对齐已修订并复查；22 个向量仍为 planning |
| `/root/linguistic_formal_round2` | [形式与反例指南](../.agents/reviewers/linguistic-formal/AGENT.md) | VAL-N02 角色名不能证明参与者绑定；R04/R20 可串入错误同音分析。增加绑定与 forbidden foil、每个拼写精确分析集，独立正反例复查通过 |
| `/root/linguistic_empirical_round2` | [跨语言实证指南](../.agents/reviewers/linguistic-empirical/AGENT.md) | Concepticon format 错误已纠正；doculect 一刀切已收窄；PHOIBLE 来源冲突准确披露但底层许可仍待解决 |
| `/root/linguistic_diachronic_round2` | [历时与作者指南](../.agents/reviewers/linguistic-diachronic/AGENT.md) | 原型真实 canon 与意图脱节、手册/试听未进入硬验收。现有人工关联、WS1-10/G2 导出与 STORY-10A/G3 试听已复查；受影响 R3 20 节点依赖检查无环 |
| `/root/concepticon_slice_review` | 实证指南；真实 ZIP、研究锁、转换与成员验证 | 核对 Zenodo、许可、全部 1+12+12 行，15 tests 与原包离线重现通过；占位映射反例已修复复查，无遗留 finding |
| `/root/meaning_scope_review` | 形式指南；Meaning oracle 与 scope/commitment | 原矛盾禁读被拒绝；新增向量复查的三个一致性缺口全部修复，原反例拒绝、17 项相关基线通过，无遗留 finding |

第二轮形式复查绑定的向量 SHA-256：

- linguistic regression：`f6710cd9384ef48755184e0fbafed84484d21c3e30e7e014d456027724d48945`；
- orthography review：`ba6303f2d6191d6c391fdaa9e2bdf9be57b0d2a4745080f08f5d07573076483c`。

本次续作的最终独立复查 hash：linguistic regression
`2d2e710f06e7064b35ba718a8f94aaed1aee9722e1d7c7487a8c0b2895a39bcf`；
Meaning review `21b90043217d5b7e2fb701d1ecf12c494260f235f15ae67aaaf789be37e69bf2`。

临时复现脚本在本机 `/tmp/telysta-independent-review-ipgm1xk0/`，不当作持久
发布证据。可长期复跑的回归在 Rust/Node 测试及 planning vectors 中；完整正式
attestation 仍需冻结 subject、记录责任/平台来源，并逐项满足对应接受条件。

## 恢复步骤

1. 阅读本文件与执行计划第 22 节，检查 `git status`、diff 和后台进程。
2. 运行相关完整门；本机 Rust 命令需要下述用户目录工具链与 pkg-config 路径。
3. 核对当前完整门结果与下述检查点。先完成下述平台草案复审和完整门，再进入
   production adapter binding plan，或准备有真实参与者的原型试用；在
   Accepted ADR/独立 Gate 证据具备前不实现 Proposed 持久化语义。
4. 继续可执行的 R0A 修复、R0B 评审材料与非权威作者原型；不虚构独立批准。

会话内持续执行已获用户授权。额度恢复后的自动调度尚未设置：当前 IDE 会话
没有通用计划任务工具；不能把本文件或后台 shell 当成模型自动唤醒机制。

## 本机验证环境

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export PKG_CONFIG_PATH="$HOME/.local/share/telysta-tooling/native/usr/lib/x86_64-linux-gnu/pkgconfig"
```

标准开发机应按 DEVELOPMENT_SETUP 安装系统开发包；上面仅是当前无 sudo 环境
的适配，不作为其他发行版已验证的证明。日志在忽略目录 `target/`，最终完整
检查结果与下一断点在本轮结束前更新。GateEvidence 仍是唯一 Gate 状态来源。

## 2026-10-12 验证检查点

- Linux Rust 1.88.0 完整门：工作区 83 tests、fmt/clippy/desktop build 通过。
  其中 core/storage 80 项已由独立 AI 复跑（storage 30）。本机故障曾定位到 native 开发库与
  仓库缺失 PNG 图标，已解决。本地工作区不等于 fresh-checkout attestation。
- Node：桌面处理函数 7 项、作者原型逻辑 7 项通过。
- Python 完整门：646 passed / 8 strict xfailed；本次新增 24 项。完整复验
  已通过，最终 subject 以最新 GateEvidence 为准。归档测试 9 项、evidence generator 56 项通过。
  中间直接检查曾为 621 passed / 8 xfailed / 1 failed，
  唯一失败是修改 subject 后生成证据过期；现已由 evidence generator 刷新并
  完整复验通过，未修改断言或手工伪造 hash。最终记录以最新 GateEvidence 为准。
- Chromium 153 / Playwright 1.63.0：原型离线加载、Unicode/注入文本安全呈现、
  Markdown 下载、编辑失效、可见键盘焦点、390/720px 重排通过；截图已视觉
  复核，移动端字体增大后的复跑也通过。没有 Windows/WebKit E2E 声明。
  新增真实材料意图笔记后的离线填写、导出、失效与移动端重排复跑通过。
- Legacy 原始采集：`target/legacy-evidence/2026-10-12-local-03/`，8 个真实失败、
  5 个黄金场景、268 文件校验通过；这是当时源码的可校验快照，后续源码变更
  不改变这份历史材料。更早失败/试运行目录保留供诊断，不作最终证据。

## 续作断点：2026-10-14

- 上一完整验证是 646 Python passed / 8 strict xfailed、83 Rust、14 Node；之后
  的完整复验只以最新 GateEvidence 的 verificationRuns 和 subject 为准，不能
  把旧 fingerprint 当成本次证据。
- `/root/platform_adr_review` 的新上下文只读评审提出三个 P2 草案缺口：同一
  Operation 输入变体矛盾、rngLock 无法表达必需预算、manifest 替换后失败未闭合。
  本轮选定固定输入 Operation，Run 仅由 role/runKey 派生 stream root；补齐预算、
  完整 frontier 与跨记录校验；补充八个 pre/post publication planning states、
  目录持久化和 `commit_outcome_unknown` 协议。全部 ADR 仍 Proposed，未改生产身份、
  RNG raw stream、writer 或 replay。
  `/root/platform_contract_recheck` 发现无 Run Operation 的重复预算和 uncertain
  replace 判定漂移两项 planning 检查缺口；修复后原反例均拒绝，9 项定向基线
  通过，复查无遗留 finding。真实恢复器、writer、rootSeed wire 与 authority
  canonicalizer/KAT 仍待后续闭合，不能把这些检查计为生产能力。
- 验证器曾只把结构合法的外部声明当作可信条件；定向测试先复现未拒绝，再增加
  明确的 external trust unavailable 边界，57 项 generator tests 通过。账户同意、
  provider 与 terminal payload 受信验证尚未实现，不能签发 passed；没有绕过开关。
  `/root/gate_verifier_review` 会话未完成，不记为独立通过；本修复目前是主会话自审。
- 文档旧口径已修正：当前 GateEvidence 是 v3 blocked candidate，不是旧 v1/v2；
  Linux 本地检查也不等于 Windows/Linux 远端 attestation。
- 本地《普通语言学教程》为 337 页扫描本；已视觉核对封面、版权及 PDF 3–6 页
  目录/出版说明，文本提取为空，尚未精读正文。未把目录当作模型证据或复制进产品。
- 上述平台切片完整门已通过：652 Python passed / 8 strict xfailed，83 Rust，
  14 Node。进入下一轮当前只读桌面输入修复：独立审阅复现 JS 把
  `candidateCount:8.0000000000000001` 转为合法整数 8、将 9007199254740993 改值。
  前端改传原文，Rust 直接解析；同名命令兼容旧 typed 参数，恰一个非 null 输入。
  schema/hash 算法/持久化身份不变。Node 原反例先失败，再修复；新增 Rust 精确
  整数、原文/typed 同报告、小数/歧义输入负例。编辑使报告失效，迟到成功/错误
  不能显示为当前文本的结果。独立复查原数值反例、null/缺失/双传、旧调用兼容，
  并复跑 5 Rust / 9 Node；复审无遗留 finding。仍无真实 WebKit IPC 声明。
- Blueprint 修复完整门已通过：652 Python passed / 8 strict xfailed、85 Rust，
  桌面与原型 Node 合计 16 项。此后进入 rootSeed wire planning slice：目标协议
  使用规范 ASCII 十进制字符串，schema 闭合 u64 边界，Python/Node 独立整数
  oracle 与 Rust parse/canonical cross-check 已通过。当前生产 RunContext/demo、
  冻结 KAT 与 raw RNG 算法未改，源归档不得重写或先经 JS Number；目标 DTO 仍未实现。
  新增 Node wire 检查已接入 Linux CI。`/root/rng_wire_review` 独立分解范围正则为
  38 个连续不重叠整数区间，并用 104,296 个边界/格式案例跨语言比对；无 finding。
- 当前完整门入口继续为 `generate_gate_evidence.py --verify`，其输出与 STATUS
  是本次 subject/环境/结果的唯一机器记录。下一断点是 R0B production adapter
  binding plan 与 authority hash review decisions；受信外部 attestation 尚无实现，
  不把本地自测作为 Gate 批准。
- 本轮将源代码和评审材料准备为隔离本地分支 `codex/review-baseline-2026-10-14`，
  用独立检出执行完整门；不切换当前工作分支，不推送，不纳入用户 `references/`。
  精确 subject、环境与结果只读该候选的生成 GateEvidence/STATUS，不把本地候选
  称为正式 clean baseline acceptance、远端 attestation 或 G0A 通过。
  初始候选 `5b51d9add04b86ed3121b63b5a9800464c40d59b` 收录 74 个实现/评审文件；
  独立 venv 按 poetry.lock 的 48 个分发包及 wheel SHA-256 重新安装，不复制旧 venv。
  首次验证真实失败：verifier lease 把 linked worktree 的 `.git` 文件当作目录。
  新回归先复现失败，再改由 Git 定位当前检出的 metadata 锁；同一检出竞争仍拒绝
  且输出不变，58 项 generator tests 通过。`/root/checkout_lease_review` 在普通及
  linked 检出独立验证跨进程拒绝、带空格路径和正常/异常清理，无 finding。
  修复后 clean run 结果以候选分支最新 subject/生成证据为准；初次失败日志
  保留在候选 target 中。
  最终源 subject `f13e869c70289f69919d73512058b6b9d6c9b247`、生成材料 HEAD
  `24005a7b03d13f2c8605e73a69bd668346a7051f`：完整门 654 Python passed /
  8 strict xfailed、85 Rust、17 Node 通过。`/root/clean_candidate_review`
  独立重跑完整 Python 与 Node，核对 27 个 hash、subject/tree/fingerprint、锁与
  日志、STATUS 逐字渲染，无 finding。其后提交仅两份生成 blocked 文档，检出
  clean，无 references 或缓存纳入。Rust 复用主检出 target 缓存，reviewer 只核对
  Rust 日志未重建；没有 Windows/WebKit/远端 provenance/人类批准。当前分支未切换
  或提交；候选不会被后续工作静默改写。忽略目录 `target/clean-candidate-independent-review.json`
  保存本地范围摘要，不构成正式 attestation。

### 下一循环：ProjectAuthorityHash 评审材料

- 用户问题：多年后保存/恢复项目时，应能检查所有分支、依赖和迁移来源，不能只
  验证 UI 当前 head。检查发现 ADR-012 文本声称覆盖 state/dependency，而 schema
  没有对应显式字段；本轮在 Proposed 材料补齐 stateSemanticHashes、dependency
  bundle root 和 hash profile，state/history branch key 集必须完全相同。
- 假设：覆盖、自引用排除与重复键拒绝是 hard correctness constraint；受限 JCS
  profile 是待接受的工程选择；不对语言自然性提出经验或因果结论。
- ADR-012 §3.2 集中定义 UTF-16 key 排序、Unicode scalar 原样/控制转义、UTF-8
  规范字节、domain separation 和唯一根字段排除；不执行 NFC 或缺省填充。两组
  native/legacy known-answer 使用明确的假 preimages；主 record bundle 仍为格式
  sentinel。只读研究工具及 Python/Rust test-only cross-check 已进入独立复审。
  未改变生产 v1、replay、semantic hash/RNG baseline 或添加 writer；无生产迁移。
- `/root/authority_hash_review` 用独立 Node UTF-16/ECMAScript serializer 重算两组
  bytes/digest，与 Python/Rust 一致；另做 18 个覆盖变更、25 个拒绝反例、全部
  ASCII 控制字符与 Unicode 排序/normalization 对照，无 finding。独立运行
  Python 23 项、Rust 1 项通过。最终向量 SHA-256
  `1beadeab8480386680867e2362e2cae3df38541cd0ec8af0b6b8123a1e067f87`；
  工具 `02e0e42dfc883d5c49ef8819d6ceaa9ebc2c9516850ee63c1c4dad6562d70a77`。
  仅审阅该 planning slice；真实 graph/replay/migration/GC/平台发布和正式批准
  均未验证，完整本地门以最新生成记录为准。
- 下一断点：完成该切片的独立复审和完整门，再进入 R0B adapter binding plan；
  target graph/schema/replay 验证、受信 attestation 与正式接受仍不由本工具实现。

### 下一循环：语言学执行链的研究入口

- Authority review 切片完整门通过：677 Python passed / 8 strict xfailed、
  86 Rust；原生产 semantic/RNG baseline 未改。随后轮换至 R0B-04A。
- 用户问题：反例文档如何进入实际、可重复的检查，又不把未实现的生成器算作通过。
  最小 registry/schema 与 `scripts/linguistic_review.py` 固定运行三组既有 hermetic
  测试、验证 input locks、记录完整源码 fingerprint 前后值；不接受命令或插件路径。
  这是 hard correctness/research scope，不提出语言普遍规律。无生产 schema迁移。
- 从三个 pack 登记 24+4+22 个 case，保持原 G0B/G2/G4 与 future 状态，精确拒绝
  缺 case/改 Gate/虚构 adapter/输入 hash 过期。当前三组真实执行 9/8/15 项，
  Orthography 没有执行检查；报告明确生产 case 执行数为零、无 capability claim、
  Gate 未评估。12 项 harness 拒绝/完整性回归通过。
- `/root/linguistic_runner_review` 按形式指南，在早期版本实际复跑 32 项，确认
  no-run、删除 case、future→pass、改 Gate/adapter、未知 check、PYTEST_ADDOPTS
  注入和真实全 skip 反例均未被记为成功。审阅了随后新增测试；但最终字节复核
  遇到模型 usage limit，未完成。不得把早期结果当最终独立批准。当前只计主会话
  完整验证；恢复后先让新上下文 reviewer 复核最终版本，再继续下一个切片。
- 全部 production adapter schema、冻结 TaskPack 与真实 Rust 绑定仍未实施；
  不将三个研究组称为生产语言学 runner 或 G0B 关闭。下一断点为复审、完整门与
  新候选检出验证，再按 Accepted authority 准备后续 adapter 设计。
  Orthography 的 forbidden/合法歧义约束是后续待执行工作，尚未增加新 oracle。
- 最新主检出完整门已通过：689 Python passed / 8 strict xfailed、86 Rust、
  17 Node，fmt/clippy/desktop build/docs 全部通过。G0A 仍 blocked，生产语言生成、
  同版本语言手册与基础读音尚未实现，不把这些研究检查当成功能交付。
- 为保留最后两个切片，另准备本地分支 `codex/review-contracts-2026-10-14`；
  旧 `codex/review-baseline-2026-10-14` 保持 `24005a7`。新分支复用原隔离检出的
  已按锁重新安装的 venv 和主仓 Rust cache，生成证据记录实际 source/run；不是
  新一轮依赖 bootstrap 或独立远端复核。当前工作分支与用户 references 保留。
  恢复后先读最新候选的生成记录与 WORK_LOG，不把旧完整门移作新字节的证据。

## 2026-10-14 续作：执行真值、正字法关系与可选 LLM

本轮规划复审保留客户端/Rust 权威与 R2 最小语言、同版本说明、R3 受限试听的
交付链。当前主要欠缺仍是真实领域执行、正式接受和跨平台证据；新增研究检查
不能替代它们。进度继续集中在本文，WBS 只在执行计划、能力边界只在合同维护，
不另起一份评审/执行计划。

- 上轮未完的最终复审已重新独立执行。`/root/linguistic_runner_final_review`
  复现 P2：函数内 skip/xfail 有 call report，旧 harness 会误计完整通过；临时
  副本把三组改为 9/8/15 个真实 body skip 后 CLI 仍返回成功。新回归先 RED，
  再将临时 metrics 升为 v2，记录排除 skip/xfail/非严格 XPASS 的 passedCalls；
  研究组必须 require_all_passed，默认 runner 保留八项 legacy strict xfail。
  独立重跑原 CLI 反例转为 exit 1，partial/marker skip、xfail、XPASS 也拒绝；
  runner/harness/legacy 共 32 tests 通过，真实 legacy history 3 passed/8 xfailed。
  无遗留 finding。shared runner 最终 SHA-256
  `62ece57c98ac6536bc116ac325ed3d3d06977b2a9e1cdf5b3f6fbdda87e4fd0a`。
- 下一切片只检查 ORT-R04/09/15/16/20 的有限 spelling-analysis 关系。明确给定
  许可映射，观察必须绑定独立 requested input、同版本 locks、精确 analysis ID、
  respelling 与当前 phoneme refs。阳性对照加错误分析、缺失/重复读法、万能分析器、
  always gap/incomplete、旧读音和预算反例均检查；没有实现 normalizer/parser。
- `/root/orthography_oracle_review` 发现 R20 的 given.orthographyRevision 与
  oracle lock 可矛盾而不拒绝；单字段回归先 RED 后修复，独立原反例被拒绝。
  最终 11 项 oracle、14 项 harness 测试通过；实际四组 9/8/15/11 均实际 pass，
  无遗留 finding。oracle hash
  `dd8c1bb07feebede9ef6ceea11bb177be2ca9a6a39363a1bbdaf227c2c29a010`；
  向量 hash `daa2fd1c8caee59ba8245d7c0b1c66a4de827fa57a62f0350d1e912c6a958703`。
  只覆盖五案的关系 facets，其余 17 案、IGT、音变、replay、生产 IR/adapter 未执行。
  50 个生产 case 仍 future，生产执行数为零；不算 G0B/G2 或 ADR 接受。
- 重新读完用户的 2065-byte《律史前月读教程》文本；大小写赋义等只作为创作
  偏好研究，不升级为自然语言普遍规律，不复制词表或写入产品数据。官方 Unicode
  规范及本机 UCD 版本边界已核对；本切片不调用 Unicode normalization。
- 用户补充要求的 API key 入口已预留在 `.env.example`，`.env.local` 等真实配置
  已 Git ignore，key 为空且默认关闭。当前 Rust/Python 不读取模板，不新增网络
  调用或 agent loop；生产凭据服务、限额与 Proposal Escrow 仍是后续实现。LLM
  仅解析、提议、解释，不参与权威生成/归约/验证，核心、说明和试听不依赖 key。
  此为 creative/product preference 与既有 hard authority constraint，无迁移。
- 当前切片进入完整验证；精确 subject/run/results 只看生成 GateEvidence。下一
  断点是保留审阅候选、推进其余正字法/IGT 的规划 oracle 与发音计划评审准备。
  G0A/Accepted ADR 前不新增 target writer 或正式语言生成入口。
- 本轮完整本地门通过：706 Python passed / 8 strict xfailed、86 Rust、17 Node，
  fmt/clippy/desktop build/docs 通过。新增两项已复现 finding 均完成独立复查；
  oracle范围文字也经独立终核。G0A 仍 blocked，没有 Windows/WebKit/受信远端
  provenance 或生产生成、语言手册、读音能力的新增声明。
- 本轮另存本地候选 `codex/review-orthography-2026-10-14`；保留之前两个候选
  分支，不切换或提交用户当前分支，不包含 references 或真实 `.env` 文件。新候选
  沿用既有锁定 venv/构建缓存，精确结果由其生成证据记录，不称重新 bootstrap。

## 2026-10-14 续作：真实材料约束与关联保护

- 新上下文 `/root/next_slice_architecture_review` 复核下一纵切：当前 session/query
  仅支持既定摘要，不能从 Genesis/整状态修订推断音变因果；新增生产命令与客户端
  仍受 R1 门约束。建议优先真实作者流程，不无限累加研究 oracle。该评审不接受
  Proposed ADR、不替代 accountable owner 或跨平台终态证据。
- 用户问题：编辑或调序已有材料后，旧序号笔记是否仍指向原材料。实际发现同条数
  调序会静默重绑定；先用旧实现复现两个失败测试，再增加原始输入绑定与显式
  重新核对。保留笔记、废弃旧预览、暂停整理和导出；精确还原才恢复，无 NFC/trim
  或行数猜测。用户保留拼写是 creative preference，关联不静默改变是软件约束；
  这是临时研究 UI，不改 Blueprint/状态/历史 schema、RNG 或生产语义 baseline。
- `/root/canon_intent_binding_review` 按历时语言学指南独立复查，Node 10 项与
  官方 Chromium 检查通过，另运行 11 项实际浏览器探针，覆盖同数替换/调序、
  Unicode 原始差异、空白、只改笔记不解除过期、精确还原、清空重写和键盘确认。
  最终无 finding。reviewer 没有重跑旧版本；RED 由主会话实际复现。已审 app.js
  SHA-256 `f42e5962123fba3d8058dd701de873807de0bdcbd84605fffa56773b63ac96a1`，
  测试 `aa4933ae64a8379bd6bf3900b0f826afacce7d9d88944eeaba50c1fb77ac3713`。
  README 后续仅更新部分采集说明；不把浏览器自动化称真人任务或辅助技术认证。
- 用户直接提供两条名称，后确认含义未定、保留原拼写。助手离线代录两条名称及
  两条保留约束，未推断发音/词源/语义，也未代选固定练习或候选概念。实际导出
  保留原文与未知项，无远端请求。原始材料、截图与记录留在 ignored
  `target/author-pilot/2026-10-14/`，不提交为 fixture/default corpus；草稿 SHA-256
  `093993657d811ab9c5f69291bdab47d259342e571e18078f6ab48f9390bed785`。
  这不是完整作者研究：材料仅两条，约束不算 5–10 项交际意图，作者未亲自操作
  UI，比较/编辑任务、替代工作流及转向条件未观察。不计 ProductUsabilityEvidence、
  G0B、语言生成、语言手册或音频能力。
- 本切片进入完整门与新隔离候选保存；当前分支和旧候选保持，私人材料不复制。
  下一断点：读取本轮生成记录，继续观察真实作者任务或取得 G0A 尚缺的责任与
  受信平台证据，再启动对应生产纵切；不绕开 G0A/Accepted ADR 追求演示功能。
- 本轮主检出完整门通过：706 Python passed / 8 strict xfailed、86 Rust、20 Node，
  fmt/clippy/desktop build/docs 通过；独立 Chromium 交互检查亦通过。新增本地候选
  `codex/review-canon-binding-2026-10-14` 沿用既有锁定 venv 与 Rust cache，不称新
  bootstrap 或远端批准。最终 source/run/results 以各自生成记录为准，G0A 仍 blocked。

## 2026-10-15 续作：发音前置合同评审

上一轮是 progress：完成关联保护、真实材料部分采集及本地候选保存；候选
`codex/review-canon-binding-2026-10-14` 封存于 `93ab1f2`，不把它的验证移用到
本轮新字节。完整产品目标未缩减，G0A/Accepted ADR 仍限制生产推进。

- 用户重申客户端、可信结构/历史、句子、语言文档和基础读音目标。复查发现
  STORY-10/SPH-003 的简写次序没有区分异音所需的结构韵律与后续话语韵律。
  新上下文 `/root/pronunciation_boundary_review` 独立给出重读 onset 异音反例，
  并指出现有正字法 oracle 实际只比较音系引用，不是 phones/发音计划。
- 候选阶段合同与四对人工 trace 合并至 ADR-014 §4.6.1；两个主计划只同步
  摘要并链接，研究路线的旧示意图显式退回研究分层。不另建发音规划文档或
  研究执行器。闭合当前输入/locks、结构韵律依赖、有限次序/重算、局部 phone
  token、多对多来源和独立 renderer coverage gap。生产 schema、writer、RNG、
  hash/replay 与迁移均未改变；R0B-04B-D 内评审，不新增第三条 WIP。
- 示例 aspiration 是 creative profile，不是经验先验/普遍因果律。当前输入
  绑定、不静默吞音和拒绝 stale lock 是软件约束。新文献阅读范围和限制统一
  记录在研究路线 §17：Praat 官方说明、Yan 2021 官方摘要及 Kaplan/Kay 元数据；
  未运行/分发外部语音工具、模型或数据，不引入依赖或凭据。
- 复查原反例后，又补全 coda 对照的三个 occurrence/两个完整音节，两个元音
  分别对齐；只有必需声调关联不受支持才产生该缺口，无声调需求不无条件拒绝。
  `/root/pronunciation_boundary_review` 终核无 finding，ADR-014 SHA-256
  `3b10a79d7ee4351a1fd500ab5d1f11d44aef0b26945e4c1894d514edad3a4ea8`。
  这是只读合同复审，没有运行生产发音验证或接受 ADR。
- `/root/pronunciation_empirical_review` 按实证指南另行终核最终 ADR 字节和三项
  一手来源，无剩余 finding；确认双重读仅作人工压力输入、声调缺口有必需条件，
  且网页说明/摘要/元数据的使用未越界。它未重读全文或核查全部历史文献，也
  不证明生产发音/自然性。本轮仍只有一份候选合同，不设独立第二套发音 schema。
- 正字法研究测试只修正 docstring/局部变量的 phones 用词并刷新对应 manifest
  输入锁；判定行为不变。相关 25 项与文档检查通过，完整门继续由生成记录绑定。
  四对手算尚无 adapter，不算 STORY-10/10A、语言生成、手册或音频交付。
- 自动恢复边界按 [OpenAI 官方 Goals 文档](https://developers.openai.com/cookbook/examples/codex/using_goals_in_codex)
  核对：持续目标由系统在空闲等安全边界触发续作，生命周期恢复仍由用户/系统
  控制。本会话没有可配置的额度重置唤醒工具；未创建定时器或承诺五小时后唤醒。
  代码、生成证据与本文用于恢复，保留完整目标，不把阶段完成称为项目完成。
- 下一断点：核对本轮生成证据与最终复审结论；真实作者操作、责任分配、决定
  接受和受信平台终态证据仍未取得。下一产品实现仍优先有来源的作者任务失败，
  G0A 前不扩张正式命令/生成器，不以无限增补 oracle 替代可交付产品。
- 本轮主检出完整门通过：706 Python passed / 8 strict xfailed、86 Rust，
  fmt/clippy/desktop build/docs 通过。生产 Node/浏览器代码没有改变，不把上一轮
  浏览器结果当新发音测试。新本地候选使用既有锁定 venv/构建缓存；精确最终
  source/run 由生成 GateEvidence 记录，G0A 仍 blocked，无远端 provenance。

## 2026-10-16 续作：仅本地验证与阶段代码保存

- 用户授权必要的阶段 git push；已将先前冻结候选 `e481bc4` 推送至
  `codex/review-pronunciation-contract-2026-10-15`。旧 workflow 的 push trigger
  自动启动 GitHub run `38780279304`。随后用户明确“远端不要执行”，该指令立即
  覆盖后续执行安排。已核实旧运行终态为 Failure，没有继续运行；不是取消成功
  或远端通过。其 Python 3.12/3.14 失败原因未取得，不据本地结果推断原因。
- 原 workflow 原字节移动到 `docs/archive/ci-workflow-2026-10-16.yml`，活跃目录
  不保留 yml/yaml。新增本地回归拒绝任何活跃工作流；旧 matrix 仅作历史参考。
  本地候选分支 `codex/local-verification-2026-10-16` 的首个提交 `5b4cb49`
  保存此变更并已推送，6 项本地相关检查通过。没有创建 PR、merge、部署、
  hosted service 或新的远端运行入口；后续 push 只保存代码。
- 用户执行偏好同步到根 AGENTS、README、执行计划和开发环境；主计划统一声明
  本地运行/验证，不再安排远端 CI。旧 Proposed policy 的远端 predicate 与新
  范围不一致，须评审本地替代证据合同；本轮不删 predicate 放行、不伪造受信
  provenance，现有 Gate 继续 fail closed。语言/RNG/存储 schema 与语义不变。
- 本地复现实际缺陷：Python 3.10 无 `tomllib`，三个直接导入使 Docs/collection
  失败。已增加标准 backport 导入、显式条件开发依赖 `tomli>=2.4.1,<3.0`，
  用仓库外 Poetry 2.4.1 重锁；既有 tomli 2.4.1 payload 和所有包版本未升级，
  lock 仅 content-hash 改变。研究 manifest 的三项 input locks 随源码同步。
- `/root/python_ci_compatibility_review` 在 /tmp 独立取得冻结候选的实际 RED：
  CPython 3.10.22 的 check.py 在 Docs exit 1，两测试 collection exit 2。其
  最小修复副本完整 GREEN：706 passed / 8 strict xfailed。原冻结候选本地
  3.12.15/3.14.8 各 706 passed / 8 xfailed；这些是 Debian 本地结果，不是
  Windows 或远端证明。解释器/uv 与锁定环境均留在 /tmp，不成为产品依赖。
- 正式补丁相关 78 项、文档、Poetry check --lock 已通过，进入完整本地门和
  最终跨版本复核。作者原始材料与 references 不纳入任何提交。实际版本、
  source/run、完整结果由本轮生成记录与最终断点确认，不能沿用旧候选证据。
- 责任信息目前只确认“由用户指定的其他维护者或团队负责”，尚无具体人选；
  owner/capacity 保持未知。下一切片为本地验证证据合同评审及已确认问题修复，
  不借用户禁止远端执行之机绕过其余 ADR/Gate，也不以更多 oracle 代替产品。
- 正式补丁 `9c15712` 经同一独立 reviewer 在三个新本地副本终核：3.10.22、
  3.12.15、3.14.8 各 707 passed / 8 strict xfailed，715 collected/executed、
  707 passedCalls；检查后均无 tracked diff。归档 workflow 与旧版原字节一致，
  无活跃 workflow；15 个 input locks 与 Poetry check --lock 均通过。独立复查
  记录 SHA-256 `b12646b220a54d992ae4c2477b790c19ce38e35f0da12ede29d3d6b02b3efe4e`。
- 主检出及隔离候选的完整本地门均通过：707 Python passed / 8 strict xfailed、
  86 Rust；另运行 20 Node 项全部通过，fmt/clippy/desktop build/docs 通过。
  最后只补本执行记录，再由生成器绑定最终 source/run；不修改生产 baseline。
  本轮不执行更多远端任务，阶段提交仅保存代码，G0A 仍 blocked。

## 2026-10-16 续作：真实输入锁与本地诊断记录

- 复审长期目标与当前允许范围：R2 的可执行微型语言/同版本说明书、R3 的作者
  流程/基础本地读音、后续机制历史和语言家族仍是交付路径。现有原型和有限
  oracle 不能替代这些产品；未生成语言、说明书或音频。当前允许修复验证本身，
  不新增生产权威写入者、不在 G0A 前实现被保留的正式命令。
- 独立 `/root/local_evidence_slice_review` 在新上下文建议最小本地采集，并发现
  `_lock_file_hashes` 取 HEAD blob、执行却读取工作区的真实不一致。两个新回归
  先 RED 后 GREEN：现在取实际工作区字节，缺失不回退 HEAD。subject comparator
  仍独立检查提交内的锁，不重写历史运行，也不声称 dirty 输入属于旧提交。
- 新 `telysta-local-verification-bundle.v1` 是忽略目录中的本地诊断 sidecar，复用
  原命令表/lease，在最终 docs、发布和 fingerprint 检查之后封口。原始合并日志
  直接落盘，不解码/截断/缓存全部输出；完整 preflight 与初末源/实际锁同时记录。
  源干净是软件硬约束；记录成功仅为软件诊断，不是假设、经验先验或自然性评分。
  语言 schema、writer、RNG、semantic hash、replay、迁移和 Gate policy 未改变。
- 一手资料仅作采集设计参考：[W3C PROV-DM](https://www.w3.org/TR/prov-dm/) 的
  entity/activity/input 关系与 [Reproducible Builds 环境记录](https://reproducible-builds.org/docs/recording/)。
  本轮查阅网页相关内容，未声称该 sidecar 实现完整 PROV 标准或已独立重建。
  SCiL 2026 论文页只作最新研究范围核对，未用未读全文推导新语言学规则。
- 只读 checker 绑定同一 checkout 的实际当前 snapshot、完整固定 plan 与目录，
  检查结构、原始 log hash/大小、完整环境和时间次序。它不运行 bundle 的 argv。
  全体记录仍可能被整体改写；本地 checksum 不是执行真实性、独立评审同意或
  跨平台证明，不添加 remoteProvenance，不改变 blocked 状态。
- 独立复审实际指出任意 argv、bool 退出码、无效时间、缺字段、FIFO 阻塞等
  反例；已补完整 plan/source 比对、严格结构、普通文件与 aware 时间检查。
  原始字节子进程、启动/命令失败、中断、写故障、源/锁变化和最终 docs/发布
  失败进入测试。说明集中合并到 DEVELOPMENT_SETUP；主计划和 v3 model 只链接，
  不增加第二份计划或重复保存运行计数。
- 终核又实际复现“分发 digest 非 hash、Rust/Cargo 版本不符但布尔值 true”可误报；
  已约束 hash 结构，并在本地 wrapper 复用现有 exact-MSRV 版本判定和计划解释器
  绑定。短命令成功 bundle 上逐字段篡改均必须拒绝，不另写工具链版本解析器。
- 最终限定代码复审无剩余 finding；两文件 89 项通过，精确 SHA 长度的最后小改动
  另跑 5 项 capture 回归。新 helper 的 24 项在既有本地 Python 3.10.22/3.14.8
  环境各通过；这不是两个版本新的全套结果。源 `7e7c4cb325491f50266170e06ba344e94a4b73ec`
  的真实完整本地 capture 为 `run-c8w8e1ig`：738 Python passed / 8 strict xfailed、
  86 Rust，fmt/clippy/desktop build/JS syntax/最终 docs 均通过，10 条日志完整。
- 同 reviewer 对该真实 bundle 独立运行只读检查并复核实际锁和全部日志，初末
  source 相同，无新增 finding；manifest SHA-256
  `74bc59a9cd56c10157ff7988f0d267709c62916862a3a78e06231de161ef83ef`。
  核查不认证执行真实性、不接受 Gate。源码再补本文和路线图简化后，最终源需
  重新完整本地采集，不能移用 `7e7c4cb` 的运行；最终断点写入本地 target 并由
  生成 evidence 绑定。路线图合并掉旧数量与远端等待项，只链接 runbook/执行记录。
- 下一循环仍先处理本地替代合同和可确认的作者任务失败；实际 owner/capacity、
  Windows 本地证明、所需决定接受和真实作者操作尚缺。产品目标、Rosé Pine、
  同版本说明书及受限本地发音未降级；未配置额度恢复自动唤醒，使用保存的代码、
  evidence 与本记录恢复工作，不声称已完成整个项目。
- 最终故障复核另实际复现 capture ctor 失败时旧 JSON `passed` 可残留（RED）。
  已把 clean snapshot、固定 plan、记录创建整体延后至既有 blocked checkpoint
  落盘后执行，未复制第二套失效流程；ctor/plan/dirty 三场景均检查旧 pass 清除且
  不运行命令。早期 bootstrap/refresh 无 recorder 时不错误封口，初始化前中断
  保留原中断和 blocked。该代码变化后需重新绑定最终完整门。

## 2026-10-16 续作：历史规划合并与过期描述修正

- 上轮属于 progress：实际锁修复、本地 raw capture、失败初始化旧 pass 清除及
  独立复核完成；阶段分支 `codex/local-diagnostics-2026-10-16` 保存源 `3816645`
  与仅两份生成文件的后续提交 `4bfbd58`。完整本地结果与恢复指针集中在
  `target/local-diagnostics-2026-10-16/final-checkpoint.json`，没有远端运行。
- 本轮问题是重复的历史阶段图/Meaning/evaluator/Gate 清单与过期状态会误导
  后续实现。非权威历史摘要不改变当前领域 schema、writer、RNG、hash、replay、
  迁移或 Gate 关闭；文档唯一来源和保留追溯属于软件/治理约束，未引入语言学
  先验或把创作偏好改成因果规则。
- 新上下文 `/root/document_consolidation_review` 逐节对照三主计划与 ADR，确认
  原优化记录的大段正文已有覆盖；指出两项精确要求不能静默丢失：每 R 阶段
  至少一次形成性研究/Gate 前预注册 benchmark，以及 R3–R7 仅范围级估算。
  两项已明确迁入 canonical 执行计划 §16.2/§21，旧文只链接，不降低完成要求。
- `PLAN_OPTIMIZATION_2026-07-16.md` 原 245 行收敛为历史理由与现行正文映射，
  保留 17 个章节标题、日期/联合复审来源、拆门理由、旧 seal/create 顺序纠正、
  后续 R3 基础试听范围和原全文 Git 源。文件不移动、不删除，新增 historical
  YAML 并移出 metadata exemption；不复制新计划、schema 或迁移算法。
- 台账与审计覆盖层将动态阶段状态合并到 STATUS/PDP/WORK_LOG；修正“正字法
  向量未起草”的矛盾，明确 22 个 mutable review vectors 与五项有限关系检查
  都不是已冻结 hostile pack、生产 parser 或 G-LANG 证据。Concepticon 研究切片
  与未绑定生产 adapter 区分；Linux 精确本地检查不冒充 Windows 终态证据。
  独立关闭状态仍未完成，所有相关 P0/P1 未标 Closed，旧远端条款不授权执行。
- 原历史文件可从所列 `9ff7e5e` 同路径恢复；17 个旧标题与新摘要的 heading
  链接逐项核对，相关 18 项文档/fixture 检查通过。最终内容复核和完整本地门
  绑定最终候选；原始作者材料、references 和运行日志继续只保留本地。
- 同 reviewer 终核未发现阻断问题，确认两项迁入要求完整、历史追溯/章节链接
  有效，且研究向量未被提升为生产能力或 Gate 证据。采纳其唯一可选建议，把
  sealed 任务隔离直接链接到 R0B-04 与验证矩阵，减少查找。全项目目标仍未完成。

## 2026-10-16 用户解除人工审批等待：AI 接受与 R1-01 首片

- 最新用户明确“跳过人工审核的阶段”“先用 AI 代替”，暂找不到专家时不再以此
  阻塞研发。该指令覆盖旧人类 owner/reviewer/capacity 及专家等待；执行协调为
  `/root`（AI），WIP=1。有效规则合并到 Agent Operating Model §3.1 与根 AGENTS，
  不再要求用户提供人名后才能写代码。旧 blocked 审计已被此次新授权取代。
- 新上下文架构、迁移/恢复、形式/历史 provenance 三个 AI 会话完整审阅平台
  ADR-011/012/013 与合同，均 accept，无技术阻断。先记录原始四文件 SHA 和可
  恢复 commit，再将设计接受标为 Accepted，并复查接受注释没有改变技术语义。
  人工身份没有伪造；未宣称专家认证、真实用户试用、目标 writer 或 Windows。
  具体会话、检查范围和 hash 集中在 `docs/evidence/AI_LOCAL_DEVELOPMENT_V1.json`。
- 旧 G0A v3/policy v2 的人类/远端条款不再作为统一开发禁令；它的历史 blocked
  结果保留，生成 STATUS 明确区分旧政策评估与当前 AI 开发授权，没有伪造 pass。
  原 test 把真实 ADR 永远 Proposed 当先验，已改为临时 Proposed 反例，仍验证
  旧 policy 拒绝未接受决定，不删除负例。Rust typed validation、版本、RNG、
  lease/CAS、历史前缀、迁移与软件门均继续强制；科学/产品证据仍按实际范围报告。
- 实现 `telysta-application`，私有持有现有 ProjectRuntime，仅公开四个会话方法；
  同时迁入 Blueprint 检查及三个旧回归，保持原 DTO/错误、raw JSON numeric token
  和 planned compiler 报告。Tauri 改依赖 application，不再直接依赖 storage；
  现有 Mutex 和九个命令保持，Demo 仍是技术 Spike。storage/core 项目代码完全
  不变，未增加项目格式、语言 writer、create/commit、RNG 或 replay 变化。
- 三个真实存储集成测试覆盖会话/重复打开/权威 bytes、缺项目不创建、失败 refresh
  保留会话；两个 compile-fail 禁止取出 runtime 或调用 commit；新增生产依赖方向
  检查。独立架构审阅实际通过 app 8、desktop 2、Node 9、Python boundary 2、fmt/
  app clippy；迁移审阅独立通过 app 8/storage 30，无阻断。native 依赖未配置的
  首次 desktop 探测失败后使用既有 PKG_CONFIG_PATH 重跑通过，没有联网安装。
- Cargo.lock 仅增加本地 crate 和改内部边，保留 lock v3，所有第三方版本不变。
  同步 CURRENT/TARGET/MIGRATION、三主计划、合同与索引；完整本地门绑定本轮
  最终字节，不移用旧运行。下一片为 R1-01A 的版本化身份/不可变请求与 ledger
  基础，再推进 Job、真正语言编译/说明和读音；设计接受不等于整个 R1/G1 已完成。

## 2026-10-16 R1-01A：不可混用的执行身份

- 上轮应用边界源 `1212084`、验证/备份 `a35f701` 已保存在阶段分支；本轮是
  progress，继续执行，不恢复已被用户解除的人类 owner/专家等待。
- 问题是后续 ledger/Job 必须在类型层区分项目、语义请求、确定性运行、调度及
  worker 尝试，避免一次重试改变语言历史身份。依据 Accepted ADR-011 §4 的
  等价强类型封装选项；身份隔离与冻结旧目录是硬工程约束，无语言学先验、
  机制有效性假说或审美偏好变化。
- 新 core `execution_identity` 提供五类私有字段 newtype，独立词汇版本
  `telysta-execution-id.v1`；构造/parse/FromStr/serde 直接共用现有 local-value
  validator。不是把新 kind 塞进 EntityId v1，也没有用字符串替换规避 typed ID。
  只有 Project/Run 支持从现有 EntityId 显式检查 kind 的转换，保留原 bytes。
- 没有新 writer、记录格式、随机流或历史迁移；现有 ProjectHistory、storage、
  Cargo.lock 和规划 fixture 字节与上轮完全一致。解析身份不证明对象存在、父子
  关系、不可变输入或来源正确；planning 记录和 format sentinel 仍不是生产锁。
- 新上下文 `/root/execution_identity_review` 按形式模型指南独立审阅并实跑
  8 项 ID 合同/兼容检查及 5 项 compile-fail，accept，无阻断 finding。覆盖全部
  1–96 长度、单字符范围、错误前缀/类型/字符、serde、旧 kind 拒绝新前缀及
  规划 ID 字节交叉检查；作者另跑 core all-target clippy 与 docs check 均通过。
  开始时混用 `--doc --test` 的命令被 cargo 拒绝，改用两个合法命令后通过。
- 身份合同合并进 ADR-011 §4，三主计划只同步当前队列；不新增一份规范文档。
  逐字节审阅指针合并在既有 AI 接受记录。完整本地门继续绑定最终候选源；
  下一片实现不可变 Operation/Run 输入及父子锁验证，再落实 append-only ledger
  和单发布点存储。当前不能展示真实生成、JobStore、读音或 G1 已完成。

## 2026-10-16 R1-01A：不可变操作输入与父子锁

- 上轮身份源 `ddda0af` / 验证备份 `ddd1346` 已保存；本轮继续取得实际进展，
  不等待被用户解除的人工/专家条件。问题是 candidate、重试与未来 staging
  必须绑定同一输入，不能覆盖 seed/参数/来源或以可重算 checksum 冒充父关系。
- 先把具体生产声明合同合并到 ADR-011 §14，两个独立新上下文 AI 分别从架构/
  确定性及 provenance/兼容角度接受，再实施。原 Proposed 输入可由 `da83411`
  恢复；规划 v1/spec sentinel 不重写，新 request v1/spec v2/run v2 明确拒绝
  隐式读取它们。全为硬工程约束，无经验先验、语言因果模型或审美要求变化。
- 新 core operation 模块冻结 OperationSpec 私有字段，分别摘要 request 与含
  OperationId/key 的 spec。完整基点、时间、组件版本、依赖内容锁、actor 与
  干预报告声明进入父摘要；各字段不丢入可删除缓存。规范化只处理封闭 typed
  字段，固定 ASCII keys 递归排序/数组原序/安全整数；新分域 profile 不改
  LanguageState 或 ProjectAuthorityHash，也不声称完整 JCS。
- Run 必须从显式父 spec 构造或 raw JSON 加载；全对象重建比对拒绝重算 self
  hash 后覆盖父 seed/参数/预算/path/identity。NoRng 明示，role/runKey 派生
  流根；批内检查 RunId 和 role/key 各自唯一，不假装持久化登记已经完成。
  u64 rootSeed 使用规范十进制字符串，预算 safe-domain 含零，不改 legacy RNG。
- 两例 synthetic/unavailable known-answer 由独立 Python 生成，独立 reviewer
  再重算六个摘要，Rust 直接验证规范 bytes/hash。10 项新 integration 包含
  hostile JSON、基点/时间/schema、父锁突变及显式旧格式拒绝；新增两个私有/
  无父 Deserialize compile-fail。架构 reviewer 实跑 10 integration、core 全部
  7 compile-fail、fmt/clippy，并用仓库外 preserve_order 程序拒绝 263 个逐对象
  duplicate/missing/unknown raw JSON 探针；provenance reviewer 独立实跑 10+2
  并重算 known answers。两位均 accept，无代码阻断。
- 采纳 P3：明确自身 schema 的支持检查与所引用 payload schema 的语法检查
  不同，并将 CURRENT 的可变未验证 Request 与不可变 Spec 分开描述。没有
  resolver/命令支持目录、OperationContext、实际批准、writer 或旧历史迁移；
  输入声明通过不产生执行资格。同步说明和逐字节范围保存在既有 AI 记录，
  不增加第二份规范；最终完整本地门绑定干净候选，不移用上轮结果。
- 下一纵切是 ledger 的声明/登记/幂等冲突与可验证追加，再接 ADR-012 单发布点
  和恢复；Job、真实语言生成/历史、说明书与读音仍在完整项目目标中。

## 2026-10-17 交付计划重审：从平台优先转向语言纵切

- 用户指出长时间打转，要求重新研判目标和计划。本轮核对实际 Rust/application/
  Blueprint 能力及当前队列，确认平台/输入基础存在，但生成、造句、typed 音变、
  手册与音频尚无产品闭环。没有把此前测试增长算成语言功能完成。
- 修订前 PDP 同时保留 AI 授权/WIP=1 与旧人工/远端/WIP=2 队列，且内存语言也
  被完整 G1 平台阻断。将整份旧 WBS 归档，当前 PDP 从 914 行压缩到 258 行，
  ROADMAP 从 364 行到 52 行，能力地图去除重复阶段图与基线执行细节。
- 当前唯一顺序改为 D1 真正 Rust 词句/分析/说明/Tauri 预览 → D2 typed 结构变换
  与内存重放 → D3 正式保存/重开 → D4 本地基本读音 → D5 有限 1.0。完整社群
  传播、实验调度、复杂文学和可选 LLM 后置；长期目标与研究限制仍保留。
- D1 固定可组合的及物/不及物、施受角色、否定和范式任务，要求新组合、禁止读法
  和分析同源的手册，不是手工候选。D1–D2 不写正式项目，不接受为 v3；D3 必须
  显式收口必要 ADR，沿用事务/lease/CAS/迁移/故障验证。D3 之前不扩第二 profile
  或更多独立预览，避免永久原型。下一片是 Rust 内核，不再优先继续 ledger。
- 上轮 ADR-011 §15/账本 fixture 保留 Proposed，未新增实现；上轮两个 reviewer
  额度错误不计接受。本轮独立新上下文 `/root/delivery_plan_review` 按历时/作者
  使用指南完成只读评审与修订稿复查，认为无阻断 D1 的 finding。未运行代码/
  音频/UI、未接受领域 ADR 或 Gate，也没有伪造用户研究。评审覆盖和结论限于计划。
  复查 PDP SHA256 `e4a8abef57dea66f8881513b53a0d7f35b4d3156ad2e8c3df724990ab0197f25`；
  ROADMAP `7e4361f1678f786239bb4c354caea25a92b0cb5ac4907cfb4544b8a6c8290737`。
- 同步 AGENTS、Agent 模型、权威规则、架构范围和索引。STATUS 由现有 evidence
  重新渲染，将旧 nextDecision 标为历史，指向当前队列；未改变 evidence JSON
  或 Gate 结果。相关回归防止旧政策要求再次显示为当前下一步。
- 实际检查：docs_check 通过；hermetic runner 执行 gate_evidence_generator 与
  docs_check 两组 77 项，全部通过；涉及 Python 文件 ruff 和 git diff --check
  通过。本轮未改 Rust 产品代码，未重新执行 Rust 全量门，不宣称有新增语言功能。
- 下一断点：按 PDP §22 实现 D1 内存生成/重分析/说明，针对换角色仍旧答案、丢失
  否定/数、万能分析器和说明分叉进行反例评审。无需重开全项目规划或等待人工。

## 2026-10-25 文档整理收口（承接 2026-10-17）

- 按用户授权实际删除六个重复/过时文件，docs 共 65 → 59 个文件；三个研究报告
  移入 research/ 并修正相对链接，未删研究正文。文档净减少约 2,600 行。
  日常入口统一到 README 的产品计划、当前架构、开发指南与工作记录。
- 合并去向：ROADMAP 与 PLAN_OPTIMIZATION 的有效目标/顺序归入产品计划；
  RUST_DESKTOP_SPIKE 的 demo 命令/双槽恢复归入 apps/desktop/README；
  development 的有效研究问题归入能力地图 §12.1，旧 Python/sidecar 路线不沿用；
  DOCUMENT_POLICY 的维护/证据/元数据规则归入 AUTHORITY_ORDER §4；重复复制的
  archive/PRODUCT_PLAN_2026-10-16.md 删除，旧 WBS 从 Git e32601f 的原计划路径恢复。
- 完整删前副本在 target/docs-consolidation-2026-10-17/before/，含未提交的精简稿；
  source Git 与恢复命令见 AUTHORITY_ORDER。未删除领域合同、ADR、版本 schema、
  测试 fixture、用户 references 或 legacy 模块。四处 Python 修改仅更新旧文来源
  注释；反向替换后与 HEAD 原文件完全一致，算法不变。
- 用户强调基础设施仍须完善：产品计划新增质量标准与 §7.1 产品能力对应表。
  可靠保存/恢复、确定性、分析与导出一致性、响应性和发行是必要产品能力，按
  首次实际使用建设；不为赶演示省略安全，也不先建设所有通用平台。
- 修正 README/迁移矩阵元数据、阅读序列、机器索引和已接受 ADR-011 的旧状态
  描述；保留实际未知能力。桌面说明按当前 application 边界修正，不再声称直连
  storage；研究报告只是证据，不再发出当前队列。
- 首次全量 Python 检查有 11 项失败：旧 Gate dirty 输入记录失效，研究 manifest
  仍锁定上轮修改前的 generate_gate_evidence.py。仅更新该可修改研究输入锁，并
  用默认生成器刷新本地输入记录/STATUS；继续 blocked，未运行 --verify、未新增
  软件通过声明。旧记录保留在删前副本，首次失败日志保留，不用跳过测试来通过。
- 重跑 scripts/check.py：compile、ruff、docs 与 hermetic pytest 全部通过，
  743 passed / 8 strict xfailed，实际执行 751 项。日志位于上述 target 目录的
  final-check-2026-10-25-rerun.log；Rust 产品代码未改，本轮不重跑 Rust 全量门。
- 下一产品切片仍为 D1 Rust 内存生成/分析/说明，随后用同一内核接 Tauri；
  不再次启动文档重规划循环，不宣称此次整理已经新增语言功能。
- 独立只读复核 `/root/docs_cleanup_final_review` 认为本轮可交付，无阻断；独立
  执行 docs_check 通过，核对全量测试日志。已完整阅读当前主入口/产品计划/治理/
  desktop 说明，对旧 development 按章节及相关研究需求抽查；未接受任何领域 ADR。
  README SHA256 `ed1217439d07678799b6a5699332e51d778cb3a82677b46b8b1b45a060afc388`；
  PDP `9dd4b5f787370531de32c59b910ab80b1e680247c4d3ba8e6026b32965c83f9f`；
  docs_check `253bf98f9836d8284532c72ab8b72df7cfec8e5738ffb87d62c15e7af3c966fd`。
  reviewer 确认 schema/policy/历史 AI 记录与整理前字节一致；无 fixture 前快照，
  对 fixtures 仅核对整理脚本未操作，不声称独立证明其前后字节相同。
  记录写完后默认生成器再次同步 dirty 指纹；保持 blocked、零新增验证通过记录。

## 2026-11-03 D1：真正的 Rust 词句与桌面语言预览

- 用户任务：从 seed 得到可组合的词/句，换主宾、数、时态和否定，分析实际输入文本，
  导出与当前分析同源的语言说明。本轮接续上次未收口的 core 预览，补齐 application
  与 Tauri/UI；没有新增正式项目 writer、迁移、历史或隐式 LanguageState v3。
- core::preview 固定 16 名词/4 谓词，typed CV 音系与 CVCV 词根；复用 RngTree v1
  的 preview.agglutinative_v1.lexicon，固定顺序无放回洗牌。seed42 独立 Python
  hashlib/struct 向量锁定根分配；0/42/u64::MAX 两个独立进程 JSON 逐字节一致。
- S (O) (NEG) V、-mi 复数、-ta 过去、nu 否定、SG/PRS 零实现均是明确创作选择。
  分析器只接收表面文本与生成词典；不读取目标答案，拒绝配价/有生限制/非法词形。
  Meaning 仅是有限词项命题，无指称/定指/量化。音段、词项身份、有序词素贡献与
  展示拼写分开；说明中的词典、范式、例句由同一对象导出。Leipzig 仅用于注释记法，
  不作为自然度或历时真实性证据。
- application 新增 stateless preview_language：版本化 raw JSON、规范 u64 字符串、
  严格未知/重复字段与枚举检查、8192 字节请求上限、256 字节分析上限。领域验证后
  返回分析与手册；单独分析失败保留合法生成句。Tauri 使用 blocking worker，不持有
  项目会话或存储。只给输入 Meaning 增加 Deserialize，生成语言/分析不开放加载。
- Rosé Pine 客户端展示选择器、换主宾、形态/意义、词典、实际文本分析和 Markdown
  下载。所有生成、词缀与解析计算在 Rust；JS 只投影报告。输入修订号丢弃迟到响应，
  编辑失效结果与导出；修复独立审阅指出的旧分析提示/详细记录残留。
- 独立只读 reviewer /root/d1_client_review：无可复现 blocker；实际运行 core 7、
  application 3、JS 新增 4 项测试及三个 seed 的跨进程比较。评审字节见本轮 target
  的 reviewed-source-sha256.json；主要 app preview SHA256
  22d3a6d5c2842d4d3c31454c2a8a9922947afc6a029caacce21d89f6f1495635，
  UI preview.js c02cdf146c8aff270b29d247ea0c86b32762e340a30067bce3f92083a651f080。
  未接受领域 ADR/Gate，未声称人类用户、自然度、原生下载或跨平台验证。
- 完整本地 Rust 1.88.0：fmt check、workspace test（126 项含 doc tests）、Clippy
  all-targets -D warnings、desktop locked build 均通过。JS 两个测试文件实际 13 项
  通过。Python check：compile/ruff/docs 通过，744 passed、8 既有 strict xfailed，
  hermetic runner 实际执行 752 项；未新增 skip 或弱化现有缺陷断言。
- Chromium 离线加载实际 shipped 页面，以 stdio 接真实 Rust application 用例，
  验证生成、主宾/数/否定/时态、文本重分析、下载文件内容、旧结果失效和 390px 布局；
  已查看桌面/窄屏截图。不是原生 Tauri IPC/WebKit 验证；Blob 下载仍需目标平台实机
  核验。当前导出例句只包含当前生成句及成功解析句，尚非完整教学例句集。
- 日志与 CLI 手册：target/language-preview-2026-11-03/；页面截图与实际下载手册：
  target/language-preview-browser/。首次浏览器被沙箱阻止，获准本机启动后通过；
  默认 evidence 生成也因 .git 锁只读失败，获准后刷新。初次 Python check 因 STATUS
  尚未生成失败，修复生成状态后全量重跑通过，保留初次失败日志。
- 用户已撤销并删除旧 AGENTS.md；未恢复该文件。docs checker 在其缺失时不强制
  阅读顺序，存在时仍校验；新增回归。修正开发指南断链与当前治理说明。
- 下一断点：D2 在同一语言上实现一条带 typed 环境/效果/来源的音变和内存重放，
  检查词项身份、合流歧义、前后句子与说明一致；随后进入 D3 正式保存/重开。
  不扩大第二 profile、不先扩通用平台；原生预览和下载核验仍作为实际待验证项。

## 2026-11-03 D2：有序音变、词素追踪、歧义与重放

- 用户任务：对同一份语言选择规则顺序，看到词/句的祖语、当前拼写、当前读音、
  每步命中和同源说明。核心加入不可变 typed SoundRule 与 evolve；没有正式写入、
  迁移、v3、社群机制或另一个生产状态权威。新增规则不使用 RNG，也不扰动祖语流。
- 内置 V_V 清塞音浊化、词末前高元音删除、s→t 合流；schema/ID/target/左右环境/
  effect/creativePreference 来源齐全。每阶段按输入快照同时匹配，仅词内、可跨
  词素边界。完整有限范式预验，每阶段必须保留元音；失败不改变原语言。
- 同时保留词项、零实现和音段的祖语词素/位置；词素完全删空仍保留贡献。保守拼写
  从祖语投影，当前读音独立计算。规则顺序和拼写模式进入 history v1 摘要；后继
  utterance v2。v1 祖语三 seed 的 JSON/手册六份与 reviewer 删前快照字节一致，
  原 Valency/Animate 错误原因也保留。预览 report 不作为正式状态导入。
- 分析器检查实际词形的候选和句法/领域限制；存在第二个有效 Meaning 即报告
  ambiguous_surface，不任选首词、不用目标答案。seed14 Hunter/Dog 合流真实
  歧义；seed42 See/House 跨类别同形由句法正确消歧。语法仍继承祖语，未模拟
  形态重分析、真实年份、梯度语音、接触或社会传播。
- application request/report v2 接收闭集规则 ID、明确 spellingMode，最多八步；
  v1 拒绝夹带新字段。报告包含祖语句、实际重新生成的重放比较、逐词逐步 trace。
  UI 提供三步及保守拼写，旧输入失效规则覆盖历史结果/导出。手册补当前音段、
  后继闭音节/拼写边界、词条对照和逐音段来源，不再错误声称后继仅 CV。
- 独立 reviewer /root/d2_review 早期指出 /nu/ 会被“全部高元音删除”破坏，设计
  收窄为词末前高元音。另修正后继手册误述、祖语领域错误兼容及弱跨词边界测试。
  reviewer 核心 12 项和 JS 14 项通过；外部 probe 验证全词素删除、同时匹配、
  多次删除后的 source_offset、nu+puma 不跨词浊化、保守拼写和8/9规则界限，
  另以实际 Rust 报告检验规则选择中途修改造成的迟到响应与歧义文案。
- 实际审阅字节清单位于 target/d2-sound-history-2026-11-03/reviewed-source-sha256.json。
  history.rs SHA256 38c8c6bb78af3329517fdba41b26adce9620fcbb87fec17a23f6ba662ad2a8be；
  application preview.rs 0cfcf23f88a1d9fae1e281c0b10d9c1c07247f9944e694c289687ef11efa67c6；
  独立 probe a6d5f73a8de9c54423774fa9934ab1447b278deb9d3f51821eb26eeae0a66f15，
  已从 /tmp 复制到本轮 target 保存。没有把作者自检当成独立接受或人类专家证据。
- 完整本地 Rust1.88：fmt check、workspace tests 134 项（含 doc tests）、Clippy
  all-targets -D warnings、desktop locked build 通过。首次 Clippy 因 matches 风格
  失败，修正后重跑通过，保留初次日志。JS14 项通过；Python compile/ruff/docs与
  hermetic 全量 744 passed、8 既有 strict xfailed，752 实际执行，无新 skip。
- Chromium 离线页面以真实 Rust stdio 验证变化链、拼写/读音分离、分析、重放、
  导出字节、编辑失效及窄屏；已查看实际截图。未验证原生 Tauri IPC/WebKit 下载或
  实际作者体验，不对其作通过声明。本轮原始日志、request/report 和说明保留在
  上述 target；页面截图与下载在 target/language-preview-browser/。
- 分工资料审读 /root/reference_digest：短文全文、普通语言学教材23个相关完整PDF页、
  REON 教程1–7完整视觉核验（余页只浏览）；页码/hash/方法在
  target/reference-digest-2026-11-03/。摘要与分类归入现有能力地图 §12.2，不新增
  docs 文档。区分共时与历时、形态与词源、意译与IGT、作者设定与实证，以及未确认
  读音；材料争议保留，不从第三方教程生成运行时词库或复制字体。
- 另核对 IPA 官方说明和 Broś 等2021 Gran Canaria 弱化研究相关部分；观察特定
  方言的梯度与对立保持不能支持通用离散浊化定律。D2 为作者选择，未载入/拟合该
  研究的数据。2025 JCL 页及另一 DOI 正文不可访问，未冒称完成其全文审读。
- 下一片 D3：收口有限语言的正式模型与必要 ADR，明确当前状态、规则作用 revision、
  版本绑定和旧格式边界；实现创建→保存→重开→重放/重导出→继续变化。复用当前
  内核与可靠存储机制，不先扩新 profile、词库、Job/研究平台，不重启全项目规划。

## 2026-11-03 D3：有限正式档案、重开与继续创作

- 实际任务：同一内核创建祖语档案→留存原文/意义请求→追加音变→关闭重开→
  语言词句/样例来源/说明一致→继续保存拼写策略。采用 ADR-015 有界生产模型；
  已由独立架构、语言学 AI 接受，不再等待人类专家或完整通用 v3/Job 平台。
- core 共享 fallible/budgeted 洗牌，根流4096 raw draws，拒绝耗尽与wrap；祖语成功
  字节保持。物化证明覆盖完整41词形、typed音段定义/词素/trace与有限构式见证。
  reviewer 找到中间 B/D/G 只出现在历史trace而未进proof特征定义的反例，修复为
  锁全部12种typed定义。证明仍不是全部Meaning空间、自然度或真实历史有效性证明。
- finite 聚合只由root/后继事务与严格对象loader构造，逐修订重放、验证完整历史与
  ledger前缀，独立state/head/object/authority类型与依赖锁。独立审阅实际复现并
  修复requesthash误含生成op/run IDs、SourceBinding unitvariant吞未知字段、公共
  Deserialize缺失nullable补None的旁路；当前public项目Deserialize已移除。
- 样例MeaningRequest与原文SurfaceText分开；来源语言/head/profile/deps与旧结果
  不改写，当前生成或原文独立分析另算。纯样例保存不变语言head/state。样例不是
  canon，annotation不能消歧。可读source/current句子仍由对应真实内核计算，并与
  原证据比较，不让JS拼音段。手册换正式来源头、附身份与hash并安全围住作者原文。
- storage使用project.json唯一发布点和raw SHA检查的不可变objects；固定共享lease、
  写前CAS、幂等账本与显式pre/post/phase恢复。首创用synced inode原子no-replace；
  后继替换限遵守lease的writer。绝不remove-primary后重试或用legacy备份猜补。
  oldkey先lookup再CAS，返回原receipt与当前项目，不能倒退head或重复音变。
- reviewer发现并关闭超限恢复记录可写不可读、迟到foreign primary会被首创覆盖、
  已确认提交后清理失败被误报unknown三项。所有read限在准备前检查最长phase；
  已sync并重读验证post后清理失败返回committed+cleanupWarning。missing/foreign/
  corrupt primary与图无法确认时保留恢复材料，不盲猜首次创建未发布。
- 实跑storage48项，其中finite15项；含12发布/清理边界×首创/后继的24次真正子
  进程退出、4清理错误点、跨进程lease、过期CAS、旧key重试、raw对象篡改、链接、
  foreign/missing/corrupt恢复与跨格式admission。独立Python重算实际manifest
  authority与Rust一致。范围限本机Linux进程崩溃，不宣称其他平台、掉电或网络盘。
- application raw JSON封闭协议和Tauri blockingworker已接入；submit/recover与
  只读query分开，已知提交后派生错误仍保留receipt。Rosé Pine档案面板支持创建、
  打开、追加、拼写与样例；完整未确认请求先本机持久、原key重试。独立审阅还发现
  unknown后重试普通拒绝不能抹掉不确定性、多窗口不能共用覆盖一个pending key，
  已加sticky uncertainty与每intent独立key，只删自己的记录并逐项恢复。
- 真实Chromium页面调用Rust stdio，不是假fixture：创建→留存telysta/weiser原拼写
  与未定含义→合法祖语原文及Meaning→i删除→旧原文gap/当前生成→关闭重开→
  手册字节相同→保守拼写。截图已实际查看，390px无横向溢出；修复hidden被grid
  覆盖及纯JSON难读问题。没有把助手代录算人类作者研究，也未验证原生IPC/WebKit。
- 当前Rust workspace180项（含doc tests）、fmt、clippy all-targets -Dwarnings通过；
  桌面本地locked build通过。JS21项通过，保留原preview Chromium任务也通过。
  Python compile/ruff/docs与hermetic全量744 passed、8既有strict xfailed，752项实际执行，
  无新增skip。最终应用边界独立AI复核21JS+7app及4项额外VM反例通过。日志在
  target/d3-finite-project-2026-11-03/；实际浏览器项目、calls、下载和截图在
  target/finite-project-browser/。独立接受与逐字节范围记录在既有AI evidence，
  没有改旧G0A为passed。新增实质ADR，不新增平行计划/日报文档。
- 下一断点（2026-11-04）：D3本地工程闭环完成，原生IPC/目标平台体验仍待核验；
  进入D4。先锁来自保存
  修订的typed pronunciation plan，明确/b d g/及所有受支持词形，再研究与验证本地
  离线渲染/试听/WAV；不能用宿主TTS猜拼写或让音频反写语言真值。


## 2026-11-04 优先级调整：语言发音保留，音频生产后置

- 用户明确：音频生产可以延后，语言本身的发音不能跳过。当前队列已改为 D5
  主体功能，音系/音变/完整词句读音与说明随新增能力一起交付；不再以合成音质、
  试听设备或 WAV 交付阻挡语言类型、词汇/语法、分支和 canon。
- 已完成的基础音频试验保留，停止继续声学/播放器迭代：私有 plan 消费真实
  typed utterance，12分支，24kHz PCM16；3core+4app+24JS，完整Rust187项、fmt/
  clippy与桌面build通过；真实Rust浏览器软件播放/WAV/陈旧失效通过。语音学与
  架构独立AI限定接受。默认ALSA设备打开失败，没有物理耳听或辨音率证据；原生
  客户端启动并截图核验，未完成原生IPC任务。这些不冒充主体产品已完成。
- 下一实际任务：D5-A 第二种结构方案。共享词汇、typed 音段/词素/Meaning及历史
  内核，提供 SVO 分析型表达，与已有 SOV 黏着型作真实对照；版本化 profile、旧
  字节兼容和正式保存边界先做有界独立AI审阅，不重开完整平台或人力门。

- D5-A 有界设计已由两路独立AI接受并写入现有ADR015 §10，未增加平行规划文档。
  已冻结旧profile三seed×祖语/有序音变的JSON/说明/物化证明6组字节摘要，新增
  闭集ProfileId及版本算法/RNG/证明锁描述；新profile尚未宣称可生成或正式保存。

## 2026-11-04 D5-A：第二结构方案与正式创作闭环

- 实际交付 `telysta-isolating-svo.v1`：NP(S) [ta:PST] [nu:NEG] V [NP(O)]，
  NP 为 N [mu:PL]。复数与过去时是独立 word；SG/PRS 零贡献只在相应根词，
  没有重复数/时态或空 word。使用同一有限 Meaning、typed 音段与音变内核，
  独立版本 RNG path 和生成词根。它是创作方案，不宣称语言普遍性或自然度。
- 分析器从实际2–7词、候选词形和句架重建意义，不读取目标答案；4224个合法
  Meaning 的祖语往返全通过。词序、附着/重复/倒序粒子、配价和角色反例通过。
  词末 i 删除在独立 mu 前仍发生，ta 不被前词元音跨词浊化；保守拼写与当前
  读音分开，范式说明新增当前读音列。音频生成继续后置，未迭代 DSP 或设备链。
- 新 v2 materialization/state proof 覆盖41个实际 word 范式槽、96个构式见证；
  root/依赖/重放语言/proof 的 profile/version 逐修订验证。样例来源取实际
  source profile；当前分析另算。旧profile仍用原v1、原RNG路径与算法锁。
  application v3明确选择闭集profile，旧v1/v2不接受夹带profile；共享有限 writer
  未另开保存路径。打开档案后按真实root恢复并锁方案，后继不能切换。
- 独立语言学AI `/root/d5a_linguistic_delivery` 与架构AI
  `/root/d5a_persistence_delivery` 未复现缺陷。前者另用三种状态的4224合法意义
  surface集合、每种1388非法变体及全部音段合流/粒子失去元音反例检查；后者另用
  混搭图、错版proof/依赖、sourceProfile伪造、v3封闭协议与联动UI反例检查。
  disabled selector被程序性篡改也不能改变保存项目的查询/后继语义。Clippy指出
  一处布尔表达式可简化，已等价改写并由语言学AI增量核对，未重开全项目审批。
- 旧方案三seed×祖语/有序音变六组report/manual/materialization字节摘要全匹配。
  另打开三个真实开发前档案，完整load/replay通过，49个现有文件字节未变；架构
  reviewer独立复验同档案。范围不是所有seed/旧版本兼容，不把fixture扩大为
  全部历史Run或所有存档的原始字节证明。
- 真实Rust stdio驱动当前Chromium页面：两种方案创建、原文/Meaning样例保存、
  音变、保守拼写/实际读音、关闭重开、字节相同的说明导出，以及恢复旧方案。
  已查看SVO实际截图，390px无横向溢出。音频检查改为显式`--with-audio`可选，
  本次主体任务未运行音频。原有纯预览浏览器任务也通过；不宣称原生IPC/WebKit、
  目标平台发行或真实作者体验已验收。
- 最终本地Rust workspace195项、fmt、clippy all-targets `-D warnings`、桌面locked
  build通过。storage48项内含两个profile×首创/追加×12边界的48次真实进程退出，
  不推导掉电/网络盘/其他系统保证。桌面JS26项通过；Python compile/ruff/docs及
  hermetic全量744 passed、8既有strict xfailed，752项实际执行，无新增skip。
  原始日志在`target/d5-profile-contrast/`，两方案页面任务/存档/下载与截图在
  `target/finite-project-browser/`；精确审阅范围/hash记入既有AI evidence。
- 下一断点 D5-B：从明确保存修订分出独立后继并追踪共同祖先；先收口分支身份、
  来源快照/规则继承和独立继续编辑的合同，再做共享Rust实现与客户端对照。
  不复制另一个随机祖语当分支，不将新结构profile误当历史分支。之后继续canon
  显式确认/修改影响、命名/短场景与本地发行。项目总目标仍未完成。

## 2026-11-04 D5-B：分支合同、兼容基线与测试候选

- 在现有ADR-015 §11提出命名分支：同LanguageId谱系、独立BranchId，来源精确
  head与branch，分别继续音变/拼写，按真实parent求最近共同祖先。显式提升
  history/ledger/manifest/authority版本，不改旧修订/ledger项，不生成另一套随机
  祖语。对照Git官方glossary/fsck的工程概念，语言学演化仍是明确作者规则链。
- 两路独立AI设计任务已提交，但没有有效审阅结论：语言学任务明确返回模型
  usage limit，架构任务当前无可取回verdict/存活handle。没有声称已接受、没有
  打开分支writer或把提案改为Accepted；当前提案SHA与恢复链记在既有AI evidence。
  先继续可独立进行的兼容基线与纯模型候选；不反复启动额度失败会话冒充进度。
- 在改动分支生产路径前，由已有accepted API捕获两profile×三seed×root/样例/
  音变/拼写的24个保存状态，锁五类原始对象hash、requesthash、historyhead与
  statehash。仓库外捕获程序先用独立解析，再用仓库Cargo.lock复跑，输出完全
  一致；frozen fixture之后不在测试中再生成。新测试实际加载这些固定请求，
  逐步保存/重放并比较全部摘要，旧正式档案五类字节回归通过。
- `finite/branches.rs`仅以`cfg(test)`编译：候选实现不可变来源、分叉、选择、
  只推进目标分支、祖先链/LCA、闭集ID/上限与失败不变性。7个测试实际通过；
  含两profile真实保存修订的反例：从旧head追加词末i删除，与误从最近浊化状态
  继续会得到不同读音。还拒绝把分支自己的fork之前时期冒称由该支拥有，旧时期
  应选实际祖支。没有新运行时schema/API或公开保存分支能力。
- 精确Rust1.88.0的core全部126项测试、fmt与core clippy all-targets `-D warnings`
  已实际通过；本轮未重跑未改动的storage退出矩阵、Tauri/页面、DSP或全Python。
  文档检查及相关78项hermetic Python测试通过；历史G0A继续blocked，不签新通过。
  新结果和原始捕获程序/锁定输出在`target/d5-branches/`；不把上轮完整workspace
  的195项说成新测试加入后的全量结果。
- 下一断点：恢复独立新上下文AI，对当前§11提案和测试候选审阅并处理具体反例；
  再将同一候选接入正式全图重放/ledger、显式v2发布恢复和客户端。须验证各支
  保存重开/同义词句读音/来源样例、同head不同支的CAS/原key重试及全部升级/恢复
  故障边界。音频仍后置，主产品目标和原生IPC/平台/作者验收均未宣称完成。

## 2026-11-04 D5-B1：正式分支、全图重放与客户端闭环

- 新上下文独立AI恢复可用；`/root/d5b_architecture_retry` 与
  `/root/d5b_linguistic_retry` 实际读取当前提案sha920f487e…并接受有界设计。
  旧额度失败仍保留为无结论记录，不能冒充本次接受。ADR §11仅注记设计接受，
  三方词句对照尚未交付，implementation仍in progress。
- 正式core接入BranchId、不可变source/forkHead、独立head和当前branch。fork准确
  旧修订，不生成祖语或伪造语言修订；语言后继从active head执行，全局sequence
  不冒充年代。主/后继各自音变与拼写，来源样例和词项谱系不改，LCA沿真实parent求。
- loader改为按ledger typed requests调用同一private候选构造器，从零重建全部
  语言节点、分支、样例和receipt，逐entry/最终五文档全等；不信缓存、不只重放
  当前路径。旧用例发现重构遗漏了删除后样例ID预留，已恢复基于全ledger的保留，
  原反例和全量复跑通过。public项目仍不能Deserialize构造。
- 幂等key跨schema全项目唯一；旧准确retry先lookup返回原receipt和当前项目。
  新v2写显式expectedBranch并保留authority/head，branched后拒新v1；同head切支
  仍改authority。显式history/ledger/manifest/authority v2提升，旧项/head不改，
  loader交叉检查版本、拒伪降级。原单发布点/lease/CAS/no-replace/恢复原语保留。
- application branched response.v2附branchContext；只读查询与手册仍从实际Rust
  状态投影。手册列来源、head及LCA，作者显示名安全fence；独立审阅P3指出分支
  目录后样例误嵌套章节，已将Workspace标题移回样例前并独立复核。真实旧v1档案
  在排版修复前后formal manual SHA相同，24状态原五对象/请求/head/state基线保持。
- Rosé Pine客户端现可选择当前支的有效旧修订创建分支、切换、继续保存；写请求
  明确Rust activeBranch，目标下拉不替代它。历史与拼写仅取currentPath，区分共享
  祖史/本支新增、当前路径/全项目数量。完整pending先落本机，unknown/reopen仍
  原key重试；投影或JS渲染失败不盲重发已确认写。
- 独立架构AI接受core/storage以及后续app/UI代码候选，无未关闭finding；语言学
  AI验证两profile真实旧来源继承、不同规则/拼写、Meaning分析、typed读音、词项
  ID与样例来源/当前分析。外部反例覆盖同head CAS、branch伪造、跨schema key、
  旧重试、inactive节点/receipt/版本篡改、v1→v2恢复和延迟/跨窗口UI。hash/范围
  记在既有AI evidence，不推导Gate或真实社群演化通过。
- 实际Rust workspace210项通过；最终排版修复后定向app9项再次通过，fmt、
  workspace clippy all-targets `-D warnings`、桌面locked build再次通过。storage50项
  包含旧48次首创/追加退出，以及两个profile×fork升级/branch追加/选择×12边界
  的72次新真实进程退出；当前只保证已测Linux本地范围，不推导掉电或网络盘。
  桌面JS28项通过；Python compile/ruff/docs及hermetic全量744 passed、8既有strict
  xfailed，752实际执行，无新增skip。日志在`target/d5-branches/`。
- 真实Rust stdio驱动页面两profile：旧祖语fork→独立浊化/保守书写→切回原支
  原head不变→切回后继→关开仍同branch/head/读音/样例→说明含来源/LCA。桌面及
  390px截图已实际查看，无横向溢出。首次断言失败定位为closed details的innerText
  为空，textContent本身正确；测试改为先展开再核对，未把它误报为数据缺陷。
  音频生产未迭代；原生IPC/下载、发行平台和真实作者任务仍单列未验证。
- 下一片D5-B2：只读三方对照同一Meaning在选中支、另一支与LCA的词句/实际读音，
  逐词项及规则对应，并导出同版证据。现有手册是来源目录，不冒称并排对照完成。
  随后继续D5-C canon显式确认/修改影响、命名/短场景与本地发行，总目标保持未完成。


## 2026-11-04 / D5-B2：已保存语言的三方词句、读音与规则对照

- 以产品可用任务收口：打开档案，选择比较支，用同一Meaning查看当前支、比较支、
  实际最近共同祖先，导出同一证据。音频生产继续后置；本片保留并检验词句实际
  读音、typed音段、完整词形/词界、音变和保守拼写之间的对应。
- application新增只读envelope v2 compareBranches与response v3 comparison；一次
  load后匹配expectedAuthority，沿真实parent链取LCA与各支状态。全规则含重复/
  无命中步骤，修订路径保留SetSpelling，不根据全局sequence/seed猜历史。
  原open/submit/recover仍用v1envelope；核心保存格式、writer与pending机制未改。
- 同源词项按LanguageId/profile/Lexeme对应，20行词根显示拼写、实际phones和typed
  WordAnalysis；句中词形另外保留完整语法贡献及重复出现。表面读法独立分析，
  seed14合流Hunter/Dog同形仍分身份、明确ambiguous_surface；不借目标意义消歧。
- Rosé Pine并排卡片/移动端顺序卡片已接入，输入/比较支/关闭重开会失效导出，
  迟到成功或失败不恢复旧报告。对照本身不切支、不更改样例或未确认写请求。
  Markdown绑定项目/语言/authority/两BranchId及三view head/state，安全fence显示名。
- 独立边界AI发现P2：原导出在独立读法gap时缺生成句typed analysis，已每view补齐；
  外部反例解析fenced JSON逐一核对全部生成证据和规则后关闭。新增测试最初用
  pretty字符串对比Value与struct，因字段顺序不同失败，已改解析JSON比较并复验。
  两位fresh-context专业AI的源SHA、探针与范围记入既有AI evidence；不推导专家/
  自然度、native IPC或真实作者研究通过。
- 真实Rust stdio驱动页面在两profile验证保存分支→共同祖先→词句/读音对照→
  相同Markdown导出→输入/比较支失效；manifest字节与active branch不变。390px
  与桌面截图实际查看，无页面横向溢出；表格有自己的水平滚动。后续最终验证
  结果与日志见本节收尾。原生下载/IPC/平台发行与真实作者任务仍未验证。
- 下一断点D5-C1：作者材料显式确认。保留telysta/weiser原拼写、含义未定；
  区分来源、确认决定与程序派生，禁止凭拼写猜语义或读音。必要兼容合同复核后
  实现本地确认/重开，再接修改影响预览、命名/短场景和发行。唯一队列仍为PDP §22。

- 最终本地验证：Rust workspace **213 passed**（含application12、storage50及原有
  120次真实退出矩阵）；旧24状态对象和旧profile六组字节基线保持。fmt、workspace
  all-targets clippy `-D warnings`、desktop locked build均通过。桌面JS **33 passed**。
  Python compile/ruff/docs及hermetic全量 **744 passed +8既有strict xfailed**，752项
  实际执行，无新增skip。收尾只改记录与ADR实现注记后刷新生成证据并重验文档。
  原始日志在`target/d5-branch-comparison/`。首次全workspace/clippy遗漏本机native
  pkg-config路径而失败，按本机已有依赖设置PKG_CONFIG_PATH后上述完整命令重跑通过。
- ADR-015 §11仅从implementation in progress注记为locally implemented；前一接受
  hash与反向注记恢复链保留。没有借本片只读报告升级保存格式或旧Gate结论。
