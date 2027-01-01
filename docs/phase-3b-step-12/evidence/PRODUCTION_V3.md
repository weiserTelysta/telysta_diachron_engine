# 门禁 1 后的生产流程核查与 1201-R 对照

基线 `090c616`。本地七项通过，Rust 92 项、前端 79 项。[三端 CI](https://github.com/weiserTelysta/telysta_diachron_engine/actions/runs/53108854082) 已完成，适用审阅中“目前的工作大部分能够通过验收的话，继续顺着我们的蓝图和计划，向前推进我们的项目”的要求。本次据此继续现有生产线的可回退工作。前置历史见[修复复验](GATE1_RECHECK.md)。

## 1201-R 的实施口径

- 延续 [ADR-0001 R1](../../ADR-0001-storage-v4-migration.md)。新版迁移只在隔离副本上执行，旧项目留在原位，目标并列。v4 采用固定 `0x544C5953` 和扩展清单。候选保留原基点、过期状态和旧证据，新凭据另取。规则按旧 ID 有效顺序映射，重排不换身份，无法确定的历史不猜。只允许在 1204e 统一启用完整 v4。
- 当前 v3 旧写入者风险仍在。按可回退范围推进文稿定位、存储探测与备份，冻结上版 `090c616` 作为独立对照。保留旧客户端 `8873a49` 回存反例。用户没有单独签署整个 ADR、A08、F08 或 v4 激活。旧计划中的授权示例不计签名。本轮不触碰受保护区、作者项目、黄金预期、格式版本或发布物。
- 对应技术边界为 A04、3BR04/08、1202a–c 的 v3 路径。旧版阅读器复建与实测分别登记。临时工作不代替正式转换演习。

## 行为、反例与影响范围

作者修改正文后应能把失去定位的关注词重新指回原句，核对设定，备份并在另一位置重开。显式确认前不改变词义、出现身份、关注基线或已出版卷。

1. C08/C15/C22/C23。两处同名且身份不同，前缀插入非 BMP 字符后两者均失位。删除后只剩另一处已占用位置。正文已改而提交仍用旧修订号。入口为 WriterView、App 检查器、inlineSpans、既有 commit_operation → AppSession → ProjectStore，涉及 occurrences、revisions、operation_receipts 和撤销栈。无需新 DTO、表或迁移。关联设定、关注、E1、双语上手指南和输入法边界同验。
2. C13/C16/C19。备份目标就是项目、存在同名临时文件或旁文件、同秒两次写入、最后提交仅在 WAL。入口为 App 顶栏、export_backup、AppSession::export_backup、ProjectStore::export_standalone_backup、read_summary，覆盖独立恢复、锁、错误本地化与双语手册。模块移动和行为改变分开提交。
3. R10/R14。WAL 中页一和提交帧分离、未提交尾帧、更高版本藏在 WAL、不可读日志、外来 SQLite。入口为 schema、ProjectStore::open、SingleWriterLock、AppSession::open_project 与诊断。读取预算随页大小变化。原始数据库和旁文件在拒开前后对照。
