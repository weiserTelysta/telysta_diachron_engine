# V01 · 双入口去敏样本（供立项验证与 M0.5 / M1a-1 测试）

## 样本 A：写作者入口（故事正文 + 地图名录，后补语言）

### 正文
> 从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口。
> 傍晚时分，守门人指向河对岸的古塔，说：“老地图仍写作 Apa，但城里人早就念得更软了。”

### 名录块（Gazetteer / Roster）
- `Apa`（地点 / 城名）：第一卷地图已锁定拼写 `⟨Apa⟩`，读音与词源初始未定。
- `Apa`（人物 / 旅人）：外来人名，在古代音变 `R` 结束后才借入，读音 `/apa/`。
- `apa`（古词 / 渡口）：古语固有词，在音变 `R` 之前已存在，经 `R` 变为 `/aba/`，保守拼写仍作 `⟨apa⟩`。

---

## 样本 B：造语师入口（第二独立去敏语言样本，用于 `A08` 复演与 `B04` TSV 导入测试）

| id_hint | surface | ipa_proto | stage_anchor | pos | gloss_zh | gloss_en | register | note_private |
|---|---|---|---|---|---|---|---|---|
| w01 | kata | /kata/ | before:R_lenition | noun | 河岸 | riverbank | common | 后续衍生海港族名 |
| w02 | kata | /kata/ | after:R_lenition | proper | 卡塔（北境商队首领） | Kata (northern trader) | proper | 第二卷反派卧底（私密剧透） |
| w03 | upu | /upu/ | before:R_lenition | noun | 石灯 | stone lamp | archaic | 规则反例校验：应得 /ubu/ |
| w04 | pa | /pa/ | before:R_lenition | particle | 朝向 | toward | common | 词首清塞音：不应浊化 |
| w05 | ap | /ap/ | before:R_lenition | noun | 灰烬 | ash | common | 词末清塞音：不应浊化 |
| w06 | tika | /tika/ | before:R_lenition | verb | 渡过 | cross (a river) | common | 用于同音与语域测试 |
| w07 | sea_outer | /saka/ | before:R_lenition | noun | 外海 | outer sea | poetic | 检索测试 C25：搜“海”必须命中 |
| w08 | sea_port | /sakata/ | before:R_lenition | noun | 古海港 | ancient harbor | archaic | 检索测试 C25：搜“海”“海港”均命中 |
