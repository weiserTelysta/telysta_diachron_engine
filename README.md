# Telysta Diachron Engine

[中文说明 (Chinese)](./README_zh.md)

Telysta is an offline desktop workbench for creating languages for fictional worlds.
Generate an ancestral language from a seed, compose sentences for characters, and apply
traceable sound changes as the language branches. The Linux workbench is an engineering alpha.

## Try the desktop workbench

Install the Tauri system dependencies for your Linux distribution, then run from the
repository root. [Tauri system dependencies](./docs/DEVELOPMENT_SETUP.md#3-rust-与-tauri-工具链)

```bash
rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
cargo +1.88.0 run -p telysta-desktop --locked
```

1. Select **开始创作** to choose a voice and grammar, compose a statement or yes/no question, and export the result. You can step back to edit your choices or start over.
2. Browse the result by page or choose **保存祖语设置** to create a project in a new local folder. Reopen it from the home screen. Use **演化** to preview and save changes to sounds or spelling.
3. Open the names and scenes workspace and enter a reason for the edits. Enable the lexicon and reference layers, add a name, link it to a character, and save a short scene. Fork a descendant branch, compare it with the ancestor, and export the language manual for the selected revision.

The current grammar covers bounded sentence construction and analysis. It includes an
agglutinative SOV and an analytic SVO profile, editable sound preferences, and actual
pronunciation derived from the selected language. Debian 13 has a buildable Alpha package
candidate. Clean installation, installed-project recovery, and author testing remain on the roadmap.
Project writes and recovery
are enabled on Linux. [Desktop guide](./apps/desktop/README.md) · [Product plan](./docs/PRODUCT_DEVELOPMENT_PLAN.md) · [Verification history](./docs/WORK_LOG.md)

### Try the Rust examples without a GUI

```bash
cargo +1.88.0 run -p telysta-core --example language_preview --locked -- 42
cargo +1.88.0 run -p telysta-core --example reference_tutorial --locked -- svo conservative manual
```

These commands print Markdown for a generated language and a names-and-scenes tutorial,
respectively. Append a shell redirection such as `> language.md` to save the output.

## Core architecture

Rust owns phonology, grammar, generation, analysis, and durable project history. Tauri
hosts the desktop workflow and calls the Rust application service. Python houses the
legacy engine and research tools. The Rust desktop workflow runs without Python or an API
key. [Current Architecture](./docs/architecture/CURRENT.md) · [ADR-006](./docs/adr/ADR-006-rust-native-core-python-research-bridge.md)

## Repository layout

- `crates/` — Rust production core and project storage
- `apps/desktop/` — Tauri desktop shell and static webview
- `app/` — Python legacy baseline and research implementation
- `data/` — linguistic datasets, pathways, and presets
- `docs/` — development architecture and design documentation
- `tests/` — unit and integration tests
- `main.py` — legacy research CLI
- `streamlit_app.py` — legacy research UI

## Local checks

```bash
cargo +1.88.0 fmt --all --check
cargo +1.88.0 test --workspace --locked
cargo +1.88.0 clippy --workspace --all-targets --locked -- -D warnings
cargo +1.88.0 build -p telysta-desktop --locked
node --test apps/desktop/tests/*.test.cjs
```

The workspace commands use the native Tauri dependencies. The development guide also
covers headless Rust checks, browser workflow tests, and the Python research setup.
[Development setup and quality checks](./docs/DEVELOPMENT_SETUP.md)

## Legacy research tools

Install the locked Python dependencies and activate the project virtual environment to
run the legacy CLI or Streamlit UI. [Python setup](./docs/DEVELOPMENT_SETUP.md) · [Legacy replay coverage](./docs/LEGACY_EVENT_COVERAGE.md)

```bash
python main.py
python -m streamlit run streamlit_app.py
```

## Project documentation

- [Historical G0A evidence summary](./docs/STATUS.md)
- [Documentation Index](./docs/README.md)
- [Product Development Execution Plan](./docs/PRODUCT_DEVELOPMENT_PLAN.md)
- [Professional Language Simulator Implementation Plan](./docs/LANGUAGE_SIMULATOR_PLAN.md)
- [Development Setup and Quality Checks](./docs/DEVELOPMENT_SETUP.md)
- [Rust-native Core + Python Research Bridge ADR](./docs/adr/ADR-006-rust-native-core-python-research-bridge.md)
- [Community-driven Simulation Architecture](./docs/adr/ADR-005-community-driven-language-simulation.md)
- [Cleanup Plan](./docs/CLEANUP_PLAN.md)
- [Rule and Language Quality Plan](./docs/RULE_QUALITY_PLAN.md)

## License

MIT (see `pyproject.toml` metadata).
