# Telysta v3.0 · 视觉设计系统规范（`TELYSTA / CAMELLIA`）

> **设计哲学**：借鉴专业音频工作台的**哑光深石墨层级、`1px` 极细分割与高信息密度精密仪表感**，深度融合 Telysta 独立原创品牌 **`TELYSTA / CAMELLIA (IDENTITY III.10)`** 的山茶红与暖象牙美学——打造 100% 原创、克制、耐看的旗舰开源造语工作台与阅读器。

---

## 一、官方品牌资产来源（F01/F07 导入并锁定 Commit）

- **主站点仓**：`https://github.com/weiserTelysta/TelystaBlog`
  - 资产目录：`public/brand/`（`Emblem.svg`、`Compact-Reverse.svg`、`favicon.svg`、`Telysta-Camellia-*.png`、`telysta-camellia-avatar.png`、`telysta-wordmark.woff2`）
  - 色板参考：`camellia.css`
- **统一品牌包**：`https://github.com/weiserTelysta/weiser-brand-kit`（`weiser-brand-kit/telysta/`）
- **使用映射**：
  - 应用图标（`.icns` / `.ico` / `.png`）与顶栏极小徽标 → `02 / COMPACT` 山茶花徽标（`Emblem.svg` / `Compact-Reverse.svg`）；
  - 欢迎页、关于弹窗与导出《语言宝典》封面 → `01 / HORIZONTAL` 或主插画 + `telysta-wordmark.woff2`。

---

## 二、语义 Design Tokens（`tokens.css`）

> **铁律**：所有 Svelte 业务组件严禁写死十六进制色值，一律引用下列语义 CSS 变量；所有状态必须同时以 **文字 + 形状 + 色彩** 三重表达，不单靠颜色传递语义。

| 语义 Token | 暗色精密工作台（默认） | 山茶典籍阅读画布（可选局部切换 & 打印导出） | 职责说明 |
|---|---|---|---|
| `--surface-void` | `#16171A` | `#F4ECDF` | 最底层窗口槽、分割缝、轨道槽 |
| `--surface-canvas` | `#1E1F22` | `#FCF7EF`（官方瓷白） | 主画布、阅读器正文背景 |
| `--surface-panel` | `#24262A` | `#FCF2E2`（官方暖象牙） | 顶栏、右侧 Inspector、侧栏表头 |
| `--surface-elevated` | `#2C2F35` | `#FFFFFF` | 折叠卡片、弹窗、下拉菜单 |
| `--hairline-subtle` | `#363940` | `#E4D7C5` | `1px` 锐利边框与网格分割线 |
| `--brand-fill` | `#700724`（深酒红） | `#700724` | 活跃胶囊、主选中块底色（配 `#FCF7EF` 亮字） |
| `--brand-accent` | `#BC1036`（山茶红） | `#BC1036` | 活跃轨道左色条、主按钮、激活态边框 |
| `--brand-ink` | `#F3B6AA`（花瓣粉） / `#E85D7A` | `#700724` | 暗色背景 WCAG AA 可读高亮文字与词锚点极细虚下划线 |
| `--track-compare` | `#4E7FA8`（钢蓝） | `#355F85` | 对比分支、临时候选 `B`、借词参考层 |
| `--status-warn` | `#D9A441`（琥珀） | `#A67213` | Canon 偏差预警、待复核标记、预算截断提醒 |
| `--status-danger` | `#D95B5B`（珊瑚红） | `#B8293D` | 硬约束报错、循环拦截、写入失败 |
| `--status-ok` | `#62B26F`（稳重绿） | `#2E7D46` | 校验通过、备份完整（仅完全检查通过时使用） |
| `--ink-primary` | `#E6E7EA` | `#24181B` | 主正文与词表文字 |
| `--ink-muted` | `#9095A0` | `#6E5A5F` | 辅助标签、历史编号、微标说明 |

---

## 三、布局结构与分阶段组件边界

### 双入口统一骨架
- **顶栏（`44px`）**：当前项目/变体/阶段胶囊、保存状态指示（仅写盘确认后显“已保存”）、正式/候选切换与快捷导出。
- **双视角入口**（经最右侧 `42px` 垂直图标栏一键切换，零重载）：
  - **写作者视角（故事与阅读）**：正文/名录画布 + 关注例句栏 + 右侧词条/词源/Canon 检查器；
  - **造语师视角（语言与演化）**：音系与拼写 + 历史阶段/规则预览 + 词典/同源矩阵 + 即时试词草稿本。
- **阅读器排版规范**：正文行高 `1.75–1.85`、单栏最佳行宽 `60–68ch`、架空词锚点用极细花瓣粉/钢蓝虚下划线（悬停或键盘聚焦温和点亮，绝不用刺眼代码高亮毁掉阅读沉浸感）；支持局部切换为**山茶暖象牙阅读画布**。

### 组件演进纪律（拒绝 M0 过度造轮子）
- **M0（`F07`）仅交付原子基础件**：`tokens.css`、字体栈（Charis SIL / JetBrains Mono 回退）、按钮、输入框、下拉框、弹窗、焦点环、状态徽章（文字+形状）、分割条、以及**三端纯键盘 + 中文/IPA 组合输入法实测验收**。
- **M0.5 / M1a 随真实业务共成长**：`ReaderCanvas`、`TokenPopover`、`WatchedPassagesPanel`、`VirtualLexiconTable`、`ScratchpadPanel`、`BranchTrackStrip`、`RuleStepDebugger`。
- **明确延后**：`RotaryKnob`、`XYControlPad` 等声学拟态控件一律推迟到 M2+ 语音模块实际需要时再建。
