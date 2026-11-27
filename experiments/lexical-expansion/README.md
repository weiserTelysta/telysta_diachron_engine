# ADR-017 形成时点原型归档

2026-11-05 的隔离原型已由生产纯内核替代。本目录不再维护另一份构词/范式
算法；旧 `probe.rs`、`run_probe.py`、锁文件、9项结果及subject原字节保存在
本地 `target/lexical-design-closure/prototype/`，原hash见
[当轮证据](../../docs/evidence/AI_LOCAL_DEVELOPMENT_V1.json)的
`extensible_lexicon_design`记录。该原型只在隔离core副本运行，不是项目writer。

当前实现：[Rust lexical kernel](../../crates/telysta-core/src/preview/lexical/mod.rs)；
验证：[生产集成测试](../../crates/telysta-core/tests/lexical_kernel.rs)。

运行真实内核生成SVO保守拼写手册（纯内存示例，不保存语言项目）：

```sh
cargo +1.88.0 run --locked -p telysta-core --example lexical_tutorial -- svo conservative
```

参数也支持 `sov phonemic`、`sov conservative`、`svo phonemic`。
正式v5保存/重放/恢复和桌面造词仍待后续交付；本目录的历史设计验证不代表它们通过。
