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
/// Hints are plain text (never raw Markdown markers like `**`) so UI labels stay clean.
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

/// Everyday creator-friendly IPA reference catalog with clean plain-text zh-CN & en sound hints.
pub fn ipa_reference_catalog() -> Vec<IpaReferenceEntry> {
    vec![
        // Plosives / Stops
        ipa(
            "p",
            "consonant",
            "塞音",
            "Stops",
            "汉语 b（不送气）或英语 spin 中的 p",
            "unaspirated p (spin)",
            "p",
        ),
        ipa(
            "pʰ",
            "consonant",
            "塞音",
            "Stops",
            "汉语 p（送气）或英语 pin 中的 p",
            "aspirated p (pin)",
            "ph",
        ),
        ipa(
            "b",
            "consonant",
            "塞音",
            "Stops",
            "英语 bat 中的 b（声带振动）",
            "voiced b (bat)",
            "b",
        ),
        ipa(
            "t",
            "consonant",
            "塞音",
            "Stops",
            "汉语 d（不送气）或英语 stop 中的 t",
            "unaspirated t (stop)",
            "t",
        ),
        ipa(
            "tʰ",
            "consonant",
            "塞音",
            "Stops",
            "汉语 t（送气）或英语 top 中的 t",
            "aspirated t (top)",
            "th",
        ),
        ipa(
            "d",
            "consonant",
            "塞音",
            "Stops",
            "英语 day 中的 d（声带振动）",
            "voiced d (day)",
            "d",
        ),
        ipa(
            "k",
            "consonant",
            "塞音",
            "Stops",
            "汉语 g（不送气）或英语 sky 中的 k",
            "unaspirated k (sky)",
            "k",
        ),
        ipa(
            "kʰ",
            "consonant",
            "塞音",
            "Stops",
            "汉语 k（送气）或英语 key 中的 k",
            "aspirated k (key)",
            "kh",
        ),
        ipa(
            "g",
            "consonant",
            "塞音",
            "Stops",
            "英语 go 中的 g（声带振动）",
            "voiced g (go)",
            "g",
        ),
        ipa(
            "q",
            "consonant",
            "塞音",
            "Stops",
            "更靠后的小舌 k（阿拉伯语 q）",
            "deep uvular q",
            "q",
        ),
        ipa(
            "ʔ",
            "consonant",
            "塞音",
            "Stops",
            "喉塞顿音（英语 uh-oh 中间停顿）",
            "glottal stop (uh-oh)",
            "'",
        ),
        // Fricatives & Affricates
        ipa(
            "f",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 fa / 英语 fan 中的 f",
            "f as in fan",
            "f",
        ),
        ipa(
            "v",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 van 中的 v（上齿轻咬下唇）",
            "v as in van",
            "v",
        ),
        ipa(
            "θ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 think 中的 th（轻咬舌尖清音）",
            "voiceless th (think)",
            "th",
        ),
        ipa(
            "ð",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 this 中的 th（轻咬舌尖浊音）",
            "voiced th (this)",
            "dh",
        ),
        ipa(
            "s",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 si / 英语 sun 中的 s",
            "s as in sun",
            "s",
        ),
        ipa(
            "z",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 zoo 中的 z（声带振动）",
            "z as in zoo",
            "z",
        ),
        ipa(
            "ʃ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 ship 中的 sh（类似汉语 sh）",
            "sh as in ship",
            "sh",
        ),
        ipa(
            "ʒ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 measure 中的 s / 法语 je 中的 j",
            "s in measure",
            "zh",
        ),
        ipa(
            "ɬ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "清边擦音（威尔士语 ll，舌尖抵齿龈两侧送气）",
            "voiceless lateral fricative (Welsh ll)",
            "lh",
        ),
        ipa(
            "x",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 he / 德语 Bach 中的 ch（软腭清擦）",
            "ch in Bach / loch",
            "kh",
        ),
        ipa(
            "ɣ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "软腭浊擦音（西班牙语 lago 中的 g）",
            "voiced velar fricative (Spanish lago)",
            "gh",
        ),
        ipa(
            "ħ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "咽壁清擦音（阿拉伯语 ḥ，深喉收紧呼气）",
            "voiceless pharyngeal fricative (Arabic ḥ)",
            "ḥ",
        ),
        ipa(
            "ʕ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "咽壁浊擦音（阿拉伯语 ʿayn）",
            "voiced pharyngeal fricative (Arabic ʿayn)",
            "ʿ",
        ),
        ipa(
            "h",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 hat 中的 h（轻呼气音）",
            "h as in hat",
            "h",
        ),
        ipa(
            "t͡s",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "汉语 zi / 英语 cats 中的 ts",
            "ts as in cats",
            "ts",
        ),
        ipa(
            "t͡ʃ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 church 中的 ch（双符连字）",
            "ch as in church",
            "ch",
        ),
        ipa(
            "d͡ʒ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "英语 judge 中的 j（浊塞擦）",
            "j as in judge",
            "j",
        ),
        ipa(
            "t͡ɬ",
            "consonant",
            "擦音与塞擦音",
            "Fricatives & Affricates",
            "边塞擦音（纳瓦特尔语 tl）",
            "lateral affricate (Nahuatl tl)",
            "tl",
        ),
        // Nasals & Liquids & Glides
        ipa(
            "m",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语 ma / 英语 moon 中的 m",
            "m as in moon",
            "m",
        ),
        ipa(
            "n",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语 na / 英语 no 中的 n",
            "n as in no",
            "n",
        ),
        ipa(
            "ɲ",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "西班牙语 ñ / 类似 ni 连读",
            "palatal ny (canyon)",
            "ny",
        ),
        ipa(
            "ŋ",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语后鼻音 ng / 英语 sing 中的 ng",
            "ng as in sing",
            "ng",
        ),
        ipa(
            "l",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "汉语 la / 英语 light 中的 l",
            "l as in light",
            "l",
        ),
        ipa(
            "r",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "西班牙语/意大利语大舌颤音 r",
            "trilled r (Spanish perro)",
            "r",
        ),
        ipa(
            "ɾ",
            "consonant",
            "鼻音与流音",
            "Nasals & Liquids",
            "日语 r / 轻弹舌音",
            "tapped r (Japanese ra)",
            "r",
        ),
        ipa(
            "j",
            "consonant",
            "半元音",
            "Glides",
            "汉语 ya / 英语 yes 中的 y",
            "y as in yes",
            "y",
        ),
        ipa(
            "w",
            "consonant",
            "半元音",
            "Glides",
            "汉语 wa / 英语 wet 中的 w",
            "w as in wet",
            "w",
        ),
        // Vowels
        ipa(
            "a",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 a（啊）",
            "a as in father",
            "a",
        ),
        ipa(
            "e",
            "vowel",
            "单元音",
            "Vowels",
            "日语/法语清脆 e（似 ei 起点）",
            "pure e (Spanish e)",
            "e",
        ),
        ipa(
            "i",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 i（衣）",
            "ee as in see",
            "i",
        ),
        ipa(
            "o",
            "vowel",
            "单元音",
            "Vowels",
            "日语/意大利语圆唇 o",
            "pure o (Spanish o)",
            "o",
        ),
        ipa(
            "u",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 u（乌）",
            "oo as in moon",
            "u",
        ),
        ipa(
            "y",
            "vowel",
            "单元音",
            "Vowels",
            "汉语 ü（鱼）/ 法语 tu 中的 u",
            "front rounded ü (French tu)",
            "ü",
        ),
        ipa(
            "ø",
            "vowel",
            "单元音",
            "Vowels",
            "德语 ö / 法语 peu 中的 eu（前圆唇中元音）",
            "front rounded ö (German schön)",
            "ö",
        ),
        ipa(
            "ɯ",
            "vowel",
            "单元音",
            "Vowels",
            "日语 u / 土耳其语 ı（不圆唇后高元音）",
            "unrounded back high vowel (Japanese u)",
            "ı",
        ),
        ipa(
            "æ",
            "vowel",
            "单元音",
            "Vowels",
            "英语 cat 中的 a（前低展唇）",
            "a as in cat",
            "ä",
        ),
        ipa(
            "ə",
            "vowel",
            "单元音",
            "Vowels",
            "英语 about 轻读央元音",
            "schwa a in about",
            "ë",
        ),
        ipa(
            "aː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 a（双倍时长）",
            "long ā",
            "ā",
        ),
        ipa(
            "eː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 e（双倍时长）",
            "long ē",
            "ē",
        ),
        ipa(
            "iː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 i（双倍时长）",
            "long ī",
            "ī",
        ),
        ipa(
            "oː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 o（双倍时长）",
            "long ō",
            "ō",
        ),
        ipa(
            "uː",
            "vowel",
            "长元音",
            "Long Vowels",
            "拉长的 u（双倍时长）",
            "long ū",
            "ū",
        ),
    ]
}

/// Five strictly closed starter phonology style presets (`B01` / `14L1`).
/// Invariant: every orthography target phoneme belongs to `consonants ∪ vowels`,
/// and no preset contains duplicate consonants, vowels, or syllable templates.
pub fn phonology_style_presets() -> Vec<PhonologyStylePreset> {
    let mut elvish_map = BTreeMap::new();
    elvish_map.insert("c".into(), "k".into());
    elvish_map.insert("th".into(), "θ".into());
    elvish_map.insert("sh".into(), "ʃ".into());
    elvish_map.insert("ng".into(), "ŋ".into());
    elvish_map.insert("y".into(), "j".into());
    elvish_map.insert("ae".into(), "eː".into());

    let mut latin_map = BTreeMap::new();
    latin_map.insert("c".into(), "k".into());
    latin_map.insert("v".into(), "w".into());
    latin_map.insert("ch".into(), "t͡ʃ".into());
    latin_map.insert("kh".into(), "x".into());
    latin_map.insert("ā".into(), "aː".into());
    latin_map.insert("ae".into(), "eː".into());

    let mut moric_map = BTreeMap::new();
    moric_map.insert("sh".into(), "ʃ".into());
    moric_map.insert("ch".into(), "t͡ʃ".into());
    moric_map.insert("ts".into(), "t͡s".into());
    moric_map.insert("y".into(), "j".into());

    let mut nordic_map = BTreeMap::new();
    nordic_map.insert("th".into(), "θ".into());
    nordic_map.insert("dh".into(), "ð".into());
    nordic_map.insert("kh".into(), "x".into());
    nordic_map.insert("gh".into(), "ɣ".into());
    nordic_map.insert("v".into(), "w".into());
    nordic_map.insert("y".into(), "j".into());
    nordic_map.insert("ö".into(), "ø".into());
    nordic_map.insert("ō".into(), "oː".into());

    let mut arid_map = BTreeMap::new();
    arid_map.insert("'".into(), "ʔ".into());
    arid_map.insert("ḥ".into(), "ħ".into());
    arid_map.insert("ʿ".into(), "ʕ".into());
    arid_map.insert("sh".into(), "ʃ".into());
    arid_map.insert("y".into(), "j".into());
    arid_map.insert("ā".into(), "aː".into());
    arid_map.insert("ī".into(), "iː".into());
    arid_map.insert("ū".into(), "uː".into());

    vec![
        PhonologyStylePreset {
            id: "elvish_flowing".into(),
            name_zh: "精灵柔和风（多流音/鼻音/开音节）".into(),
            name_en: "Flowing Elvish (Liquids, Nasals & Open Syllables)".into(),
            desc_zh: "类似辛达语与昆雅语的柔美听感，以 l / r / m / n / ŋ / s / ʃ / θ 与清亮单元音为主。".into(),
            desc_en: "Melodic liquids and nasals (l, r, m, n, ŋ, s, ʃ, θ) with clear vowels and open syllables.".into(),
            consonants: [
                "l", "r", "m", "n", "ŋ", "s", "ʃ", "θ", "v", "t", "d", "k", "h", "j", "w",
            ]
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
            desc_zh: "清晰稳重的清浊塞音对比（p/b, t/d, k/g）配软腭擦音与塞擦音，适合经典历时音变。".into(),
            desc_en: "Balanced voiceless/voiced stops (p/b, t/d, k/g) with velar fricative and affricate for classic sound shifts.".into(),
            consonants: [
                "p", "b", "t", "d", "k", "g", "m", "n", "s", "r", "l", "f", "w", "x", "t͡ʃ",
            ]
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
            desc_zh: "以轻快开音节（CV / V）与清脆塞擦音为主，拼写直观、朗朗上口。".into(),
            desc_en: "Light open syllables (CV / V) with clean affricates and crisp five-vowel clarity.".into(),
            consonants: [
                "k", "s", "t", "n", "h", "m", "r", "w", "j", "ʃ", "t͡ʃ", "t͡s",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            vowels: ["a", "e", "i", "o", "u"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "V".into()],
            forbidden_sequences: vec!["ji".into(), "wu".into()],
            orthography_map: moric_map,
        },
        PhonologyStylePreset {
            id: "nordic_mountain".into(),
            name_zh: "北境凛冽风（擦音与辅音簇 · 适合寒地/高地邦国）".into(),
            name_en: "Northern Highland (Fricatives & Consonant Clusters)".into(),
            desc_zh: "含齿间/软腭擦音（θ/ð/x/ɣ）、前圆唇元音 ø 与 CCV 音节簇，听感冷峻厚重。".into(),
            desc_en: "Dental and velar fricatives (θ, ð, x, ɣ), front rounded ø, and CCV clusters for crisp northern phonotactics.".into(),
            consonants: [
                "p", "t", "k", "b", "d", "g", "f", "θ", "ð", "s", "x", "ɣ", "h", "m", "n", "r",
                "l", "j", "w",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            vowels: ["a", "e", "i", "o", "u", "ø", "oː"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "CVC".into(), "CCV".into(), "VC".into()],
            forbidden_sequences: vec!["hh".into(), "θθ".into(), "ðð".into()],
            orthography_map: nordic_map,
        },
        PhonologyStylePreset {
            id: "arid_triconsonantal".into(),
            name_zh: "瀚海古典风（小舌/咽音与三长短元音）".into(),
            name_en: "Arid Classical (Uvular/Pharyngeal & Three-Vowel Length)".into(),
            desc_zh: "鲜明的 q / ʔ / ħ / ʕ 后部辅音骨架搭配 a / i / u 长短对立，适合沙漠古文明与铭文语。".into(),
            desc_en: "Distinctive uvular/pharyngeal consonants (q, ʔ, ħ, ʕ) paired with classical a/i/u vowel length contrast.".into(),
            consonants: [
                "b", "t", "d", "k", "q", "ʔ", "f", "s", "z", "ʃ", "ħ", "ʕ", "h", "m", "n", "r",
                "l", "j", "w",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            vowels: ["a", "i", "u", "aː", "iː", "uː"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "CVC".into()],
            forbidden_sequences: vec!["ʔʔ".into(), "hh".into()],
            orthography_map: arid_map,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn bundled_manifests_parse_with_explicit_licenses() {
        let manifests = bundled_manifests();
        assert_eq!(manifests.len(), 3);
        assert!(manifests.iter().all(|m| !m.license.trim().is_empty()));
    }

    #[test]
    fn swadesh_and_ipa_reference_catalog_are_complete_and_markdown_free() {
        let concepts = swadesh_100();
        assert_eq!(concepts.len(), 100);
        assert!(concepts
            .iter()
            .all(|c| !c.en.is_empty() && !c.zh.is_empty()));

        let catalog = ipa_reference_catalog();
        assert!(catalog.len() >= 50);
        assert!(catalog.iter().any(|e| e.symbol == "t͡ʃ"));
        assert!(catalog.iter().any(|e| e.symbol == "ʃ"));

        // Plain-text UI hints must never leak raw Markdown bold asterisks (`**`) or duplicates.
        let mut seen_symbols = BTreeSet::new();
        for entry in &catalog {
            assert!(
                seen_symbols.insert(entry.symbol.as_str()),
                "duplicate IPA catalog symbol: {}",
                entry.symbol
            );
            assert!(
                !entry.hint_zh.contains("**") && !entry.hint_en.contains("**"),
                "raw Markdown '**' leaked into IPA hint for {}",
                entry.symbol
            );
        }
    }

    #[test]
    fn phonology_presets_satisfy_orthography_closure_and_no_duplicates() {
        let presets = phonology_style_presets();
        assert_eq!(presets.len(), 5);

        let mut seen_ids = BTreeSet::new();
        for preset in &presets {
            assert!(
                seen_ids.insert(preset.id.as_str()),
                "duplicate preset id: {}",
                preset.id
            );

            let c_set: BTreeSet<&str> = preset.consonants.iter().map(String::as_str).collect();
            let v_set: BTreeSet<&str> = preset.vowels.iter().map(String::as_str).collect();
            let t_set: BTreeSet<&str> = preset
                .syllable_templates
                .iter()
                .map(String::as_str)
                .collect();

            assert_eq!(
                c_set.len(),
                preset.consonants.len(),
                "duplicate consonant in preset {}",
                preset.id
            );
            assert_eq!(
                v_set.len(),
                preset.vowels.len(),
                "duplicate vowel in preset {}",
                preset.id
            );
            assert_eq!(
                t_set.len(),
                preset.syllable_templates.len(),
                "duplicate syllable template in preset {}",
                preset.id
            );

            for (grapheme, phoneme) in &preset.orthography_map {
                assert!(
                    c_set.contains(phoneme.as_str()) || v_set.contains(phoneme.as_str()),
                    "preset {} maps grapheme {:?} -> {:?}, which is absent from its inventory",
                    preset.id,
                    grapheme,
                    phoneme
                );
            }
        }
    }
}
