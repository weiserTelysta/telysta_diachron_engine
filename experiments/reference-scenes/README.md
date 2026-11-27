# ADR-018 名字、个体与短场景原型

这是不写正式状态的Rust反例原型，配合
[ADR-018](../../docs/adr/ADR-018-names-reference-and-short-scenes.md)。原型执行时为
Proposed，之后有界设计独立接受；原始冻结输入及失败/成功日志分别保留。
runner复制当前core到新建target目录，只在副本的lexical/query测试子模块接入
probe，复用真实语法贡献、完整名词路径和transform。生产源码、Cargo.lock、
fixtures和项目writer不修改，没有报告/缓存导入正式语言的能力。

```sh
.venv/bin/python -I experiments/reference-scenes/run_probe.py
```

原型验证独立专名词形、上下文命名关联、角色指称、真实SOV/SVO词界、独立读法、
形成前后及限制；它不是完整Scene writer、项目DAG、v6保存、应用或桌面实现。
world资料/Context只作纯输入，来源位置只是声明，不能自证可达性/历史所有权。
没有加入音频或通用文学翻译。运行结果及subject原字节写在新建target子目录。

生产纯内核已在`core::preview::lexical::reference`实现；正式Scene/v6 writer
随后按ADR-018 §12完成有界本地验证，完整应用/桌面继续接入。
可运行真实双角色台词/同版教学篇，以下名字和代词音段是显式示例参数：

```sh
cargo +1.88.0 run --locked --offline -p telysta-core --example reference_tutorial -- svo conservative manual
cargo +1.88.0 run --locked --offline -p telysta-core --example reference_tutorial -- sov phonemic json
```

实现研究读取了MeCab原仓库的
[tokenizer候选链](https://github.com/taku910/mecab/blob/master/mecab/src/tokenizer.cpp)
和[lattice示例](https://github.com/taku910/mecab/blob/master/mecab/example/example_lattice.cpp)。
采用的思想是同一位置保留多个结构候选，不因拼写相同而覆盖身份；我们的有限
句法继续由现有Rust贡献提供，明确歧义，不采用概率最佳路径，也未复制其代码/
词典或引入该运行时。该工程借鉴不证明类型学覆盖或语言自然度。

正式保存最初先用`cfg(test)`私有workspace reducer验证资料、Context、Scene/
Line与保留来源；该阶段接受不包含正式writer。后续同一模型已接FiniteProject/
ledger/manifest/Reference head/source/canon，由内部实际source builder及全账本
重放派生证据，不允许导入缓存记录。完整v6有界实施两路独立建议接受，旧126
观测、348个不同Rust项及960次真实退出已通过（分开运行），见ADR §12/WORK_LOG。

可运行实际保存、创造名字、两角色台词、资料改名/确认/演变与精确重开的例子：

```sh
cargo +1.88.0 run --locked -p telysta-storage --example reference_project -- NEW_PROJECT_DIR svo
```

应用原Context/完整关系的准备模块已移入生产应用，临时副本及runner退役，
原字节/执行记录保留在target/reference-application-prep。当前完整read6/
response8实现已接入，独立实施审阅仍待完成；实际检查入口：

```sh
cargo +1.88.0 test --locked -p telysta-application --all-targets
```

实现与边界见[完整应用接口](../../docs/architecture/FINITE_REFERENCE_APPLICATION.md)。
旧准备片的两个反例不充作完整v8、场景界面、原生IPC或自然度验收。

变更前捕获工具：

```sh
.venv/bin/python -I experiments/reference-scenes/capture_pre_reference.py
```

它在隔离副本使用精确Rust1.88和生产锁中的依赖版本，调用真实存储接口创建、
保存、重开四个项目，捕获72状态的manifest、五对象、来源hash及原回执。
冻结fixture为`crates/telysta-core/tests/fixtures/finite_pre_reference_bytes_v1.json`；
运行记录及原实现75输入在target/reference-storage-closure保留。之后的测试只
消费冻结期望，不从待测新实现刷新它；重复历史捕获应使用保存的pre-v6-source。

本片同时读取Gitoxide原仓库的
[事务约束](https://github.com/GitoxideLabs/gitoxide/blob/main/gix-ref/src/transaction/mod.rs)
及[锁内校验](https://github.com/GitoxideLabs/gitoxide/blob/main/gix-ref/src/store/file/transaction/prepare.rs)。
借鉴的是创建/已存在/精确旧值匹配的不同前置条件，以及在锁内核对实际旧值；
本项目仍用已有lease/authority CAS和单manifest发布点，不复制其源码或引入依赖。
