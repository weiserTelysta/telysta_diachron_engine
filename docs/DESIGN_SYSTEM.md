# Telysta v3.0 · 视觉设计系统规范（`TELYSTA / CAMELLIA III.10`）

> **设计哲学**：100% 统一于 Telysta 官方原创品牌 **`TELYSTA / CAMELLIA (IDENTITY III.10)`**（与 `TelystaBlog` 的 `camellia.css`、`editorial-tokens.css`、`controls.css` 同源），以**温锁暖瓷浅色体系（Porcelain & Pearl）**为核心底色，搭配**深酒红 / 山茶红 / 花瓣粉**三阶品牌层级与现代克制的圆角、轻投影、线性图标与 60/30/10 空间节奏——彻底告别冷暗石墨拼贴，打造清澈、温润、适合连续数小时造语与阅读的旗舰桌面工作台。

---

## 造语台与词典的现行交互

- 预设选择框和应用按钮同为 36 px。收起时展示名称、音库规模和单箭头。展开时分行显示听感特征，勾号表示当前选中项。选择只更新预览，应用写入草稿，保存才生成修订。
- 造语台在 700 px 以上内容区并列显示音系与生成操作。形态试演打开时，1280 px 及以上窗口的检查器可扩到 364–460 px，选项换行。其余视图沿用下方基准尺寸。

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
- **全宽自适应三栏工作区与宽屏舒展策略**：
  - **窗口尺寸底线与默认展开**：`minWidth: 1080 × minHeight: 700` 逻辑像素；首次启动按当前显示器可用工作区自适应（上限 `1440 × 900` 并居中），支持任意放大与最大化至 1080p / 2K / 4K；退出时记住上次未最大化尺寸、位置及最大化状态，再次启动自动夹紧到当前显示器可用区防止外接屏拔除后飞屏。
  - **三档界面缩放**：顶栏提供紧凑 `95%` / 标准 `100%` / 宽松 `110%` 三档缩放（支持 `Cmd/Ctrl +`/`-`/`0` 快捷键并跨会话保留），原生桌面端走 Tauri WebView 缩放以保持清晰字阶与无损固定定位。
  - **混合弹性布局**：
    1. **左侧导航与实体大纲栏（`204px / 228px / 244px`，`#FCF2E2`）**：5 大清晰工作区（造语台 / 词典 / 音变 / 文稿 / 版本）+ 当前分区实体大纲。
    2. **中央流式主画布（`1fr`，`#FCF7EF`）**：词典表、音变对照表与造语台随大屏铺满展示更多列与步进轨迹；文稿与版本固化阅览正文锁舒适阅读行宽（`max-width: 72ch`），把多余宽屏空间让给侧栏与对照表。
    3. **右侧情境检查器（`300px / 344px`，按需出现，`#FFFFFF`）**：窗口宽度 `≥ 1280px` 时并排常驻停靠；`1080–1279px` 自动切换为右侧覆盖抽屉（开启时禁用背景交互并维持焦点陷阱，绝不挤压主工作表）。
- **交互质感**：圆角 `6px–10px`、微距暖投影、胶囊分段控制器替代原生浏览器蓝色 `radio`、自定义勾选芯片替代裸复选框、线性 SVG 图标替代原始字符、按压 `scale(0.98)` 触觉反馈。
