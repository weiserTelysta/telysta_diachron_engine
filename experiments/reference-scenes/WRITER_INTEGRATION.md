# ADR-018 保存接线笔记

这是依据当前实现记录的工程约束，不改Accepted ADR或PDP唯一执行队列。
baseline与私有reducer是最初准备阶段，不能单独作为保存功能验收。当前完整
v6有界writer已完成本地独立复核、旧126观测及960次真实退出（ADR-018 §12）；
下列为已经接入的工程不变量，后续应用继续消费同一路径。

- `FiniteProject::has_lexical_history()`已根据实际EnableLexicon语言revision判断，
  与全局reference格式、当前head激活及canon存在分别处理。
  workspace-first不能凭格式激活语言层，旧支新请求仍必须command6。
- 原`lexical_language/lexical_at`已改名为`lexical_component/at`并同步调用者；
  generic evaluate分派
  实际完整关系。v8完整投影前，旧应用须拒绝整个v6项目，含未激活的旧支。
- Registry资料前缀与语言head是两条历史轴。新source的Context快照由实际保存
  前缀派生；已有来源的current-language投影使用其原快照，不取当前编辑器或
  当前registry显示版本。typed canon比较规范语义Context，不比较显示修订。
- command6的Context命名pair按规范排序做语义摘要；重复pair拒绝。不同输入
  顺序不赋予选择优先级，原键重试不能因此另造意图。旧请求hash/旧来源字节
  路径保持；新SourceRecord的Some合同/快照进入完整source hash。
- 来源ID预留要统一扫全账本的SampleChange::Add和Scene NewSource，包括被删、
  非活跃支、已不在工作样例中的来源。UseExisting不mint；同次候选先派生所有
  新来源后解析复用，拒绝重复新声明。working/retained副本必须规范全等。
- 私有reducer的source builder/resolver是**内部接线边界**：它检查返回id/input/
  annotation及复用hash，不能证明head/language/dependencies/contract/原求值。
  正式聚合必须自行派生这些值并完整重放；不开放cached SourceRecord导入。
  独立探针已证明伪head/language可经测试callback进入私有值，这绝非正式验收。
- ReferenceCommit保留原transition并绑定实际before/after workspace root和
  activeBranch；首升parent root为显式null。旧回执及旧键准确重试继续优先，
  不把新ledger/authority自身hash放入回执形成环。
- manifest的第七root与所有对象、recovery2必须进同一preflight/发布/恢复图。
  首升history5/samples4外层改root但保留旧记录；Reference proof5只属于实际
  Reference head。旧base dependency lock和旧head证明仍原字节。
- loader继续从零按账本调用相同candidate builder，重建全图/registry/Scene/
  source/canon/receipt，逐前缀及最终对象全等。World修订/保留来源也须检查
  extension prefix，不能只检查最终可解析快照；active canon删除保护仍保留。
- 最终验证须含旧126状态、workspace-first及Enable-first、兄弟支mint/每head
  两代词与累计额度、source/intentContext分别求值、typed拒绝换义、资料改名、
  场景Context-only改行新source、删行/复用、旧source仍可重开/撤销，以及新
  root集的真实退出恢复/陈旧CAS/原请求重试。不得在退出矩阵运行中重编同一
  current_exe；全部终态观察后再收口。原生IPC/掉电/跨平台仍另取证。
