# Telysta v3.0 · 视觉设计系统规范（`TELYSTA / CAMELLIA III.10`）

> **设计哲学**：100% 统一于 Telysta 官方原创品牌 **`TELYSTA / CAMELLIA (IDENTITY III.10)`**（与 `TelystaBlog` 的 `camellia.css`、`editorial-tokens.css`、`controls.css` 同源），以**温锁暖瓷浅色体系（Porcelain & Pearl）**为核心底色，搭配**深酒红 / 山茶红 / 花瓣粉**三阶品牌层级与现代克制的圆角、轻投影、线性图标与 60/30/10 空间节奏——彻底告别冷暗石墨拼贴，打造清澈、温润、适合连续数小时造语与阅读的旗舰桌面工作台。

---

## 一、官方品牌资产来源（已锁定 Commit `daa5f73`）

- **主站点仓**：`https://github.com/weiserTelysta/TelystaBlog`
  - 资产目录：`apps/desktop/public/brand/`（`Emblem.svg`、`Compact-Reverse.svg`、`favicon.svg`、`Telysta-Camellia-64.png`、`telysta-camellia-avatar.png`、`telysta-wordmark.woff2`）
  - 色板真源：`shared/browser/camellia.css` 与 `shared/browser/editorial-tokens.css`
- **使用映射**：
  - 应用图标与顶栏极小徽标 → `Emblem.svg` / `Telysta-Camellia-64.png`；
  - 欢迎启动台与出版物封面 → `Emblem.svg` + `telysta-wordmark.woff2`（`TelystaWordmark` 字体）+ 温润暖日光晕。

---

## 二、语义 Design Tokens（`tokens.css` · 唯一主主题 Camellia Daylight）

> **铁律**：所有 Svelte 业务组件严禁写死十六进制色值，一律引用语义 CSS 变量；所有状态必须同时以 **文字 + 几何形状 + 色彩** 三重表达，不单靠颜色传递语义。

| 语义 Token | Camellia III.10 色值 | 职责与 60/30/10 比例角色 |
|---|---|---|
| `--camellia-porcelain` / `--surface-canvas` | `#FCF7EF` | 60% 主画布、阅读底纸、编辑区背景 |
| `--camellia-pearl` / `--surface-mat` | `#FCF2E2` | 30% 左侧导航栏、次级衬底、表头、分组胶囊底 |
| `--surface-elevated` | `#FFFFFF` | 浮起卡片、表单输入、弹窗、右侧情境检查器 |
| `--surface-subtle` | `color-mix(in srgb, #FCF2E2 58%, #FFFFFF)` | 次级交互块、悬停底、代码与步骤条底 |
| `--hairline-subtle` | `oklch(89% 0.012 75)` | 极细暖调分割线与卡片描边 |
| `--hairline-strong` | `oklch(80% 0.014 74)` | 表单输入框、按钮、表头边界 |
| `--camellia-wine` / `--brand-fill` | `#700724` | 10% 主按钮底色、强品牌标题、当前活跃强调（配 `#FCF7EF` 亮字） |
| `--camellia-red` / `--brand-accent` | `#BC1036` | 焦点态、主按钮悬停、音变高亮下划线、活动色条 |
| `--camellia-shell` / `--brand-wash` | `#F3B6AA`（12%–34% 浅晕） | 选中胶囊底、列表项悬停、文内架空词柔焦锚点 |
| `--ink-primary` | `oklch(21% 0.012 56)` | 暖炭墨主正文（高对比度且不刺眼） |
| `--ink-secondary` | `oklch(38% 0.012 60)` | 次级正文、导航文字、表格副列 |
| `--ink-muted` | `oklch(49% 0.011 62)` | 辅助标签、历史修订号、空状态说明 |
| `--track-compare` | `#355F85` | 临时候选方案 `B`、借词参考层、待考状态 |
| `--status-warn` | `#A67213` | Canon 偏差预警、待复核标记、预算截断提醒 |
| `--status-danger` | `#B8293D` | 硬约束报错、时间循环拦截、写入失败 |
| `--status-ok` | `#2E7D46` | 磁盘写确认、校验通过、独立备份完整 |

---

## 三、全宽三栏 Studio 布局与交互原则

- **顶栏（`52px`）**：左侧品牌徽标 + 当前项目胶囊 + 磁盘确认徽章；右侧正式撤销/重做、方案 `A`/`B` 提示、`中文/EN` 切换与项目菜单（备份/出版/封存关闭），绝不在常驻侧栏塞裸路径输入框。
- **欢迎启动台（未打开项目时）**：暖瓷日光晕居中画幅 + 官方山茶徽标与手写体 Wordmark + 三张清晰入口卡（系统原生新建 `.telysta`、打开已有项目、一键体验双语 `Apa` 演示项目）。
- **全宽自适应三栏工作区（项目打开后）**：
  1. **左侧导航与实体大纲栏（`232px`，`#FCF2E2`）**：4 大清晰分区（故事与阅读 / 词典与义项 / 历史音变与规则向导 / 出版物 `E1` 与备份）+ 当前分区实体快速跳转列表。
  2. **中央流式主画布（`1fr`，`#FCF7EF`）**：根据分区充分利用宽度——规则页采用左勾选向导 + 右实时试词差异表，词典页采用全宽筛选表 + 快捷录入条，阅读页采用宽适正文编排 + 侧边关注例句。
  3. **右侧情境检查器（`320px`，可一键折叠，`#FFFFFF`）**：仅呈现当前选中实体的精准详情（词形绑定、Canon 校验、步进对应轨迹、会话与出版状态）。
- **交互质感**：圆角 `6px–10px`、微距暖投影、胶囊分段控制器替代原生浏览器蓝色 `radio`、自定义勾选芯片替代裸复选框、线性 SVG 图标替代原始字符、按压 `scale(0.98)` 触觉反馈。
