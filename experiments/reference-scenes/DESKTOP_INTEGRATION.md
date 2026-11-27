# ADR-018 桌面交付实施片

范围：消费正式 read6/response8 及唯一 Rust writer，不更改持久化语义。全局 WIP=1，
接续同一命名/指称/场景交付；应用134项冻结实施已获独立接受（ADR-018 §13），
桌面片不继承应用接受，另取实际浏览器与独立实施证据。

## 作者任务与接线

1. 从已有档案只读进入完整工作区，不隐式启用语言层。显式预览/确认启用词汇、
   Reference 及可选角色词对；当前旧支无层和全局格式6分别显示。
2. 普通名词/新义项、复合/派生、专名和世界个体分别编辑。身份由Rust草稿派生，
   显示同名项目时提供定义及目录位置；不从显示标签推导ID或语言类型。
3. 独立编辑Context的说话者/受话者和多对多名字关联；普通名词/名字/角色句用、
   原文分析均使用完整关系。生成成功不等于唯一分析，名字选择不暗中补语境关联。
4. 场景行捕获实际typed输入及语境；调整行序、保留旧来源、同Line换输入/语境
   使用新source ID。当前场景及指定历史修订分开，删当前行不删除旧来源。
5. 来源原语境、当前原输入分析、作者独立意图分别呈现；typed来源只确认原意图，
   raw来源可显式选择当前独立意图；撤销保留历史。
6. 所有修改经过完整候选影响并提交同一请求；复用已有持久pending、恢复及准确
   重试。字段变化、切项目、资料authority变化和迟到读响应使候选/导出失效。
7. 同一输入对照实际当前/另一支/LCA；缺名字/层保留gap；导出Rust正式同版手册。

## 验证与接受范围

- JS验证传输及界面状态；真实Rust浏览器任务覆盖两个profile及两拼写组合。
- 检查同名可辨、原Context A/intent B、改资料、语境更改新来源、删行保留历史、
  旧分支缺名字/层、完整同形伙伴与真正句子歧义、只读候选不写、旧请求重试。
- 持久未知结果真实写入后丢响应/页面重载准确重试，检查没有重复提交。
- 手册下载字节与同次Rust响应一致；脚本不实现生成、分析、词形或ID算法。
- 冻结实际最终桌面输入并取得独立实施审阅；不把当前应用审阅、Chromium桥接
  或Linux编译称为完整桌面、原生IPC/下载、跨平台或真人体验接受。

## 实际开源代码阅读

2026-11-07阅读Yarn Spinner的
[Dialogue.Line](https://github.com/YarnSpinnerTool/YarnSpinner/blob/bf84f299173e34afdb9f69038a3e0d2fd3034532/YarnSpinner/Dialogue.cs)
与[VirtualMachine的RunLine分支](https://github.com/YarnSpinnerTool/YarnSpinner/blob/bf84f299173e34afdb9f69038a3e0d2fd3034532/YarnSpinner/VirtualMachine.cs)：
虚拟机向展示端传行ID与替换值，展示文本按ID查找；其
[官方metadata说明](https://docs.yarnspinner.dev/write-yarn-scripts/advanced-scripting/tags-metadata)
也把行身份与其他标签分开。本片借鉴身份与展示分离的实现方式，继续按ADR-018
保留Line身份、通过新Source记录输入/语境修订，不按行序或显示文字重建身份。
后者是本项目合同，不声称Yarn本身具有Telysta的语境/意图与历史语义。MIT源文件
只留在target/reference-desktop-research作为阅读证据，未复制为生产实现或依赖。
