---
document_type: runbook
decision_status: not-applicable
implementation_status: in-progress
normative_scope: current
last_verified: 2026-11-28
---

# 执行记录与恢复入口

本文只记录实际执行、验证和下一断点；工作包与启动门仍由
[执行计划](./PRODUCT_DEVELOPMENT_PLAN.md)决定，Gate 状态只读
[证据](./G0A_GATE_EVIDENCE_2026-07-17.json)。不得把本记录当成评审批准。

## 2026-11-28 创作向导与是非问句预览

- 首屏提供开始创作、最近档案与打开已有档案。生成向导依次显示设计语言、写下第一句
  和查看结果，支持返回编辑及重新开始。最近路径来自实际成功打开或保存的档案。
  根据作者反馈，移除了首页的全量面板入口。结果和档案通过顶部选页切换，每次只显示
  当前页面。分支与音变归入「演化」，创作样例独立成页。界面保留填写内容并提供明确
  返回操作。[GOV.UK 表单页面](https://design-system.service.gov.uk/patterns/question-pages/)
- 独立 Rust 预览 v5 为两种句式增加句末 `ma`，以独立语法词实现是非疑问。生成和独立
  分析共享实际词形，保留命题时态、否定、词界和音变轨迹。导出包含问句及对应陈述。
  现有项目命令与存储范围保持原样，正式保存场景仍采用旧陈述关系。
- 验证覆盖 Rust 定向预览、独立读法、两种句式、旧对象及手册字节兼容和已有场景应用。
  68 项桌面 JS、严格 Clippy 和文档检查通过。Chromium 用真实 Rust 验证了向导返回、
  否定疑问、同版导出、保存祖语设置、最近档案重开和重新开始。截图与实际例句手册在
  本机 `target/creation-wizard-browser/`。此轮证据覆盖软件交互，作者学习效果另需试用。
- 有限档案浏览器回归、声音配置两方案和正式场景浏览器单组通过。用固定 Tauri CLI
  重建 Debian 13 amd64 候选包，解包后在本机 WSLg 看到 Tauri 与 WebKit 进程启动。
  普通 Debian 桌面的安装后原生验收按当前 Alpha 计划继续。

## 2026-11-28 窗口布局、建档路径和默认词根

- 默认窗口为 1280×880。所有页面共用窗口边距，语法和声音分列，组句在宽屏使用四列。
  创建步骤显示当前位置，结果提供设置摘要和返回修改入口。打开已有档案与保存新档案
  各有自己的主操作。评审依据是步骤状态、相关字段分组、按需显示高级选项和可见键盘焦点。
  [Carbon 步骤指引](https://www.carbondesignsystem.com/building-blocks/core/components/progress-indicator/guidelines)
  [NN/g 表单设计](https://www.nngroup.com/articles/4-principles-reduce-cognitive-load/)
  [Vercel 界面审查 Skill](https://github.com/vercel-labs/agent-skills/tree/main/skills/web-design-guidelines)
- 找到截图中辅音元音交替的来源：新建曾默认选择经典方案，经典裸词根固定 CVCV。
  新建和重新开始采用 Rust 目录中的「多样词根」，支持 CV、CVC、CVCV、CVCCV 和
  CVCVC。SOV、Seed 42 的同一例句从经典模式的 `kimu mati suta` 变为
  `sarib mebta satta`。经典模式的 20 个词根都是 CVCV，新预设同组实测 7 个
  CVCV，另外 13 个来自其余四种构型。词根目前均从辅音开始。
- 按实际界面完成键盘保存、回退和重开档案，在 1100 像素窗口测量主面板占满可用宽度，
  在 390 像素宽验证设计页无横向滚动。专项命令断言仍覆盖实际 Rust 读写。人类作者
  独立试用待记录。

## 2026-11-28 二次元视觉和高级声音弹窗

- 首页和语言设计页使用本地原创插画，整个桌面界面采用浅色靛紫和雾蓝。核心
  创建步骤与已有档案仍使用统一窗口边距。
- 用原生对话框替换内联高级参数区。音素、词根构型和实际分布可独立查看。试算调用
  Rust 预览并消费实际报告，应用提交到当前草稿，取消恢复原设置。Escape 关闭对话框
  并将焦点还给触发按钮。真实 Rust 浏览器任务验证了回滚、错误、试算、提交和窄屏。
  [W3C 对话框模式](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/)
- 当期插画由内置 ImageGen 生成。用户复评后从应用资源撤下，原文件保留在历史提交。

<details>
<summary>插画生成提示词</summary>

Use case: stylized-concept. Asset: full-bleed landscape key art for an original Chinese-language fantasy conlang desktop game creator, used as a right-hand illustration panel and as a home banner. Paint an original anime JRPG visual-novel still: a youthful adult androgynous traveling linguist with pale lavender hair, cropped sky-blue cloak with gold trim, sitting beside an open ivory atlas at a mountain observatory, magical silver-blue ribbons of sound curling through the air above the book. Layered floating peaks, distant spires, lilac clouds and a mint pre-dawn horizon. Clean 2D hand-drawn Japanese animation cel shading, expressive character design, interesting silhouette, refined light and sharp readable foreground. Main subject around the center-right; keep everything important in center 65 percent for tall side-panel cropping, quiet left edge. Palette ink indigo, periwinkle, ice blue, pale moonlight gold. Draw no writing, typography, UI, logos, frames, or existing characters. Landscape 3:2.

</details>

## 2026-11-28 细节风格、无边框窗口与单任务创建

- 首页并列开始创作与最近档案。细金线、微小星纹、粉灰与浅紫用于界面细节。
  Tauri 无边框窗口用内置拖动区和小型窗口控制。现有档案可在「语言设置」查看
  已锁定的设置，在「词句」独立组句。[Tauri 自定义窗口](https://v2.tauri.app/learn/window-customization/)
- 创建主流程改为选语法、填种子、选声音、写例句、看结果。种子默认 1，输入 0 会
  随机取一个非零的 u64，并把实际编号用于生成、显示和保存。语法与声音使用卡片选择。
- 结果页直接提供「保存并继续创作」和「导出手册」。演化页根据 Rust 轨迹汇总每步的
  命中次数，重复规则没有额外命中时会明确显示。Chromium 用真实 Rust 调用覆盖了
  五步创建、种子规则、直接下载、保存并重开、音变命中与窄屏。
- 核对 Rust 的 `Segment::CONFIGURABLE_ALL` 与声学预设。声音弹窗按辅音、元音
  分组并显示 11＋5 的可选范围，基础合成支持其中 12 个。/q/、/ʃ/、/ʔ/、
  /ə/、挤喉音和搭嘴音目前不在生成音库。音库扩展需要同时验证候选上限和旧档哈希。
  [国际语音学会 IPA 表](https://www.internationalphoneticassociation.org/IPAcharts/IPA_charts_TI/IPA_charts_TI.html)

## 2026-11-28 独立复盘与 Alpha 恢复入口

- 核对了有限项目的生产代码与 ADR。ADR-015–018 已有有限身份、作者确认、可重放
  声音设计、词汇与指称的实现。通用 Blueprint 编译和 ADR-014 的统一表达模型仍在
  各自范围内。修正 CURRENT 开头只突出通用旧路径、ADR 索引仍写 v6 尚未实现的问题。
- 确认了三套名词和指称输入共享有限语义特征，也确认了词序、标记与校验分派散落在
  bootstrap、lexical 和 reference 三条执行路径。现有 `WordAnalysis`、词汇贡献、
  `ReferenceUtterance` 与音变轨迹可支撑解释试验。固定两个 Seed 42 语言快照，在各自
  快照仅改主语为复数，Rust 生成 `kimu` → `kimumi` 与 `pasa` → `pasa mu`。把
  单数原句交给独立分析时，两边都读回单数，生成请求的复数目标未覆盖实际读法。
- 在同一 SOV 场景档案路径重放前 9 和 17 笔提交，分别得到 7 和 8 个语言修订。
  用 Rust 1.88 优化编译的应用 stdio 入口，每点重复七次。`evaluate` 响应从
  322,657 增至 761,135 字节，内含手册由 122,820 增至 344,963 字节。中位时延为
  46.57 与 84.87 ms，包括启动、验证重放、评估、完整投影和 JSON。两阶段的场景、
  来源和分支也发生了变化，结果证明单句查询附带完整投影的成本，无法单独归因到重放
  或预测大档案增长曲线。样本和脚本在本机 `target/alpha-debian-tools/`。
- 用存储测试子进程在 `DirectorySynced` 真实退出。Chromium 驱动实际 Rust 读到
  `recovery_required`，而全新客户端因无本地待确认记录无法看到恢复入口。现将
  「检查中断恢复」放到档案主操作区，并在 Rust 返回该错误时告诉作者如何继续。用同一
  中断档案再次运行，得到 `committed`，且关闭重开后 authority 和 head 与恢复结果
  完全一致。保留原请求重试路径。Rust 34 项定向检查、68 项桌面 JS、完整 Chromium
  有限档案流程和文档检查通过。
- Debian 13 隔离验证基于 `debian:trixie-slim` amd64 官方镜像。APT 安装原候选及声明的
  运行依赖，dpkg 安装重建的恢复修订包，动态链接器解析全部依赖。PRoot 下以容器策略
  跳过系统服务初始化及 tmpfiles。隔离图形启动在 PRoot 内的应用数据目录初始化阶段
  返回 `EEXIST`，未拿到正常作用域的原生窗口。安装与图形日志在本机
  `target/alpha-debian-tools/`。普通 Debian 桌面原生验收和实际作者试用仍待完成。

## 2026-11-28 首次试用、词形多样性诊断与 Debian 候选包

- WSLg 首次试用复用本机已有的 WebKitGTK SDK，绕过系统 `pkg-config` 和开发库缺失。
  原生窗口已启动。新界面在 Seed 上方展示声韵预设，词汇表显示 Rust 报告的实际祖语
  词根构型。未填项目目录时直接给出中文指引，保存意图建立之前完成输入校验。
- 原精灵语以较高权重重复偏好同一批音段，采样时各音位权重相乘。原配置又只允许
  CV 与 CVCV。SOV 的 Seed 42 复现了 14/20 个 `l/r` 起首、14/20 个 CVCV、6 对
  只差一次音段插入、删除或替换的词根。两问题分别来自权重集中和构型范围窄。
- [可复跑诊断](../scripts/audit_elven_diversity.py)对两种结构的 Seed 0–63 分别比较
  原配置、仅改权重、仅改构型以及两者都改，共 512 次真实 Rust 预览。两结构中仅改
  权重把 `l/r` 开头的平均数都从约 11 个降到约 6 个；仅改构型让平均构型数从约 2
  增至约 4.7，但首音仍集中。两项都改后平均约 4.8 种构型，近似词根对从约 5–6
  对降至约 1.8 对。所测 SOV Seed 42 的词内重复数由 3 个变为 4 个，词形变长后
  仍会重复音段。证据在本机 `target/desktop-launch/elven-diversity.json`。
- `elven.v2` 发布平衡配重和五种词根构型，`elven.v1` 保留原配置。两者使用相同
  Rust 采样规则，已保存项目按自己的配置重放。Rust 6 项预设及保存专项、67 项 JS、
  50 次真实 Rust 调用的 Chromium 声音流程及 Chromium 基础预览通过。新版 SOV
  Seed 42 的实际导出位于本机 `target/desktop-launch/Telysta-精灵语-Seed42-教学手册.md`。
- 调研依据和下一步集中在[产品计划 §1.7](./PRODUCT_DEVELOPMENT_PLAN.md#17-外部参考与产品取舍2026-11-28)。
  保留 Rust 生成与解析路径，进一步把音段倾向、词首/词尾位置约束以及近音检查分别
  表达。先用作者任务验证这些维度能支持作品创作，再扩大通用规则和类型覆盖。
- 固定 Tauri CLI 2.12.6 和 Rust 1.88.0 构建 Debian 13 x86_64 优化版 `.deb` 候选。
  包含内嵌前端、桌面入口和图标许可，包元数据列有 GTK 与 WebKitGTK 运行依赖。
  glibc 最低符号版本为 2.39。文件和构建日志保存在本机 `target/desktop-launch/`。
  从最终包解出原生程序，在隔离 WebKitGTK 环境通过无注入的桌面操作看到新版构型控件，
  点击生成后读到 Seed 42 的 `kimu mati suta`。干净系统的包管理器安装、安装后恢复
  及作者试用仍是 Alpha 验收项。

## 2026-11-28 进度复盘与 Linux Alpha 收口

- Git 远端跟踪点原为 `2a0784b`，只到 D5-B2。本地工作树已跨过作者确认与影响、
  声音设计、词汇扩展，以及 ADR-018 名字、指称与短场景的保存、应用和桌面接线。
  产品处于 D5 工程 Alpha。中英文 README 和开发指南更新为可直接尝试的 Rust
  桌面与终端入口，计划补齐 Linux Alpha 的任务、范围与工期估算。
- 桌面首屏现在提供按可用工作区显示的导航、分明的主次按钮和并排的建档与预览区。
  继续用 Rosé Pine，接入六枚离线 Material Symbols，随应用保留 Apache 2.0 许可和
  上游版本。独立检查发现 `file://` 下 CSS mask 取图失败，改用普通 CSS 背景取图，
  覆盖原有 Chromium 验证路径和 Tauri 自身资源策略。
- 精确 Rust 1.88.0 下，借助本机已有的 WebKitGTK SDK，Linux 原生构建、workspace
  严格 Clippy 和 2 项桌面 Rust 测试通过。core/application/storage 常规回归通过，
  包括旧档案字节兼容，运行时排除了下文的 6 组历史退出矩阵。JavaScript 66 项通过，
  Python 总检查 744 项通过、8 项既有 xfail。
- 最终前端重新验证了 6 组 Chromium 作者任务，真实 Rust 调用 348 次，其中 6 次
  写入成功后丢失响应并在重载后原样重试。页面无错误，脚本输入与 Rust 二进制散列
  前后一致。记录在 `target/product-alpha-2026-11-28/reference-browser-result.json`。
- 核对 2026-11-07 退出矩阵冻结索引中的 85 个 Rust core/storage 与锁文件输入，
  当前散列完全一致。960 次真实退出为既有记录，本轮未重新执行该矩阵。
- 在隔离的 Xvfb/WebKitGTK 环境，用最终 Linux 调试构建和原生 Tauri IPC 完成一次
  SOV 档案建档、启用词汇与指称、保存名字和个体、造句及两行场景。关闭并重开后，
  档案 authority、语言 head、场景行和作者原文保持。接着从所选修订创建后继分支，
  追加一次音变。核对了来源及当前 head。原生下载的 197,280 字节 Markdown 与该
  后继修订的 Rust 报告逐字节一致。构建散列和下载散列留在本机
  `target/product-alpha-2026-11-28/native-branch-result.json`。
- 首个安装目标定为 Debian 系 Linux x86_64。待交付安装包、干净环境的安装与中断恢复、
  安装版原生作者任务及实际作者反馈。语法接续优先在 Rust 中交付可生成和独立分析的
  有界是非问句，再根据创作任务推进修饰和更多句法机制。

## 2026-11-07 续作：完整场景应用已独立接受，薄桌面接续

后续状态：独立完整应用已建议接受，原134项零漂移。报告
`reference-application-independent-20261107/review-application-v1.md`实际hash为
`c7fbfc0ead261c2587c9f639d640f04108e927e10e30f7d7afd7324f713670ef`，
顶层反例、日志及索引已归档target/reference-application-closure/review-application-v1。
独立69既有+五新增为74个不同Rust项，另两项oracle补强复跑，严格Clippy、
140新stdio及76旧stdio通过；旧76原始响应/四手册等于冻结前旧producer档案，
未冒称reviewer重建了旧producer。历史guard另31既有+三独立JS通过，只覆盖
原两文件快照。完整桌面现在开始接线，后续finite.js与新reference.js不继承
该guard接受；具体作者任务与实际浏览器计划见DESKTOP_INTEGRATION。

薄桌面已接完整read6/response8、实际writeContext及原pending/recovery/retry：
词项/义项/名字、个体、可选角色词、独立Context、逐行捕获/替换/排序/移除、
指定历史场景、来源原语境与独立意图、真实LCA、候选影响和正式手册。表单
按任务折叠，有导航，当前表达不使用的字段隐藏；已实际看过截图。新增三项
传输测试后全部JS66通过。预验证四组合232真实RPC通过；旧词汇页面四组合
192RPC、零page error通过。初期两次历史场景selector严格匹配错误和一次
Node VM跨realm深比较错误均为新增verifier问题，修正后取得上述终态，不计
为产品通过项。首个任务还实际写成功后丢响应、页面重载并逐字重试原请求。

最终157输入已冻结为target/reference-desktop-closure/subject-v1.json，SHA为
`a20a5828c6fd15b67ae26d14d06aa0260445de44f5dc85356dac35ef98fc4307`。
完整桌面独立实施审阅已启动；最终六组合（含两声音预设）主句柄2265已exit0，
实际348次RPC、六次成功后丢响应/页面重载准确重试全部通过；开始/结束的
前端/脚本及三个Rust二进制SHA保持，157输入零漂移。实际项目/调用/手册/
截图/result.json在target/reference-browser/run-97pkh8dz，日志归档
target/reference-desktop-closure/checks-v1。Linux native
build主句柄34357已exit0/39.17s；实际产物位于wrapper指定的
target/native-msrv-1.88/debug/telysta-desktop，SHA为
`9b444a2fd1b650ff922c7e014632a757cd36ac64c15442bb0c87b1ecdac25b15`。
独立桌面仍未取得最终结论，不从上述结果推导原生IPC完成。
当前源Rust runtime与已接受应用相同，没有重跑960 writer退出矩阵。

- read6/response8已由隔离准备接入正式Rust application，包含全类词形伙伴、
  真实来源原Context与独立canon意图、资料/场景历史、保留来源、实际LCA、
  typed候选影响、命令草稿及正式同版手册。临时投影副本已归档退役；下方
  较早的“生产未开放v8”是当时状态，不再代表当前断点。
- 主应用69项通过；增强同一跨层Bridge测试的实际Accepted/读法/分层计划
  断言后定点重跑1项通过，不计作新增测试。四组合140次真实stdio任务通过；
  冻结旧producer与新实现的76个原始响应及四份旧手册逐字一致。精确1.88三
  crate严格Clippy、Linux native workspace check通过，Python744passed及
  八个既有strict xfailed保持。原134输入冻结索引及实际日志在
  target/reference-application-closure，独立会话已核对输入并开展反例审阅，
  尚未取得结论。core/storage未改，不重用960退出结果冒充新片重跑。
- 同时发现旧桌面可能将无自定义声音配置的response8当旧语言档案显示；
  增加临时完整性保护：拒绝不完整场景显示、关闭旧写入会话，准确旧重试已
  确认时先清除pending再提示显示限制。新增两项检查，全部JS共63项通过。
  该两文件单独冻结，不改变原134项应用受审输入；仍待独立补充审阅。
- 完整场景桌面流程、更多语法、三份参考综合渐进教程、native IPC/下载、
  目标平台发行恢复及真实作者任务继续推进，未宣称整个ADR或产品完成。

## 2026-11-07 续作：v6正式writer收口，接续完整应用

- 上一轮为progress：两路独立实施建议已实际取得并核对hash；隔离应用投影
  准备两个反例及Clippy通过。继续同一命名/场景交付，没有取消完整应用、
  桌面/教程及产品目标。接续同一live退出句柄24497，没有因观察等待重启。
- 六组实际退出测试已取得exit0：旧创建/追加48、分支72、canon96、配置168、
  词汇192、新Reference384，共960次；新两profile×16操作×12边界的32组均
  完成。实际2710.49s，current_exe前后SHA相同，主125冻结输入在状态注记前
  全部匹配。没有与运行中的current_exe竞争编译。完整execution.json及原始
  matrix.log在target/reference-storage-closure/v6-exits-v1，旧兼容126观测
  与341常规/累计额度1/退出6组的348个不同Rust项为分开运行，不伪称一轮全量。
- 依据实际两份独立建议和本地软件终态，收口有界v6 core/storage/旧应用保护
  实施。ADR-018仍in-progress，只增补§12及§1状态；原受审正文/清单保留，
  不声称reviewer已读取审后文字。没有新原生IPC、掉电/跨平台、自然度或真实
  作者认证。下一片仍为完整v8关系/场景应用和薄客户端。
- 完整应用当前在/tmp/telysta-reference-application-prep-ra5ae73s/workspace
  独立工作副本实现，编译使用同级build目录：已增加普通/名字/当前代词全类
  词形伙伴、完整历史形成证据、保留来源、Scene/资料修订、独立canon意图、
  真LCA对照、全部typed候选的纯影响投影，以及正式手册和封闭read6/response8
  接线。原Context/实际head/同形两个反例之外，新增两个project反例在两profile
  通过（合计4passed/5.21s），检查raw source A/intent B/资料改名/删当前行仍保留，
  及普通词-名字-当前代词跨类伙伴/退役历史。新的完整接口目前仅cargo check
  通过，完整实际RPC、旧应用字节回归与独立实施审阅仍须完成；生产未开放v8。

## 2026-11-06 续作：正式v6场景writer接线、独立复核与退出验证

- 上一轮为progress：补验原始typed Context在缺未使用名字的兄弟支仍可确认，
  10项正式reference检查实际通过。继续完整ADR-018保存纵切，不以私有模型
  接受替代writer验收。ReferenceLanguage已接实际父head/branch/全图身份，
  资料、Scene、来源Context及独立intent Context接入全账本从零回放。
- history5/samples4与command/ledger/manifest/authority6显式升级，第七root
  进入预检/对象安装/同一manifest，recovery2支持首升和后续。旧getter改名
  为lexical_component，旧应用完整拒绝全局v6；准确旧重试仍返回原回执和
  当前authority，投影失败不抹掉已知提交。新完整应用/桌面尚未交付。
- 本轮新增实际两profile旧接口保护测试2项，覆盖workspace-first和选回旧支、
  旧重试/恢复回执、不写档案、command6在创建目标目录之前拒绝。存储故障
  测试2项覆盖第七root丢失/损坏、foreign主文件、recovery降级均保留材料，
  以及各字段合法但JSON转义后超过128KiB恢复限额的场景，在准备/对象安装
  前拒绝。初次测试用超长单字段只触发领域校验，已改为合法字段组合，不能
  把原测试误称为存储预检通过。
- 新增跨兄弟支64对代词的正式命令测试，含退役/停用后累计128身份仍保留，
  下一对失败且原对象不变，最终完整回放；实际1passed/139.40s。新storage
  reference_project示例在两profile实际创建/命名/保存两行/改资料/确认/演变/
  重开，原对象及authority全等，四行独立读法unique；产物在
  target/reference-storage-closure/saved-dialogue-5y8suduo。kernel教学篇仍
  保留纯输入声明，外层JSON绑定真实保存身份，不声称完整v8应用手册完成。
- 精确Rust1.88三crate all-targets Clippy、fmt、Linux native workspace
  all-targets check通过；Python hermetic744passed/8既有strict xfailed，
  collected/executed均752。本轮未重新声称native IPC/掉电/跨平台或作者验收。
- 冻结125输入v6-subject-v1.json，SHA256为
  8018fe3bddf1ede5c7ce3d958c5a8e5c3a1e9f36552a1fce745a8ef62170b49f，
  原字节在v6-source-v1。两个既有独立reviewer已接新完整实施任务并核实清单，
  只在仓库外副本/独立target测试；新结论待回传。主workspace常规回归在跑，
  六组旧/新960次真实退出矩阵已启动（exec会话24497），二者未取得终态前
  不记通过。退出测试运行期间不重编同一current_exe；恢复日志保留在
  target/reference-storage-closure/v6-exits-v1。完整产品目标保持active。
- 直接复核saved示例四行输出：当前求值与同源report见证全等，独立读法均unique，
  主宾个体随说话者交换正确；保守拼写utu/apa及词项/形成位置不改，当前音段
  分别由U-T-U/A-P-A变为U-D-U/A-B-A。来源显示资料仍是旅人甲，确认意图的
  资料快照为归来的旅人甲；两者语义Context相等。实际审计结果在示例目录的
  actual-output-audit.json。已终态的lint/native/Python日志另存v6-checks-v1。
- 实现研究继续对照[Git fsck官方说明](https://git-scm.com/docs/git-fsck)区分
  对象连通性与内容有效性。本项目的应用是新root既验原始hash/可达对象，又
  从真实命令完整重放，不将“文件都存在”当作语义有效；本轮新增root损坏及
  伪来源反例检验该边界。未复制外部代码或增加Git运行时依赖。
- 三crate常规回归已取得exit0：341passed/33个非空套件，另10个示例harness为
  0测试，不充作测试套数。显式排除运行中的六组退出矩阵和此前单独通过的
  累计代词测试，没有伪称该轮全量348项。旧126留存观测的四项兼容检查全部
  通过（137.59s），来源hash、五对象、manifest及原回执保持；真实存储两项
  reference回归也完成。终态日志与计数在v6-checks-v1/three-crate-tests.*。
- 两路独立实施审阅均已给出有界接受建议，无开放P0–P3。语言审阅报告
  /home/weiser/.cache/telysta-ai-reviews/reference-v6-semantic-20261106/review-v6-semantics-v1.md
  SHA256 ba9be406826a13f62202304937ea025e463a08d3766d8b22e1c5e34e9afa9676；
  实际19项（既有12+独立7），含12个双profile真实保存任务、八次缓存source/
  intent篡改及两个实际示例；收紧typed负例避免被已有活跃确认提前挡住，
  定点重跑通过。存储审阅报告
  /home/weiser/.cache/telysta-ai-reviews/reference-v6-writer-v1-20261106/review.md
  SHA256 1bee17d24789af3f3a9f4c65d5d6d28196b8c37e9d8a83b20dc69f4a2b144345；
  独立core11（含140.70s跨支额度）、真实writer4、规范ledger五种篡改及扩展
  前缀定点、旧app2、root故障与超限预检通过。两者都核对冻结125输入，均未
  触碰主target，也没有代签本会话960次退出结果。报告/源码/日志顶层文件
  在reference-storage-closure/review-v6-{semantics,storage}-v1保留，实际保存
  档案及完整索引仍在原报告目录。ADR整体仍in-progress，不称新应用已验收。
- 等待同一live退出矩阵期间，在独立副本准备下一片完整应用投影。原Source ID
  只从实际working/Scene池解析，显示使用原Context；按真实head选择完整关系，
  输出与core Accepted证据JSON逐字核对，独立分析只收文本/Context。两个反例
  各两profile验证原场景Context、metadata更新/旧支缺层及普通词转名后的
  实际歧义，不把typed目标Meaning输入分析器。原临时副本2passed/5.04s及严格
  Clippy；随后保留为experiments/reference-scenes/application_projection.rs、
  application_projection_tests.rs和可重复runner，再运行2passed/5.29s及严格
  Clippy。可重复产物target/reference-application-prep/run-mvf06qmb，45个保留
  依赖与生产432包锁的version/source/checksum逐项相同，生产输入零漂移。
  只有副本声明模块，主有限请求仍拒绝不完整v6投影；没有新v8协议/界面或
  第二writer，后续接完整catalog/来源与意图/场景/比较/影响/同版手册。

## 2026-11-06 续作：正式场景保存整合的旧字节基线与内部模型

- 上一轮为progress：ReferenceLanguage纯内核已获独立接受。接续同一ADR-018
  正式v6保存纵切，没有把目标缩为兼容工具或独立registry。实现前用隔离副本
  的真实Rust1.88存储接口捕获四档案×18步骤共72状态，涵盖两profile、普通/
  配置根、polysemy、旧来源与缺层分支、两支mint、canon撤销/移除及旧root准确
  重试。原75输入/锁/捕获源码和实际档案保留；生产writer尚未修改。
- 第一轮离线metadata尝试读取未缓存的Windows winapi而失败；随后按实际host
  过滤metadata，保留依赖version/source/checksum不变，再完成真实捕获。fixture
  `finite_pre_reference_bytes_v1.json` SHA256为
  `abce12b7ed94feb2da96c87426134f8d5c2e620187208517e1daf54a5a714a05`。
  新兼容test消费冻结请求，72状态逐manifest/五对象/来源hash/原回执/重开全等，
  实际exit0、98.96s；另跑原三组54旧状态，3passed/19.46s，不把二者混为单次运行。
  新测试不从待测实现重生成期望，captures与前缀输入在target/reference-storage-closure。
- 内部reference_workspace reducer只经cfg(test)接线：不可变Ref资料修订、语义
  Context与资料快照分开、SceneRevision/Line身份及不可变来源池，固定计数域、
  旧来源复用/删除后保留/错误hash和多副本冲突检查。完整Scene候选先派生new
  来源，再解析行引用，避免同次新来源复用受行序限制。builder/resolver必须由
  后继实际聚合事务提供；当前测试不证明v6 source/DAG/canon已整合。
- 初次编译暴露测试局部request变量遮蔽helper及过宽重导出，修正后10项通过；
  随后加入resolver必须返回同source ID、同次来源前向引用反例，共11项通过。
  两crate Rust1.88 all-targets Clippy `-D warnings`通过，捕获runner Ruff/docs/diff
  通过。读取Gitoxide原仓库PreviousValue和prepare锁内实际旧值检查；只吸收
  前置条件分离思路，保留本项目lease/CAS/单manifest，不复制源码或新增依赖。
- 冻结85输入`reducer-subject-v1.json` SHA256
  `91c986c75f7513ab24d48151aed136752e32d51933a6fc4b257826645d0f76d9`；
  core完整lib终态84passed/
  6.15s；没有重跑未改动的退出矩阵或声称新格式已通过恢复测试。
- 独立保存会话建议接受“旧字节基线+私有reducer”，无开放P0–P3。它重算85
  当前输入、75捕获前原输入，直接核对72份manifest（68个唯一manifest，另四次
  retry观测）、360次核心对象引用、296次source hash及四旧root回执，全匹配；
  没有将这些观测计成360个唯一对象或再次运行存储矩阵。独立加6项反例后17项
  通过，随后其6项locked重跑通过；覆盖旧8192B注释保留、新2049B拒绝、127+2
  首次锚定整体失败、后段失败不泄露预留、Line恢复、Context与独立revision hash。
- 独立probe还确认private builder可回传伪head/language：当前无公开/发布入口，
  此模型不承担DAG证明，所以不列当前缺陷；但正式聚合必须从实际状态派生
  source/contract/evaluation，不能开放该回调或缓存导入。该边界已明确写入
  experiments/reference-scenes/WRITER_INTEGRATION.md，不把17通过冒称正式来源正确。
  实际独立报告SHA256 `c782735c65d594660133cbc4578810420c75d534c731ff9453ec8ed8a3671561`，
  原路径`/home/weiser/.cache/telysta-ai-reviews/reference-storage-reducer-v1-20261106/review.md`；
  报告/反例及原始字节审计随closure归档。接受不覆盖完整v6 writer或恢复。
- 当前整合尚未完成：新模型未进入发布构建，正式FiniteProject、HeadState/
  source/intentContext/canon、v6版本/ledger/第七root/全图重放/恢复/应用仍待接线。
  下一步继续这一完整保存纵切，再做实际退出故障和独立实施审阅；原生IPC、
  综合教程、丰富语法、发行与真实作者证据仍属原总目标，goal保持active。

## 2026-11-06 续作：名字/指称/场景有界设计与纯内核

- 前一片为progress：桌面词汇流程独立接受。本片先研究UD的专名/人称区分、
  三参考实际相关范围；隔离Rust复用真实词形/句法/transform，15项最终通过。
  初次缺复制data manifest、第二次10/11 JSON结构map key失败均保留，修正后
  才完成15/15；副本不提供正式registry、DAG或writer权威。
- 两个独立AI实际从冻结66输入审阅。语言会话独立加五反例共20通过，发现
  D-REF-01；保存会话自编两项v5基线通过，发现F1版本/回执、F2 Context/canon、
  F3全图计数三项P2。这些是Proposed决定缺口，没有冒称已有生产v6损坏。
- v2明确sourceContext/intentContext分开：原文可有显式不同意图但原文分析
  始终用原Context；typed须原Meaning和规范Context相等，显示资料改名不换义。
  Source保留resolver、旧删除保护、逐对象首升/第七root/ReferenceCommit回执、
  名字/代词分项累计额度和Line固定所有权均写定；未改既有125生产输入。
- 独立保存会话对v2原反例逐项文字复核，关闭F1–F3，建议接受有界设计；报告
  SHA256 `4a728e2a526886e405cea8f61b24ae32e65068e394e2fd3af2797f7c7b14789d`。
  所审66源索引SHA256 `b2e6d89a84872662446c73a6b79bd286c7db7cc02effd534926a52924282275b`，
  原文/初始与最终报告在target/reference-scene-design-closure保留。语言会话后续
  额度终止，没有其v2接受；相同Context缺口据实际保存复审覆盖，不代签。
  ADR Accepted仅表示设计授权，正式v6尚未实现。
- 随后实现Rust纯ReferenceLanguage/ReferentId/checked Context、名字及可选独立
  一二人称、完整普通词/名字/代词生成和逆分析、形成后演变、报告/同版教学篇。
  读取MeCab原仓库tokenizer候选链及lattice示例，只采用保留多结构候选的思想，
  未复制代码、词库或引入新依赖/概率最佳路径。语法贡献和音变仍取既有核心。
- 新增22项公开接口测试及private同长异前缀反例通过。
  初次编译暴露跨模块读取私有Context字段，改调用checked getter后通过。
  v1完整core最终207 passed/20套；原全图Sense容量用例耗时，沿原handle观察
  CPU活跃并等待，未因沉默重启。v1冻结66输入
  `target/reference-kernel-closure/subject-v1.json`，SHA256
  `96aaa9e3183d44f9fe97425bbbb774c1ec771d38b160e3dc8a3d5be27faa741c`。
- v1 strict Clippy指出私有Slot的large_enum_variant，v2用Box保存固定词；实际
  查看教学篇后，将标签/定义、说话者/受话者、主宾语/谓词/时态/否定及逐词用途
  放入可读正文，完整结构证据折叠保留。v2只有reference/query和report两项改变，
  索引SHA256 `64c314d2cb00d8e7a55fd3601bb62edd328caed585e010f4616f8d0330ffe59c`。
  v1/v2全部输入字节分开保留；已改v1文件从独立副本按原hash恢复归档。
- v2实际73 lib+22 reference+1旧byte+19旧lexical共115项/4套通过；精确Rust1.88
  core all-targets Clippy `-D warnings`、application locked check、fmt/docs/diff
  通过。8次CLI覆盖两profile×两拼写×manual/json，12台词独立读法均unique，
  相同字面换角色指称正确变化，四JSON与v1逐字相等；人工查看可读篇，额外
  实际脚本核对角色/逐词表/12读法及source guard。产物example-v2-kbw5q31r，
  所有根测试handle均已观察exit0，旧失败日志单独保留。
- 新独立会话`/root/reference_kernel_independent_review`接受有界v2实施，无开放
  finding。v1实际122项不重复检查含7新增probe/640句有限oracle及8 CLI；v2
  定点验证两delta、恶意metadata/fence/教学正文，按项目1.88另30项+1前缀及
  strict Clippy、8 CLI通过。默认1.99的两项旧strict lint失败保留，不算通过或
  本片finding；根与独立检查、v1全量与v2定向分别记，不推导v2全207重跑。
  实际报告SHA256 `e8c215bead794245ca911a436d49b8647677e4bc40eb96b11796c8dcf3f2029b`，
  原始路径`/home/weiser/.cache/telysta-ai-reviews/reference-kernel-independent-20261106/review-v2.md`，
  两版原报告/源/日志/例子在target/reference-kernel-closure保留。
- 当前只改变既有lexical/mod声明与query共享预算入口，新增reference模块/测试/
  可运行reference_tutorial示例；原writer、fixtures和锁保持。下一断点按
  Accepted合同实施正式v6全图来源/场景/
  canon/恢复及薄客户端；丰富语法、综合教程、原生任务和发行总目标保持active。

## 2026-11-06 续作：桌面同名义项反例修复与独立收口

- 上一轮为progress：实现Web词汇流程并通过172请求，独立审阅实际running。
  本轮接回该会话，未重启已结束检查；125源逐项匹配原冻结。审阅者在自己的
  cache/真实Rust项目与Chromium复现P2 D-LANG-01：同owner、label=person、
  不同definition的两个Sense在主语/材料/中心/宾语和canon下拉可见文字相同，
  作者无法辨义；底层Ref未合并，实际生成也未丢身份。该使用任务仍不合格。
- v2全部Sense选项给Rust definition摘要及纯显示目录序号，选中后给完整定义
  和真实ref/owner/record；owner给所属全部义项，canon摘要与关联同样辨义。
  目录序号仅在当前列表显示，不写身份或请求。未修改语言/ID/持久化语义。
- 原125源及初始报告保留。最终v2索引subject-v2.json SHA256为
  `c367f33fbc1cb1546df4b12b43f7b34ba9eff39cd0c46cbda78ae09ad00f162c`，
  仅lexical.js、styles.css、check_lexical_browser.py三项delta；94应用源仍原字节。
  最终61JS、四profile/配置组合192真实Rust请求/64submit调用、0 Rust错误/
  0页面异常、Linux native build通过。新增同名两义项逐一选择/定义/typed生成/
  canon意图回归；原丢回复精确重试、句用、历史/缺席和输入/迟到任务仍通过。
  v1旧完整页面及Python744+8结果单独保留，没有冒称全部在v2再跑。
- 独立AI`/root/lexical_formation_design_review`对v1实际61JS、6+12输入/提交/
  恶意metadata/字节导出断言、两profile六个PL/PST/NEG及物句用/19次Rust调用、
  同根重开迟到检查通过；v2重新执行61JS及26断言，原双义项反例定点闭合。
  它逐项重算最终125源，并核对94源未变，建议接受有界Web片，无开放P0–P3。
  原始脚本selector/折叠innerText/先后顺序失误均保留并只计实际重跑终态。
- 最终报告
  `/home/weiser/.cache/telysta-adr17-desktop-language-review-20261106/review-final.md`，
  SHA256 `169e6e277459131ede5cd723635f4a452d76cef3b0302f8400cb5e9233eca2f3`；
  初始报告、所有反例与分版本结论均归档。另一个会话服务额度错误仍不计接受；
  本片默认一次独立审阅已真实完成，不为此重启无关长矩阵。
- 最终v2桌面/390px选中义项截图已查看；额外真实只读打开前后全部项目文件
  hash一致。checks-v2、源码、原报告和调用产物在target/lexical-desktop-closure，
  四真实档案在target/lexical-browser/run-px1ka0ap。未改变历史Gate状态、
  未宣称原生IPC/真人可用性/自然度或ADR017整体完成，全目标保持active。
- 下一纵切按PDP §22.9接续专名/参与者指称与短场景；先明确可检验的身份、
  指称、表达及同版教学合同，新持久化须独立接受后实现。丰富语法、三参考
  完整教程、实际原生任务和发行仍在原目标中，没有改成只交付词汇工具。

## 2026-11-06 续作：薄桌面完成可扩充词汇作者任务

- 上轮为progress：v7应用已接受。本轮直接接入实际页面任务，没有新增Rust
  语言/身份/历史/保存语义；前片94源逐项仍匹配。研究Tauri官方GitHub命令
  示例和calling-rust文档的serde/命名/异步返回及错误边界，复用当前命令桥，
  不引入外部源码、依赖或新的writer。
- 新lexical.js工作区提供显式启用、自定当前音段新根、材料复合/参与者名词化、
  同owner独立义项、生产式真实主宾语、独立原文分析及完整SG/PL/PRS/PST。
  模块只选择typed输入和渲染Rust报告，stable key为非显示随机键，Lexeme/Sense
  ID及sourceHash均取Rust；没有JS语言生成、词缀实现、读法猜测或hash算法。
- 既有finite.js继续唯一客户端保存协调，prepare/纯preview/确认复用同一完整
  请求、原durable pending、精确重试和恢复；只有显式Enable请求升级5。
  v7读取与真实写格式分别处理，缺层旧支仍command5；配置根锁实际参数。
  旧固定composer保留给legacy项目，完整v7不投影成祖语组件。
- 来源/当前原输入分析和作者关联意图另列，未知weiser不自动得到关联义项
  的读音。当前缺Sense/未启用支仍能撤销全局确认；日志/样例不丢。真实LCA
  与义项缺席、候选作品影响及同次Rust手册均可查看/导出。
- UI会话对象、project/language/authority/head、同一请求和输入快照分别核对。
  输入事件/直接改值、同根关闭重开或迟到返回均不能恢复旧候选/导出；只读
  返回不覆盖正式state。已确认提交但显示失败时保留已确认结论、清除该pending
  并要求重开，避免新键重写。新增5项协调器回归，连同既有套共61项JS通过。
- 最终`check_lexical_browser.py`真实Chromium+Rust stdio四组共172请求、60次
  submit调用通过（含每组一次原请求精确重试），Rust错误响应0、页面异常0。
  覆盖SOV/SVO×普通/配置根、Phonemic→Conservative、复数过去否定、两种
  productive表达的实际句用、纯预览无写入、多义独立歧义、source/intent、
  缺席支撤销、真LCA、导出及三种迟到/改值防护。四次真实提交后丢响应并重载，
  原JSON重试，回执replayed且词项未重复。实际目录/调用/8幅全页截图在
  target/lexical-browser/run-vlduclv7，最终日志在closure归档。
- 第一轮完整148请求已通过；其后新增复数/过去/否定、生产式句用、独立未知
  分析与无input事件改值反例，再跑最终172请求。前两次早期实测发现并修复
  新LexicalMeaning用speechAct而非旧speech_act、CanonImpact保留snake_case
  字段的接入错误；第三次是测试在重载后未勾选新增义项有生性，core正确消除
  非有生主语候选，修正验证脚本场景后再跑。失败日志保留，不算通过或独立关闭。
- 既有完整finite-project Chromium任务、Linux原生desktop build、diff及Python
  compile/ruff/docs与hermetic744 passed+8既有strictxfail（752执行）通过。
  新旧页面任务不是原生Tauri IPC；本片未重跑core/storage退出矩阵。三个实际
  只读viewport截图已查看，390px无页面横溢，截图前后项目全部文件hash保持。
- 冻结125源索引SHA256为
  `83eece9574b56220a67f00a4fcfef155021971235c22ae3a5dac3abe79409401`，
  原字节/源索引/检查/截图在target/lexical-desktop-closure。独立复核已请求，
  `/root/impact_preview_independent_review`返回服务额度至Nov11的错误，未计接受；
  `/root/lexical_formation_design_review`当前实际running，继续原冻结范围审阅。
  桌面片尚未独立接受，不能沿用前片Rust应用结论；全目标保持active。
- 当前断点：取得桌面实际独立结论并按反例修复/复查，再继续主线表达能力、
  三参考渐进教程、命名/短场景及发行。原生IPC/目标平台与真人任务仍待实证。

## 2026-11-06 续作：完整词汇应用关系与真实作者任务

- 接续v5保存断点，已实现response.v7和封闭只读request.v5：实际当前/历史
  查询、临时构词、全部Sense/owner/完整范式、canon来源与意图、真实LCA对照、
  纯候选影响、正式同版手册及Rust派生命令草稿。提交/打开/恢复继续原writer，
  没有新持久化语义。read版本、实际commandSchema、当前head启用状态和canon
  历史分别报告。协议与作者流程见[接口说明](./architecture/FINITE_LEXICAL_APPLICATION.md)。
- 复核完整词界：SVO过去谓词为真实多词VP，伙伴覆盖登记的全部SG/PL、PRS/PST
  及跨词类，不以裸根/相同number替代。临时构词预览复用同一伙伴关系；整句
  独立分析与表面伙伴分别报告。新增词句用于原四谓词，不宣称开放语法已完成。
- 来源/原分析、当前读法与作者意图分开。旧Meaning保留原输入类型，在未启用
  旧头仍可求值；真正新LexicalMeaning在缺层/缺Sense头返回typed gap。未知原文
  不因关联Sense而得到假读音。SavedSampleView提供真实canon_source_hash供
  薄客户端确认，不要求JS重写hash。空新项目有四条实际head教学句，临时输入
  保留且不自动保存；formal手册不误带pure对象的保存状态说明。
- 独立反例已推动修正P2构词预览伙伴漏报、P2旧Meaning被偷换输入类型、P2
  新启用项目缺教学例句及P3临时未知输入丢失；原反例和定点复查均保留。两位
  审阅者在服务额度中断后续接已有任务，已分别提交针对最终冻结范围的接受
  建议，无开放P0–P3，中断本身不计接受。
- 94源冻结索引SHA256为
  `bde56f580fcea0024663e4d7c60bd3098b7e8189090629bee5d176cb27d761b7`。
  与前片87源相比只改应用/其测试、两个core只读展示出口并新增验证脚本；
  core有限事务及storage无delta，Cargo.lock及四份旧fixture未刷新。
  原字节、delta和检查日志在target/lexical-app-closure。
- 最终root core184项/19 suites、application58项/9 suites、storage旧兼容3项
  通过；后者覆盖54真实旧状态。三crate all-target Clippy -D warnings、fmt、
  diff检查与Linux原生workspace check通过。Python compile/ruff/docs及hermetic
  744 passed+8既有strictxfail（752执行）通过；这不是本轮重跑576退出矩阵或
  JS页面任务。没有修改writer，不复用旧证据声称新原生IPC/跨平台验收。
- `scripts/check_lexical_application.py`通过实际Rust stdio执行两profile×两拼写
  共76请求，涵盖创建/启用/草稿/同请求预览与提交/新句生成与独立分析/保存/
  canon/增义歧义/旧支缺席/原键重试/重开/手册；四真实档案、调用原文及输出
  在target/lexical-application-rpc/run-er1prugs，未实现第二套语言生成或ID算法。
- 语言/形式审阅由`/root/lexical_formation_design_review`完成，报告位于
  `/home/weiser/.cache/telysta-adr17-app-language-review-20261106/review-final.md`，
  SHA256为`9514b14a47bef1bc1ae362aa5e518e1c30cba50d9c80814af12491ebe9dbbeec`。
  独立完整槽位对照、12构词预览、实际多词过去范式/跨数跨类伙伴、来源/意图/
  缺席/无命中候选、两profile的4行sourceHash、10项最终应用测试及四pure手册
  原字节均通过；未将root的76请求称自己重跑。复制件保留mtime曾使Cargo复用
  旧rlib，实际重编译后通过；作为实验缓存问题记录，不算产品finding。
- 身份/应用边界审阅由`/root/impact_preview_independent_review`完成，报告位于
  `/home/weiser/.cache/telysta-app-v7-review-88img0a8/review-final.json`，SHA256为
  `6e1e43194d6dcad9dcc6abd09c836fb6895dd2d7d31257a00f1e22f78f889845`。
  最终10应用测试、8独立探针/8作者场景、76实际stdio请求、54旧状态的252完整
  响应及四pure手册字节保持通过。四组40次投影故障调用验证已提交回执/精确
  重试/当前未启用支上下文/已提交恢复仍保留；故障仅在外部副本注入，并从
  实际Rust前后manifest/请求/hash重建合法已发布协调记录，不能称实际crash
  或新耐久矩阵。双方均核对94/94源并明确本片范围，原报告及日志归档到closure。
- 用户再次澄清英语式独立否定/助动词。重读WALS 112/143/144，核对现有两方案
  均为独立nu，SVO另有独立PL/PST；产品计划§1.6补do not do与not to do、
  he went→he did not go的形式选择/特征分配区别。助动词机制仍待后继实际实现，
  不以SOV/SVO或一个形态类型标签代替。
- 当前后继为薄桌面v7接入、启用/造词/增义项/新意义组合，以及既有pending/
  精确重试/迟到结果保护、完整canon/比较/影响/手册的实际页面任务。当前旧
  finite.js仅识别v6配置写上下文，必须接入真实v7后再声称桌面支持新词汇。
  三参考综合语法/渐进教程、命名/短场景和发行目标继续active。

## 2026-11-06 续作：新增词汇进入正式v5保存与恢复

- 上一轮属于progress：已实现v5代码、实际例子、跨支与退出测试；本轮先接回
  已有运行handle，核实终态，没有按日志静默或额度中断重新启动长测试。
  核对ADR-017 §8/§9及原lease/CAS/恢复、全图重放，再按实际代码/测试收口。
- 新HeadState逐head保存Bootstrap或Lexical状态。EnableLexicon只从实际父head/
  active branch启用，Coin/AddSense只引用当前祖先可用义项；不能导入birth缓存。
  全部历史累计保留ID和128新增Sense/owner上限，切支不释放额度或导入兄弟支词。
  后继仍复用完整词形/未来音变规则，不在正式层另写构词或生成器。
- 格式为command/ledger/manifest/authority.v5、history.v4、samples.v3，实际
  有词汇层的head用state/materialization proof.v4；未启用支保持原state/proof。
  不创建v5 root、不改base dependencies、不追溯激活旧支。旧键精确重试先于
  schema/CAS，返回原receipt和当前档案，原五核心对象/usage根及单manifest发布
  点不变。新格式不能降级，所有结果、范式、来源、历史/分支和回执全图重建。
- Sample新增LexicalMeaningRequest及实际source LexicalContract，旧来源值/
  sourceDependencies/原分析保持。Sense/LexicalMeaning canon在确认head验证，
  晚确认不强求新义项在旧原文source head存在；typed请求禁止被重新释义。
  切旧支或缺Sense支的当前投影分别返回LayerNotEnabled/SenseUnavailable gap，
  不使有效来源/确认损坏。缺席支仍能撤销全局canon，日志与原文快照保留。
- 独立审阅复现API关系缺口：无限定language()/language_at()可返回bootstrap
  唯一读法，扩展关系却应歧义。已移除旧名称，组件显式更名bootstrap_language/
  bootstrap_language_at，evaluate/evaluate_at使用完整关系。旧应用明确拒绝
  新写入及不完整读/语音投影；尚无新v7应用/桌面，不把组件报告称完整语言。
- 128全图额度压力检查暴露重复祖语证明求值开销。私有Arc缓存仅由enable/
  base变化的evolve重建，coin/add共享不变组件，不入identity、不可导入；重开
  从账本重新求值，词形和来源继续逐项验证。新增fresh proof对照；真实两个
  profile各21个manifest/对象文件在缓存前后逐字节相同，不能从此推断性能数值。
- 可直接运行storage/examples/lexical_project.rs，传新目录和sov/svo，实际创建/
  启用/造词/保存句子/晚确认旧原文/追加音变，再新store重开逐对象比较。两份
  真实v5档案和原始结果在target/lexical-v5-closure/final-sov、final-svo。
- root Rust1.88三crate完整套已真实exit0：294 passed/31 suites，含9项新正式
  core测试、缓存失效、旧384+新192个实际退出、54个冻结旧状态、保存重开/
  跨支canon/同head CAS/旧key及128跨支Sense容量。三个crate all-target Clippy
  -D warnings及Linux原生workspace check通过；未重跑JS或声称原生IPC/跨平台。
  旧fixtures和Cargo.lock未刷新。冻结87源索引SHA256为`21d63e…854a`，原字节
  与日志归档在target/lexical-v5-closure。
- 第一次192退出测试因作者在运行期间重编译同一target，已运行exe被unlink，
  后续child启动ENOENT，735.45秒后FAILED。它是测试编排失败，保留原日志；
  只有冻结产物完整套重跑的真实终态计通过。未缓存128容量首测1116.96秒通过；
  不因长运行/额度静默误判终止，也不将并发机器上的时长包装为性能基准。
- 重读Git update-ref旧值核验与SQLite atomic-commit恢复测试的官方说明，
  用于核对同head authority CAS、准备/发布/清理边界及真实退出检查；没有
  移植第三方源码或新增运行依赖，不据此扩大文件协议的支持平台/掉电保证。
- 两位独立AI在额度中断前已执行具体反例；Nov6 02:12核对已过服务提示的
  02:11重试点后续接原任务。两位最终均明确建议接受冻结87源的本片范围，无
  开放P0–P3；中断本身不算接受。语言审阅四组磁盘序列/实际prefix/晚生词/
  候选整体拒绝/跨支撤销/缓存重开及9项core+1旧app guard通过，原P2已独立
  关闭，原记录SHA256为7227ab…a916。存储审阅独立192退出（缓存前主体）/
  全图128Sense额度/54旧状态/多批公共API反例及最终缓存失效通过；32状态224
  文件逐字节一致。最终87源与主体/delta分别核实，原记录fedaf0…7e2f，未将
  缓存前主体笼统称最终hash运行。原始结论、源/实验/装配边界均归档。
- 下一断点为ADR-017 §9：新应用v7/封闭只读lexical关系、构词预览、完整词典/
  比较/影响/canon/manual投影及薄桌面造词。正式保存本片已收口，
  完整目标保持active，三参考综合语法、命名/短场景、发行和真人证据继续推进。
  Python compile/ruff/docs及hermetic744 passed+8既有strict xfailed（752执行）
  通过；最终文档更新后再做doc-only检查，不无故重启长矩阵。

## 2026-11-05 续作：可扩充词汇进入生产纯内核

- 上一轮属于progress：ADR-017经独立设计接受，出生时点原型及真实v4旧字节
  基线已准备。本轮按§10.3实施typed图→完整范式→句用/独立分析→教程→审阅，
  没有再以设计稿或另一张固定词表代替造词。重读foma GitHub官方组合/逆向/
  词界示例及CLDF Entry/Sense定义，不引入第三方词库、源码或运行依赖。
- 新`preview::lexical::LexicalLanguage`实现独立Lexeme/Sense、多义、字面名词、
  显式材料/中心复合及四谓词主语参与者名词化。查询生产式无需先登记词条，
  不分配永久ID；词汇化保存birth的完整SG/PL计划，仅施形成之后的规则。
  有序来源、零贡献、词界、实际trace和canonical base各自保留；同音不合并。
  新名词/生产式进入两profile的真实主宾语及SG/PL/PRS/PST/否定句。
- 分析器无目标Meaning提示，以完整词形和生产式逆向分割建立实际关系；额外
  Sense和已词汇化/临时表达重合均按身份报告歧义，先检查配价/有生性再组合。
  默认每NP65536检查，句子输入和实际生成拼写均≤2048B/7词；不足明确gap。
  immutable修改失败保留原值；旧PreviewLanguage及v1-v4路径不隐式启用。
- 同版报告`telysta-lexical-kernel-report.v1`含所有owner范式/birth计划、
  独立义项、16音特征及当前关系的实际见证读法；内嵌旧proof明确仅bootstrap
  组件。手册展示实际发音/分段、构词配方/角色、SG/PL、形成先后和四题答案/
  独立读法，作者metadata用动态fence。实际运行core的`lexical_tutorial`
  示例，四份产物在`target/lexical-kernel-closure/tutorial-*.md`。
  原型源/锁/9项结果原字节归档后移除副本算法，仅保留生产内核和历史README。
- 最终冻结14源索引SHA256为`534fae…d971`。独立语言实现审阅
  `/root/lexical_formation_design_review`发现并复现P1（SOV末i删除后手册把绑定
  PL当独立词而panic）、P2（保守生成2309B却无法分析）；分别改为完整范式
  贡献投影与生成侧InputTooLong，加入回归，两项已独立关闭。其41088个不同
  不及物表面的完整正向关系oracle、四种针对性反例组合、19项集成测试及四份
  教程通过，最终建议接受本纯内核切片，无开放P0–P3。
- 独立身份/查询/兼容审阅`/root/impact_preview_independent_review`也建议接受
  同一冻结源，无开放P0–P3。独立10项探针含10624不及物及384及物/换序表面，
  检查serde、身份、容量/深度、查询纯度、预算、metadata、歧义及配置祖根；
  实际执行19+1测试、54旧保存状态、旧profile/v1字节3项及四份教程。语言/
  报告导入编译探针按预期E0277拒绝。两份原始结论/装配问题/范围在缓存证据，
  此轮冻结索引和闭合材料在`target/lexical-kernel-closure`，未自审代替独立接受。
- root最终Rust1.88 core全套174项/18 suites（含7 doctests）通过；19项生产
  集成含2688句新词/复合/名词化的双向矩阵、两profile的全部256对内置名词
  复合、最大128新增同音词/预算、owner深度和历史反例。内部另有等长异前缀
  拒绝测试。core all-target Clippy -D warnings、workspace fmt通过；54真实
  旧保存状态的3项精确manifest/request/五对象/authority/重开仍通过。旧fixture
  和Cargo.lock未刷新。Python compile/ruff/docs及hermetic744 passed+8既有
  strict xfailed（752执行）通过。本片未改JS/Tauri/正式writer，无新退出矩阵或
  原生IPC/跨平台结论。
- **下一断点是ADR-017 §8/§9的正式v5保存纵切**：显式启用/造词/增义项；
  实际parent/branch来源、全图ID累计/引用/深度重放、旧键优先/CAS/lease、
  跨支缺席typed gap、保存重开/恢复/真实退出，再接新应用关系和桌面作者任务。
  当前FormationPoint仅声明值，本片不验证实际DAG或全局保留ID，也不能保存
  扩展语言；ADR保持in-progress、持续goal active。三参考综合语法/教程、
  命名/场景、发行和真人证据仍保留在完整目标中。

## 2026-11-05 续作：词项/义项与形成时点的有界合同

- 上一轮属于progress：声音参数/预设/保存/桌面纵切已收口。本轮按PDP §22.9
  开始真正可扩充词汇，重读ADR-014和当前Lexeme/Meaning/范式/样例/回放；没有
  把旧20词字典换成另一张固定表，也未在Proposed阶段修改生产持久化语义。
- 实际阅读foma官方教程与GitHub组合代码例、HFST官方lexc/twolc例及CLDF
  Entry/Sense定义，并重新核对Lalox关系间缀/词根/意义未决段落。采用结构与
  表面分层、合法歧义保留、词项/义项分离；不引入第三方代码、词库或运行依赖。
  [ADR-017](./adr/ADR-017-extensible-lexicon-and-word-formation.md)收口独立
  身份、多义、显式材料复合、主语参与者名词化、真实句用、当前构词与历史词汇化、
  canonical base及显式v5升级；不替代ADR-014或宣称通用v3/完整语法已实现。
- 两个独立AI已建议接受修订设计。语言/形式/历史审阅
  `/root/lexical_formation_design_review`独立复用实际transform枚举9841条≤8步
  builtin序列，验证所限PL/na性质、ati→at/atim而非atm、a+pa形成先后的aba/
  apa及共享保守base的不同读音；另检验8条既有core句子，不冒称新API通过。
  身份/升级审阅`/root/impact_preview_independent_review`发现一项跨支缺席P2：
  A的已确认新Sense在B不存在时不能损坏全局workspace/canon或自动adopt。§8
  补source/confirmation/current head分开校验及typed gap，原反例已独立关闭。
  修订接受源SHA256为`b7b536…b282`，原字节在target/lexical-design-closure；
  ADR只作本地设计接受，生产实现仍not-started。
- `experiments/lexical-expansion`仅在隔离core副本注入test模块，复用真实私有
  transform，出生完整范式/词界/有序重复/零贡献/前缀/保守拼写等9项通过。
  首次运行遇workspace锁裁剪及缺少测试manifest；已用offline metadata保留
  生产锁的精确package/version/checksum并补齐manifest后重跑。曾尝试重新生成
  lock选择较新缓存包，被守卫拒绝，未改生产Cargo.lock。原型不含完整ID图、
  head可达性、LexicalMeaning分析或writer，不能用9项通过代替它们的实施验证。
- 在任何词汇v5生产改动前，当前Rust1.88 CLI实际捕获两profile共20个v4状态，
  采用当前elven/northern参数及CVCV根型，含canon/分支/音变/撤销/重新确认。
  新fixture `finite_pre_lexicon_bytes_v1.json` SHA256为
  `db14303ca125679f8cbc36475c266f03a8e0470a75309d82d52a66be16559e26`。
  准确脏源码及binary hash存target/pre-lexicon-contract，新增兼容用例连同旧
  14+20状态共54状态、3项精确manifest/request/五对象/authority/重开检查通过。
- 本轮最终scoped storage Clippy、workspace fmt及隔离runner Ruff通过；Python
  compile/ruff/docs与hermetic744 passed+8既有strict xfailed（752执行）通过。
  未改生产Rust内核/应用/桌面代码，未重跑或冒称通过v5 writer/退出矩阵。
- 下一断点为ADR-017 §10.3：先在Rust纯内核实现typed词项/义项和有形成时点的
  完整范式，复用原贡献与transform，加入未登记构词/真实句用/独立分析与教学
  例解；随后实现显式v5全图/保存/恢复和桌面。纯kernel和存储各审实际改动，
  不先搭完整通用registry框架，不把设计接受写成已有生产造词功能。持续goal
  active，三参考综合语法/教程、命名/场景、原生IPC/发行/真人证据仍在目标中。

## 2026-11-05 续作：声音配置进入桌面作者流程

- 前轮属于progress：已实现并独立接受v4保存及应用4/6投影，本轮按ADR-016 §7
  推进剩余参数目录与桌面任务。既有core/storage writer、格式与算法未改；
  不把上一片260项/384退出矩阵写成这一片重新执行。
- 新application creation模块及同名Tauri/stdio入口提供封闭无路径request/
  response.v1；从core查询实际语法必需音并读取typed特征。16音/五根型、整数
  权重、default参数和两个完整可编辑预设由Rust提供，无随机生成或第二writer。
  目录2项测试实际生成两profile×两个preset/default共6种配置并遍历完整范式，
  排除必需音拒绝；路径/override/重复/未知请求均拒绝。
- 桌面选择预设后传递实际参数；精确匹配标签，编辑变自定义。未勾选音不会
  悄悄补回；坏权重不回退legacy。预览/创建4、正式6写上下文、canon独立事实与
  分支继续原协议。旧档/默认仍是原路径，legacy不展示虚构的16音配置。
  打开恢复并锁定，关闭保留未完成草稿；metadata/报告迟到不覆盖当前项目。
- 本地application47项/8 suites、JS56项通过；workspace Clippy、最终app
  Clippy、fmt及locked Linux原生build通过。旧完整页面任务与新两profile各选
  elven/northern、改权重/排除音、冲突拒绝、确定性、实际保存后丢响应/重载/原
  请求重试、canon、音变影响、分支对照、重开/同版导出已实际通过，新48次Rust
  调用记录在target/sound-design-browser。桌面与390px截图实际查看；曾发现
  number input content-box越出网格，已border-box/三列修正并重截；分布表可
  键盘滚动。页面由真实Rust stdio驱动，不冒称Tauri IPC或真人可用性。
- `/root/impact_preview_independent_review`独立明确建议接受，范围内无开放P0–P3。
  其实际最终JS56/catalog2、两preset/profile48次真实Rust任务及旧全页面通过；
  外部真实页面反例验证metadata A→B/关闭迟到、preview成功/失败迟到、invalid
  草稿保留。另精确重建两份pre-sound v3冻结档案，经当前UI打开后全部文件字节/
  manifest hash不变；默认创建仍v1且无generation。15文件最终hash结束时复核
  未变，清单SHA256 `4f6387054862b71391fa3d3694aed25d5e01ebf7de63f264e97e7537f64f9524`，
  外部产物及范围在AI本地记录登记。下一片为PDP §22.9有界词项/义项、
  显式关系复合及派生，同片独立分析/读音/教学材料。持续goal active，三参考
  共同词汇/语法/教程、命名/场景、本地发行目标保持。

## 2026-11-05 续作：声音配置正式保存与应用投影

- 依ADR-016 §6/§7推进显式配置新根；先核对旧基线、语法实际贡献与版本轴，
  再实现RootSpec、依赖锁、图重放、存储发布和应用投影，最后检查真实退出/
  旧字节与独立AI反例。没有新增writer或迁移入口，桌面预设仍是下一片。
- 配置根采用command/ledger/manifest/authority.v4、dependencies.v2、history/
  proof wrapper.v3；缺失generation保留旧路径，显式null和旧格式夹带拒绝。
  后继显式expectedBranch（未分支时main）；v4不再暗示已有branch/canon。
  样例启用canon时才升v2，撤销不降级，完整非当前分支/ledger仍重放。
  旧key优先匹配原输入并返回原receipt/当前档案；参数和raw RNG证据持久保存。
- 应用增加封闭preview request/report.v4与formal response.v6，返回同一配置
  的实际计数/祖语/完整词句/手册及writeContext。投影失败保留保存回执、authority
  和写上下文；只读inspectCanon/compare/impact保留各自旧envelope及实际canon
  状态选择。旧响应不增空字段，查询/预览不写对象。
- 两profile配置保存集成4项、旧14+20状态精确字节2项、168个新真实进程退出
  场景通过。首次测试误将create/Attempting当作可清理的未发布状态，已修测试
  保持旧RecoveryRequired未知合同及现场，生产恢复逻辑未改。新应用3项集成及
  1项投影失败回执测试纳入application全量45项/7 suites通过。
- `/root/impact_preview_independent_review`独立接受core/storage范围：自建5项
  外部探针覆盖锁/参数/proof/RNG/非活跃修订篡改、重算authority后的旧版本伪装、
  全20个旧key及同head切支CAS；独立168退出矩阵222.01s实际通过，无开放P0–P3。
  原language审阅服务额度中断只记未接受，随后该独立代理另行完成应用投影复核：
  外部3项复合探针，2profile×初始拼写×canon/branch四组合共16状态，祖语直接
  对照真实保存根、音数从根和物化proof重计。外部response注入失败后真实submit/
  recover/原key重试4组合保留context/receipt；8种旧正式状态不增空字段；核对
  36个HEAD源/依赖文件编译旧binary，14组旧preview完整JSON逐字节相同。应用
  范围亦明确建议接受、无开放P0–P3，未把遗留计划或父代理通过当作独立结果。
- 最终完整workspace **260 passed、0 failed、29 suites**，含原216及新168共
  **384次真实进程退出**；workspace全target Clippy、fmt、locked Linux原生
  build、JS46及Python744 passed+8既有strict xfailed（752实际执行）通过。
  结束状态均实际收取exit0；源码hash、日志及SHA索引已归档
  `target/sound-design-persistence-closure/`，独立输入与具体范围记入既有AI记录。
- 本轮/tmp tmpfs满导致一次应用编译及一次独立矩阵环境失败；旧审阅产物完整
  移至target/review-archives并保留原/tmp路径符号链接，未删除证据。释放空间后
  重新执行受影响检查，不把ENOSPC当作产品反例或隐去失败。
- 下一断点仍是ADR-016 §7 creation-options、可编辑预设和薄桌面流程，创建前
  调整/预览、保存后恢复并锁定，沿原pending/CAS/恢复路径提交；本轮尚未交付
  配置语言桌面功能。§1.6/§22.9助动词/独立否定词及形式约束、三参考词汇/
  语法/教程、命名/场景和发行继续保留，总goal active。

## 2026-11-05 续作：声音配置进入唯一Rust内核

- 上一goal轮完成整数原型、20状态兼容基线和独立设计审阅，属于实际进展。
  ADR-016经两个独立AI明确建议接受后已注记Accepted。审阅输入`ffc840…b8d5`
  与实际结论记录在AI本地开发记录，未把设计接受当作产品交付。
- 原型7项测试通过，依赖固定到生产锁serde228/json150。算法与测试现已统一进
  `preview/sound_design.rs`及唯一Segment；临时Sound枚举/重复实现已删除，准确
  原型源码/锁/hash归档在`target/sound-design-adr/`，没有新增生产运行依赖。
- 实现16音、五根型、GCD归一整数质量/不放回抽样、新路径与4096预算、严格
  输入边界、完整词形禁音。语法要求取自同一grammatical_exponent定义，无隐藏
  旧随机生成；配置进入identity/proof.v3/utterance.v3，ancestor保留原根/配置。
  报告区分参数、20根计数、祖语/当前范式计数；手册含实际根型和完整形式例解。
  旧十二音/九音生成冻结，新四音在音频plan阶段明确unsupported_segment。
- 当前CLI真实捕获两profile共20个v1/v3保存状态，含确认/撤销/重新确认、分支和
  音变。`finite_pre_sound_bytes_v1.json` SHA256为
  `ee12c475ba4e24693d37eb1dd6341dde586e28608fd20dc6db0f6f4391a2e7ee`；
  `target/pre-sound-contract/`保留准确脏源码、binary hash和原项目。它与原14状态
  的manifest/request/五对象/authority精确字节回放已通过，旧24状态基线未刷新。
- 新集成覆盖2profile×五种单根型及混合型，每组4224个Meaning，共50688次生成，
  以完整表面分组校验独立分析的唯一/歧义结果。另检验禁音、祖语、音变、手册、
  音频拒绝和CV失去唯一元音时拒绝且不突变。曾误预期CV根的SVO独立ta会元音间
  浊化，已按真实词界修正测试：SOV绑定ta变化，SVO独立ta不变，未改规则迁就测试。
- `/root/canon_contract_language_review`独立实现复核接受当前pure-core范围，
  两项P2已修复并独立关闭：配置手册误写固定CVCV/音节CV；旧公开evolve引入
  新音后仍出只含旧定义的proof。现配置说明按实际根型且不推断音节；legacy
  对新域Replace目标无命中也拒绝，configured和旧域自定义规则保留。
  独立8组Rust探针、21120个Meaning、368个真实歧义表面、70235候选逐项质量/
  顺序、8条raw流与Python oracle、8组旧新report/manual/proof/utterance/WAV
  hash对照均通过。产物在`/tmp/telysta-core-sound-implementation-review/`。
  另一服务因额度中断原型代码复核，未伪记通过；未用作者自测替代上述独立结论。
- 作者最终core/application195项、23 suites通过；三个crate全target Clippy及
  fmt通过。Python compile/ruff/docs与hermetic744 passed、8既有strict xfailed
  （752项执行）通过。公开API边界修复后完整workspace **251 passed、0 failed、
  27 suites**，含原24状态及上述34状态基线和216次真实进程退出；workspace
  全target Clippy、locked原生build、JS46项通过。日志位于
  `/tmp/telysta-sound-kernel-{workspace-final,workspace-clippy,native-build,python,js}.log`。
  未宣称原生IPC/跨平台/听辨验证。
- **下一断点为ADR-016 §6/§7正式保存与产品流程**：RootSpec.generation的缺失/
  非空区分，v4 command/ledger/manifest、v3 history/proof wrapper、dependencies
  v2，全图/旧重试/恢复及崩溃验证；随后creation-options、预设、预览v4、正式
  response v6 writeContext与桌面恢复/锁定/保存。当前普通项目仍走旧创建协议，
  声音偏好尚未作为产品功能交付。持续goal active，三参考词汇/语法/教程、命名/
  场景和本地发行目标未缩减。

## 2026-11-04 续作：声音设计草案与语法维度澄清

- 上一goal轮完成C1/C2生产实现、真实页面任务和独立接受，是实际进展。当前
  转入PDP §22.8；新[ADR-016](./adr/ADR-016-author-sound-design.md)保持Proposed，
  尚未改生产RootSpec/生成器/writer。草案包含16音、五根型、可编辑预设、按组
  GCD归一的整数不放回分布、新RNG路径、完整词形硬约束，以及显式v4配置项目
  的版本/重放/客户端上下文边界；旧默认输出和字节须保留。
- 用户追问形态类型、独立否定词/助动词与SOV/SVO的关系。已重读现有grammar/
  history、Proposed ADR-014复杂realization及长期能力地图，并核对
  [WALS20](https://wals.info/chapter/20)、[21](https://wals.info/chapter/21)、
  [22](https://wals.info/chapter/22)、[81](https://wals.info/chapter/81)和
  [112](https://wals.info/chapter/112)。PDP新增§1.6：词序、词界/宿主、单一或
  累积表达、线性/非线性及范畴是否必需分开；不以整门语言的类型标签代替构式。
  独立语法词也属于语法表达；助动词支持还需主词汇动词形式/位置约束。
- 实际Rust1.88 stdio查询两profile各三例（肯定现在、否定现在、否定过去），共
  六例。断言两者Negation各占一个独立WordAnalysis且音段为N/U；SOV过去在词内
  ta，SVO过去为独立ta。输出保留在
  `target/grammar-typology-clarification/actual-kernel-examples.json`。没有把英语
  do-support、负助动词、双标记或非线性形态说成已实现，也不把nu说成否定后缀。
- ADR-016同步明确：m/i/t/a/n/u只来自当前所选语法的实际贡献，不是通用语言
  必需音；未来其他语法须重算约束。PDP §22.9补入真实助动词/否定构式及有界
  非线性机制的验收，不能靠再加固定词序模板满足用户要求。范畴不强制标记不等于
  任务要求的信息可静默丢弃；语境/构式承担也须有证据，否则gap/未决。
- 已请`/root/canon_contract_storage_review`与`/root/canon_contract_language_review`
  独立审阅实际ADR-016草案，分别检查版本/重放与模型/分布；尚无接受结论。
  下一动作是捕获真实前声音配置的v3 canon字节基线，完成隔离Rust候选及整数
  区间/预算/分布反例，再收口设计审阅后进入生产。持续goal仍active。

## 2026-11-04 续作：活跃确认的修改影响闭环

- 完成D5-C2：沿用Accepted ADR-015 §12的作者意图语义和原只读事务预览，不改变
  core/storage/持久化writer。无canon历史保留impact.v1原形状；有历史用impact.v2，
  分别比较不可变来源分析及所绑定的词项/Meaning，全部撤销时仍明确返回零项。
- 未决原拼写不猜词义或读音；关联Meaning使用每条确认自身的Meaning，独立分析
  生成表面，不受页面当前选句替换。关联词项比较真实裸词根，分别报告所有20个
  typed词项中的其他同音/同形伙伴；自身不变但伙伴新增/移除也算分析影响。合流不
  合并词项，保守拼写不覆盖实际读音，未命中规则不凭trace变化虚报表达变化。
- Rosé Pine界面与Markdown分别呈现来源与关联表达。客户端拒绝v2降级或遗漏确认区，
  仍把查看过的原请求交给原pending/CAS/恢复路径；确认/撤销即使不改语言head，
  也会改变authority并拒绝旧预览/提交。撤销日志仍留在正式项目，不列作活跃影响。
- 两名独立AI均无开放P0–P3 finding：`/root/canon_contract_language_review`以
  Rust1.88仓库外副本执行6个自写复合反例、4项Node VM/真实Rust bridge交互，
  形成25份查询证据；覆盖跨词类、自身不变、伙伴移除、位置分离、Meaning独立、
  撤销删除、all-revoked与旧v1形状。产物在
  `/tmp/telysta-d5c2-linguistic-review/`，冻结输入和逐份报告hash均记录。
  `/root/impact_preview_independent_review`独立运行application22、JS46、4组额外
  JS反例和最新Rust examples支持的两profile完整浏览器任务，另复现同head撤销/
  重新确认后的旧候选被拒绝；解析9份v1/4份v2导出，证据逐值等于原报告。
  产物在`/tmp/telysta-c2-independent-review-hd9reksp/`。未用作者自测替代接受。
- 协调者最终精确Rust1.88完整workspace **236 passed、0 failed、26 suites**，
  包含原14/24状态字节基线与216次真实进程退出。workspace全target Clippy
  `-D warnings`、fmt、locked原生桌面build、JS **46 passed**均通过。Python
  compile/ruff/docs与hermetic **744 passed、8既有strict xfailed**，752项实际
  执行，无新skip。Clippy指出新报告enum大小不均，已改Box后复跑；wire未改。
  Node20不支持`--test-isolation=none`，最终采用文档中的`node --test`命令。
- 重新构建examples后，实际页面完整两profile任务通过：三类确认→只读预览→
  字节相同导出→原请求提交→关闭重开→原确认不变。已检查桌面和390px确认影响
  截图；最终日志在`/tmp/telysta-canon-impact-{workspace,workspace-clippy,native-build,
  app,js,python,browser-final}.log`，项目/截图/调用在`target/finite-project-browser/`。
  这些不是原生窗口IPC/下载、跨平台或真实作者可用性认证。
- 下一片声音偏好已做源代码准备：读现有RootSpec/DependencyLock、固定根空间洗牌
  与ADR-013，以及[Lexifer声音定义](https://github.com/bbrk24/lexifer-ts/blob/master/docs/grammar.md)、
  [wordgen实现](https://github.com/bbrk24/lexifer-ts/blob/master/src/wordgen.ts)与
  [WeightedSelector](https://github.com/bbrk24/lexifer-ts/blob/master/src/WeightedSelector.ts)。
  借鉴参数化音段类/相对权重/词形规则的组织思路；Telysta仍须独立版本化整数分布、
  固定RNG路径和预算、完整语法词形约束验证，不能直接使用其Math.random或重试策略。
  本片没有引入第三方源码、运行时或词库，也没有实现声音偏好。
- **下一断点：PDP §22.8声音偏好与可编辑创作预设**。先给RootSpec/依赖锁/生成
  分布/物化证明的有界版本化设计和不写正式项目的原型，独立接受后再生产实现；
  明确祖语与后继目标、硬排除与软权重，完整词形及语法词素也须校验。随后落实
  §1.5/§22.9三参考共同要求的可扩充词汇/语法和同版教程，再推进命名/短场景与
  本地发行。持续goal保持active，不把此轮有限闭环当作最终产品完成。

## 2026-11-04 续作：作者确认闭环与三参考成品要求

- 用户的持续goal保持active，并明确允许独立审阅子代理。D5-C1先由
  `/root/canon_contract_storage_review`和`/root/canon_contract_language_review`
  独立接受ADR-015 §12设计，再实现生产写入。准确输入hash及原设计接受保留在
  `AI_LOCAL_DEVELOPMENT_V1.json`，没有回填成实现接受或修改历史blocked Gate。
- 实现来源绑定确认/撤销、不可复用CanonId、完整不可变来源快照、typed词项/Meaning
  意图、活跃来源删除保护。启用后的command/ledger/manifest v3、samples v2与
  history版本独立；旧键结果可重试，新写入不得降级。重开完整回放所有决定与分支。
  未决名字telysta/weiser仍未决，词项关联不等于赋予名字读音或新增词条。
- 客户端已通过实际Rust的查看来源→确认→重开→继续音变→撤销→重新确认与完整
  说明导出。两profile、390px与桌面截图已检查。读模型inspectCanon不写入，不
  隐式升级；确认沿用durable pending、幂等、CAS、恢复路径。程序性输入变化、
  迟到读取、同head更新及撤销后的v3路由均有反例覆盖。
- 本机精确Rust1.88完整workspace **234 passed**，all-targets Clippy `-D warnings`、
  fmt通过；JS **43 passed**；Python compile/ruff/docs和hermetic **744 passed、
  8既有strict xfailed**（752项实际执行）。14个前canon状态与原24状态精确字节
  基线通过。新增canon升级/追加/撤销96次真实进程退出，既有120次仍通过。
  日志在`/tmp/telysta-canon-{workspace-tests,workspace-clippy,python-check,browser}.log`。
- 独立代码复核：storage reviewer在`/tmp/telysta-canon-storage-review.y7z5dvm8/`
  验证HEAD产生的14状态基线、当前回放/身份/恢复，另做4组反例和canon后fork/select
  16次进程退出，无开放finding。`/root/impact_preview_independent_review`在
  `/tmp/telysta-canon-independent-review-uffo9nia/`运行20个application测试、43个JS
  测试、5个额外客户端反例及两profile真实页面任务；另复现撤销→删除来源→重开
  保留完整旧快照，无开放finding。两者均未认证原生IPC或实际作者可用性。
- 新机GTK/WebKit开发依赖已在用户工具目录以222个固定包payload恢复，未执行系统
  包安装脚本。`target/native-environment/`保留计划、包hash和wrapper；Rust1.88
  locked原生桌面build及完整workspace检查通过。这里只证明构建，原生IPC/下载
  仍未实跑。没有声称Windows/macOS、网络盘或断电保证。
- 按用户纠正，成品须综合**REON、Laloxv15《格物心语15》、Hymmnos教程及词典**。
  §1.5能力矩阵已纳入唯一产品计划：真实可扩充词汇/义项、生产性复合/派生、参与者/
  修饰/作用域/有界复句、可选情感表达、声音控制和同版本渐进教程。不是另加固定
  词序或只改手册排版。现内核16名词/4谓词及有限PL/PST/NEG不足以满足该要求。
- 已提取三PDF全部10/113/69页与词典XML，原始资料未改。协调者读REON全文及另两份
  相关章节，并检查REON p.2、Lalox p.18、Hymmnos p.28渲染。独立语言审阅检查
  额外章节/字形和32组当前内核组合，报告在
  `/tmp/telysta-reference-review-linguistic/review.md`；具体读取范围及源hash见报告，
  不把全量提取当作逐页视觉阅读。参考的专有魔法/文字/语义音节不是所有语言默认。
- **下一断点D5-C2**：把活跃确认绑定的词项/Meaning接入只读影响预览，原文与关联
  表达分开比较，仍不猜未知读音。随后按计划推进声音偏好、可扩充词汇/语法和
  同版教程，再完成命名/短场景、本地发行与真实作者任务。持续goal未完成。

## 2026-11-04 续作：保存前工作样例影响预览

- 从提交 `2a0784b` 的干净工作树接续。已阅读文档入口、当前计划/架构、换机断点、
  ADR-015和实际有限项目样例/事务/存储/应用/网页实现。D5-C1仍需新的确认身份与
  持久化合同；本片先完成D5-C2中可复用现有Accepted事务的工作样例影响流程，
  未把它当成canon确认、语言新能力或独立审阅接受。
- Rust application新增只读`previewChange`（request envelope v3、response v4、
  impact v1），从一次加载的authority快照运行既有`FiniteTransaction::apply`。
  仅音变追加/拼写修改且无sampleChanges；候选不发布对象或ledger。每条样例保留
  原文、来源和原分析，另列当前/候选结果；同一Meaning、独立surface分析、20个
  typed裸词根和完整分析证据一起导出。core/storage/持久化schema没有改动。
- Rosé Pine客户端新增预览→检查→确认保存。确认使用查看过的完整原请求，再进入
  既有持久pending/幂等/CAS/恢复流程；预览不落写意图。编辑、取消、关闭/重开使
  旧报告及导出失效；迟到成功/失败丢弃，程序性改值也在确认时重验。只读预览保留
  当前已保存句子的显示。原v1/v2响应不增加空impact字段。
- 作者代码审阅按形式反例/历时追踪检查，不冒充独立AI：失去分析仅记analysis变化，
  不伪报原文删除；no-hit规则不因trace/hash不同就虚报全部表达改变；保守拼写与
  实际音段分开，合流保留typed词项身份和ambiguous_surface。测试明确检验两profile
  原请求提交与候选head/state/样例结果相等，以及同head切支后旧候选被CAS拒绝。
- 查阅了[Terraform的before/after模型](https://github.com/hashicorp/terraform/blob/main/internal/plans/changes.go)
  和[执行时保留计划输入](https://github.com/hashicorp/terraform/blob/main/internal/terraform/context_apply.go)，
  用于本片查看候选后提交同一请求；另读[Lexurgy的SoundChanger实现](https://github.com/def-gthill/lexurgy/blob/master/core/src/main/kotlin/com/meamoria/lexurgy/sc/SoundChanger.kt)
  与[官方教程](https://github.com/def-gthill/lexurgy/blob/master/doc/source/sc-tutorial.rst)，
  核对中间结果、拼写阶段与逐词错误的表达方式。只借鉴边界/展示思路，未复制第三方
  源码、DSL、词库或引入运行依赖；本项目仍由既有Rust内核计算语言。
- 本机精确Rust1.88.0下core/storage/application **216 passed**（含doc tests与既有
  120次真实进程退出矩阵），三个crate的all-targets Clippy `-D warnings`及workspace
  fmt通过；JS **37 passed**。首次新测试把复数-mi误写为不受词末i删除影响，已修正
  预期为`kimum mat nu sutata`并完整复跑，不修改语言规则。初用本机stable1.99.1的
  Clippy命中旧代码新增lint，未为此改动无关核心；最终质量结论绑定1.88.0。
  Python compile/ruff/docs与hermetic全量 **744 passed、8既有strict xfailed**，
  752项实际执行；没有新增skip。依赖在新机重新安装，未改仓库锁文件。
- Node Playwright连接实际Rust stdio与当前页面，两profile创建→保存telysta/weiser/
  来源原文/Meaning→候选前后所有存档文件字节相同→编辑失效→同版Markdown导出→
  提交原请求→关闭重开→保守拼写/当前读音流程通过。390px无横向溢出；已看桌面与
  移动截图。新机缺CJK字形，已在用户字体目录安装本机验证字体并重拍，没有打包
  字体进产品。日志、调用、测试存档与截图保留在`target/d5-sample-impact/`。
  随后使用1.88.0构建的两个stdio examples运行仓库完整
  `scripts/check_finite_project_browser.py --chrome <本机Chromium>`，两profile的
  预览/原请求提交、分支、三方LCA/导出和失效任务全部通过；脚本每次修改均比较
  预览前后完整档案文件字节，并核对提交请求/候选head。完整任务产物保留在原
  `target/finite-project-browser/`，没有运行后置音频。
- 独立AI接受尚未执行，未改ADR状态或历史Gate结果；本轮不声称canon保护、真实
  作者试用、原生Tauri IPC/下载或跨平台发行已验证。新系统缺GTK/WebKit开发环境，
  未运行完整Tauri workspace构建。音频生产继续后置。
- **下一断点仍为D5-C1**：收口并独立审阅来源绑定、确认/撤销身份和必要兼容合同，
  实现原拼写/未决意义的显式作者确认与重开；随后将本片影响报告扩展到真实确认
  内容，再推进命名/短场景和发行。旧换机资料与先前完成证据见下一节，不重开旧Gate。

## 跨系统续作断点（2026-11-04）

本节保留换系统时的历史交接；最新进度与断点先读本文最上方的续作记录。
下面按日期排列的旧“下一步”只代表当时记录。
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
