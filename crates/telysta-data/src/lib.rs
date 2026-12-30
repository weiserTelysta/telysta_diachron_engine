//! Audited read-only linguistic reference metadata, Swadesh 100 bilingual starter concepts,
//! everyday IPA reference catalog, and starter phonology style presets.
//!
//! External dataset upgrades must never silently mutate author-defined phonemes
//! or lexemes inside a `.telysta` project.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataManifestSummary {
    pub schema_version: String,
    pub id: String,
    pub title: String,
    pub version: String,
    pub license: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreConcept {
    pub id: u32,
    pub en: String,
    pub zh: String,
    pub pos: String,
}

#[derive(Debug, Deserialize)]
struct SwadeshFile {
    swadesh_100: Vec<CoreConcept>,
}

/// Creator-friendly IPA reference entry with plain-language Chinese & English pronunciation hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpaReferenceEntry {
    pub symbol: String,
    pub category: String,
    pub group_zh: String,
    pub group_en: String,
    pub hint_zh: String,
    pub hint_en: String,
    pub default_spelling: String,
}

/// Starter phonology aesthetic preset so beginners can begin creating in seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhonologyStylePreset {
    pub id: String,
    pub name_zh: String,
    pub name_en: String,
    pub desc_zh: String,
    pub desc_en: String,
    pub consonants: Vec<String>,
    pub vowels: Vec<String>,
    pub syllable_templates: Vec<String>,
    pub forbidden_sequences: Vec<String>,
    pub orthography_map: BTreeMap<String, String>,
}

const CONCEPTICON_MANIFEST: &str = include_str!("../assets/manifests/concepticon-3.4.0.json");
const GRAMBANK_MANIFEST: &str = include_str!("../assets/manifests/grambank-1.0.3.json");
const PHOIBLE_MANIFEST: &str = include_str!("../assets/manifests/phoible-2.0.json");
const SWADESH_100_JSON: &str = include_str!("../assets/swadesh_100.json");

/// Returns the audited reference manifest headers bundled with this crate.
pub fn bundled_manifests() -> Vec<DataManifestSummary> {
    [CONCEPTICON_MANIFEST, GRAMBANK_MANIFEST, PHOIBLE_MANIFEST]
        .into_iter()
        .map(|raw| serde_json::from_str(raw).expect("valid bundled manifest json"))
        .collect()
}

/// Returns the 100 bilingual starter core concepts (Swadesh 100, `B01B`).
pub fn swadesh_100() -> Vec<CoreConcept> {
    let parsed: SwadeshFile =
        serde_json::from_str(SWADESH_100_JSON).expect("valid bundled swadesh_100.json");
    parsed.swadesh_100
}

fn ipa(
    symbol: &str,
    category: &str,
    group_zh: &str,
    group_en: &str,
    hint_zh: &str,
    hint_en: &str,
    default_spelling: &str,
) -> IpaReferenceEntry {
    IpaReferenceEntry {
        symbol: symbol.into(),
        category: category.into(),
        group_zh: group_zh.into(),
        group_en: group_en.into(),
        hint_zh: hint_zh.into(),
        hint_en: hint_en.into(),
        default_spelling: default_spelling.into(),
    }
}

/// Everyday creator-friendly IPA reference catalog with plain zh-CN & en sound hints.
pub fn ipa_reference_catalog() -> Vec<IpaReferenceEntry> {
    vec![
        // Plosives / Stops
        ipa(
            "p",
            "consonant",
            "塞音",
            "Stops",
            "汉语 b（不送气）或英语 s**p**in",
            "unaspirated **p** (s**p**in)",
            "p",
        ),
        ipa(
            "b",
            "consonant",
            "塞音",
            "Stops",
            "英语 **b**at（声带振动）",
            "voiced **b** (**b**at)",
            "b",
        ),
        ipa(
            "t",
            "consonant",
            "塞音",
            "Stops",
            "汉语 d 或英语 s**t**op",
            "unaspirated **t** (s**t**op)",
            "t",
        ),
        ipa(
            "d",
            "consonant",
            "塞音",
            "Stops",
            "英语 **d**ay（声带振动）",
            "voiced **d** (**d**ay)",
            "d",
        ),
        ipa(
            "k",
            "consonant",
            "塞音",
            "Stops",
            "汉语 g 或英语 s**k**y",
            "unaspirated **k** (s**k**y)",
            "k",
        ),
        ipa(
            "g",
            "consonant",
            "塞音",
            "Stops",
            "英语 **g**o（声带振动）",
            "voiced **g** (**g**o)",
            "g",
        ),
        ipa(
            "q",
            "consonant",
            "塞音",
            "Stops",
            "更靠后的小舌 k（阿拉伯语 q）",
            "deep uvular **q**",
            "q",
        ),
        ipa(
            "ʔ",
            "consonant",
            "塞音",
            "Stops",
            "喉塞顿音（英语 uh**-**oh 中间停顿）",
            "glottal stop (uh**-**oh)",
            "'",
        ),
        // Fricatives & Affricates
        ipa(
            "f",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 **f**a / 英语 **f**an",
            "**f** as in **f**an",
            "f",
        ),
        ipa(
            "v",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **v**an（上齿轻咬下唇）",
            "**v** as in **v**an",
            "v",
        ),
        ipa(
            "θ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **th**ink（轻咬舌尖清音）",
            "voiceless **th** (**th**ink)",
            "th",
        ),
        ipa(
            "ð",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **th**is（轻咬舌尖浊音）",
            "voiced **th** (**th**is)",
            "dh",
        ),
        ipa(
            "s",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 **s**i / 英语 **s**un",
            "**s** as in **s**un",
            "s",
        ),
        ipa(
            "z",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **z**oo（声带振动）",
            "**z** as in **z**oo",
            "z",
        ),
        ipa(
            "ʃ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **sh**ip（类似汉语 sh）",
            "**sh** as in **sh**ip",
            "sh",
        ),
        ipa(
            "ʒ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 mea**s**ure / 法语 **j**e",
            "**s** in mea**s**ure",
            "zh",
        ),
        ipa(
            "x",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 **h**e / 德语 Ba**ch** 轻喉擦",
            "**ch** in Ba**ch** / lo**ch**",
            "kh",
        ),
        ipa(
            "h",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **h**at 轻呼气音",
            "**h** as in **h**at",
            "h",
        ),
        ipa(
            "t͡s",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 **z**i / 英语 ca**ts**",
            "**ts** as in ca**ts**",
            "ts",
        ),
        ipa(
            "t͡ʃ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **ch**urch（双符连字）",
            "**ch** as in **ch**urch",
            "ch",
        ),
        ipa(
            "d͡ʒ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 **j**udge（浊塞擦）",
            "**j** as in **j**udge",
            "j",
        ),
        // Nasals & Liquids & Glides
        ipa(
            "m",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语 **m**a / 英语 **m**oon",
            "**m** as in **m**oon",
            "m",
        ),
        ipa(
            "n",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语 **n**a / 英语 **n**o",
            "**n** as in **n**o",
            "n",
        ),
        ipa(
            "ɲ",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "西班牙语 **ñ** / 类似 ni",
            "palatal **ny** (ca**ny**on)",
            "ny",
        ),
        ipa(
            "ŋ",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语后鼻音 **ng** / 英语 si**ng**",
            "**ng** as in si**ng**",
            "ng",
        ),
        ipa(
            "l",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语 **l**a / 英语 **l**ight",
            "**l** as in **l**ight",
            "l",
        ),
        ipa(
            "r",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "西班牙语/意大利语大舌颤音 **r**",
            "trilled **r** (Spanish pe**rr**o)",
            "r",
        ),
        ipa(
            "ɾ",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "日语 **r** / 轻弹舌音",
            "tapped **r** (Japanese **r**a)",
            "r",
        ),
        ipa(
            "j",
            "consonant",
            "半元音",
            "Glides",
            "汉语 **y**a / 英语 **y**es",
            "**y** as in **y**es",
            "y",
        ),
        ipa(
            "w",
            "consonant",
            "半元音",
            "Glides",
            "汉语 **w**a / 英语 **w**et",
            "**w** as in **w**et",
            "w",
        ),
        // Vowels
        ipa(
            "a",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 **a**（啊）",
            "**a** as in f**a**ther",
            "a",
        ),
        ipa(
            "e",
            "vowel",
            "单元音",
            "Vowels",
            "日语/法语清脆 **e**（似 ei 起点）",
            "pure **e** (Spanish **e**)",
            "e",
        ),
        ipa(
            "i",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 **i**（衣）",
            "**ee** as in s**ee**",
            "i",
        ),
        ipa(
            "o",
            "vowel",
            "单元音",
            "Vowels",
            "日语/意大利语圆唇 **o**",
            "pure **o** (Spanish **o**)",
            "o",
        ),
        ipa(
            "u",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 **u**（乌）",
            "**oo** as in m**oo**n",
            "u",
        ),
        ipa(
            "y",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 **ü**（鱼）/ 法语 **u**",
            "front rounded **ü** (tu)",
            "ü",
        ),
        ipa(
            "ə",
            "vowel",
            "单元音",
            "Vowels",
            "英语 **a**bout 轻读央元音",
            "schwa **a** in **a**bout",
            "ë",
        ),
        ipa(
            "aː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 **a**（双倍时长）",
            "long **ā**",
            "ā",
        ),
        ipa(
            "eː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 **e**（双倍时长）",
            "long **ē**",
            "ē",
        ),
        ipa(
            "iː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 **i**（双倍时长）",
            "long **ī**",
            "ī",
        ),
        ipa(
            "oː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 **o**（双倍时长）",
            "long **ō**",
            "ō",
        ),
        ipa(
            "uː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 **u**（双倍时长）",
            "long **ū**",
            "ū",
        ),
    ]
}

/// Three ready-to-use phonology style presets (`B01`).
pub fn phonology_style_presets() -> Vec<PhonologyStylePreset> {
    let mut elvish_map = BTreeMap::new();
    elvish_map.insert("th".into(), "θ".into());
    elvish_map.insert("sh".into(), "ʃ".into());
    elvish_map.insert("ng".into(), "ŋ".into());
    elvish_map.insert("y".into(), "j".into());
    elvish_map.insert("ē".into(), "eː".into());

    let mut latin_map = BTreeMap::new();
    latin_map.insert("ch".into(), "t͡ʃ".into());
    latin_map.insert("kh".into(), "x".into());
    latin_map.insert("ā".into(), "aː".into());
    latin_map.insert("ē".into(), "eː".into());

    let mut moric_map = BTreeMap::new();
    moric_map.insert("sh".into(), "ʃ".into());
    moric_map.insert("ch".into(), "t͡ʃ".into());
    moric_map.insert("ts".into(), "t͡s".into());
    moric_map.insert("y".into(), "j".into());

    vec![
        PhonologyStylePreset {
            id: "elvish_flowing".into(),
            name_zh: "精灵柔和风（多流音/鼻音/开音节）".into(),
            name_en: "Flowing Elvish (Liquids, Nasals & Open Syllables)".into(),
            desc_zh: "类似辛达语与昆雅语的柔美听感，以 l / r / m / n / s / θ 与清亮单元音为主。".into(),
            desc_en: "Melodic liquids and nasals (l, r, m, n, s, θ) with clear vowels and open syllables.".into(),
            consonants: ["l", "r", "m", "n", "s", "θ", "v", "t", "d", "k", "h", "j", "w"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            vowels: ["a", "e", "i", "o", "u", "eː"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "CVC".into(), "V".into()],
            forbidden_sequences: vec!["hh".into(), "θθ".into(), "jj".into(), "ww".into()],
            orthography_map: elvish_map,
        },
        PhonologyStylePreset {
            id: "classical_latinate".into(),
            name_zh: "古典庄重风（清浊塞音均衡 · 适合史诗帝国）".into(),
            name_en: "Classical Empire (Balanced Stops & Sonorants)".into(),
            desc_zh: "清晰稳重的清浊塞音对比（p/b, t/d, k/g），极适合演示元音间浊化等历史音变。".into(),
            desc_en: "Balanced voiceless/voiced stops (p/b, t/d, k/g)—ideal for classical diachronic sound changes.".into(),
            consonants: ["p", "b", "t", "d", "k", "g", "m", "n", "s", "r", "l", "f", "w"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            vowels: ["a", "e", "i", "o", "u", "aː", "eː"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "CVC".into(), "VC".into()],
            forbidden_sequences: vec!["pp".into(), "tt".into(), "kk".into(), "ww".into()],
            orthography_map: latin_map,
        },
        PhonologyStylePreset {
            id: "crisp_moric".into(),
            name_zh: "清脆音拍风（高开音节 · 类似古日语/海岛语）".into(),
            name_en: "Crisp Moric (High Open-Syllable Clarity)".into(),
            desc_zh: "几乎全为轻快开音节（CV / V）加少量鼻音韵尾，拼写直观、朗朗上口。".into(),
            desc_en: "Light open syllables (CV / V) with clean affricates and crisp five-vowel harmony.".into(),
            consonants: ["k", "s", "t", "n", "h", "m", "r", "w", "j", "ʃ", "t͡ʃ", "t͡s"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            vowels: ["a", "e", "i", "o", "u"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "V".into(), "CV".into()],
            forbidden_sequences: vec!["ji".into(), "wu".into()],
            orthography_map: moric_map,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_manifests_parse_with_explicit_licenses() {
        let manifests = bundled_manifests();
        assert_eq!(manifests.len(), 3);
        assert!(manifests.iter().all(|m| !m.license.trim().is_empty()));
    }

    #[test]
    fn swadesh_and_ipa_reference_catalog_are_complete() {
        let concepts = swadesh_100();
        assert_eq!(concepts.len(), 100);
        assert!(concepts
            .iter()
            .all(|c| !c.en.is_empty() && !c.zh.is_empty()));

        let catalog = ipa_reference_catalog();
        assert!(catalog.len() >= 35);
        assert!(catalog.iter().any(|e| e.symbol == "t͡ʃ"));
        assert!(catalog.iter().any(|e| e.symbol == "ʃ"));

        let presets = phonology_style_presets();
        assert_eq!(presets.len(), 3);
    }
}
