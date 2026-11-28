# Telysta Diachron Engine

[English README](./README.md)

Telysta 是面向架空世界创作者的离线语言工作台。你可以从种子生成祖语，为角色造句，
再用可追溯的音变规则发展后继语言。Linux 桌面工作台目前处于工程 Alpha 阶段。

## 试用桌面工作台

按 Linux 发行版安装所需系统依赖，再在仓库根目录运行以下命令。
[Tauri 系统依赖](./docs/DEVELOPMENT_SETUP.md#3-rust-与-tauri-工具链)

```bash
rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
cargo +1.88.0 run -p telysta-desktop --locked
```

1. 从首页选择「开始创作」。依次选语法、填种子、选声音、写例句，再看结果。种子默认为 1，输入 0 则随机选一个编号供之后复现。
2. 在结果页直接导出手册，或点击「保存并继续创作」，填写本地目录，再点击「保存并打开档案」。词汇、演化、文本分析和手册还可通过选页查看。下次可在首页从最近档案重开。
3. 在已打开的档案里选择所需页面。「演化」可预览音变或拼写修改，再确认保存，也可管理分支。「档案」里的名字与场景入口支持启用词汇和指称层，添加专名、关联角色、保存短场景并导出对应修订的手册。

新创作默认使用「多样词根」，允许词尾辅音和词中辅音连缀。选「经典词根」可复现固定
CVCV 的旧示例。「词汇」页显示实际构型分布。C 代表辅音，V 代表元音。
打开「高级声音参数」可分别修改音素和词根构型，试算实际分布后再应用。
当前音库有 11 个辅音和 5 个元音，基础合成试听覆盖其中 12 个。
[声音设计入门](./apps/desktop/README.md#try-the-language-preview)

当前支持有限范围的组句和分析。你可以选择 SOV 黏着型或 SVO 分析型方案，调整声音偏好，
查看从该语言推导的实际词句读音。Debian 13 已可构建 Alpha 安装包候选，安装后的恢复和作者试用仍待验收。[打包说明](./docs/DEVELOPMENT_SETUP.md#构建-debian-alpha-安装包)
项目写入与恢复目前支持 Linux。[桌面指南](./apps/desktop/README.md) · [产品执行计划](./docs/PRODUCT_DEVELOPMENT_PLAN.md) · [验证记录](./docs/WORK_LOG.md)

### 在终端运行 Rust 示例

```bash
cargo +1.88.0 run -p telysta-core --example language_preview --locked -- 42
cargo +1.88.0 run -p telysta-core --example reference_tutorial --locked -- svo conservative manual
```

两条命令分别输出生成语言的 Markdown 手册和专名、指称与短场景的教程。可在命令末尾添加
`> language.md` 保存输出。

## 核心架构

Rust 负责音系、语法、生成、分析与持久化历史。Tauri 提供桌面操作并调用 Rust 应用服务。
Python 保留旧引擎和研究工具。Rust 桌面工作流无需 Python 或 API key。
[当前架构](./docs/architecture/CURRENT.md) · [ADR-006](./docs/adr/ADR-006-rust-native-core-python-research-bridge.md)

## 仓库结构

- `crates/` — Rust 生产核心与项目存储
- `apps/desktop/` — Tauri 桌面外壳与静态 Webview
- `app/` — Python legacy 基线与研究实现
- `data/` — 语言数据、语法化路径、预设
- `docs/` — 架构与开发文档
- `tests/` — 单元与集成测试
- `main.py` — 旧引擎研究 CLI
- `streamlit_app.py` — 旧引擎研究界面

## 本地检查

```bash
cargo +1.88.0 fmt --all --check
cargo +1.88.0 test --workspace --locked
cargo +1.88.0 clippy --workspace --all-targets --locked -- -D warnings
cargo +1.88.0 build -p telysta-desktop --locked
node --test apps/desktop/tests/*.test.cjs
```

Workspace 命令需要 Tauri 的系统依赖。开发指南还列出了仅运行 Rust 核心检查的方法、浏览器
作者流程检查及 Python 研究环境配置。[开发环境与质量检查](./docs/DEVELOPMENT_SETUP.md)

## 旧引擎研究工具

安装锁定的 Python 依赖并激活项目虚拟环境后，可运行旧引擎的命令行或 Streamlit 界面。
[Python 环境](./docs/DEVELOPMENT_SETUP.md) · [旧引擎回放覆盖账本](./docs/LEGACY_EVENT_COVERAGE.md)

```bash
python main.py
python -m streamlit run streamlit_app.py
```

## 项目文档

- [G0A 历史证据摘要](./docs/STATUS.md)
- [文档索引](./docs/README.md)
- [产品开发执行计划](./docs/PRODUCT_DEVELOPMENT_PLAN.md)
- [专业语言模拟器实施总计划](./docs/LANGUAGE_SIMULATOR_PLAN.md)
- [开发环境与质量检查](./docs/DEVELOPMENT_SETUP.md)
- [Rust 原生生产核心与 Python 研究桥接](./docs/adr/ADR-006-rust-native-core-python-research-bridge.md)
- [社区驱动的语言模拟架构](./docs/adr/ADR-005-community-driven-language-simulation.md)
- [代码与模块清理计划](./docs/CLEANUP_PLAN.md)
- [规则系统与语言质量计划](./docs/RULE_QUALITY_PLAN.md)

## 许可证

MIT（见 `pyproject.toml` 元数据）。
