//! Executable, in-memory language preview; not LanguageState v3 or Genesis.
//!
//! The profile is a creative choice, not an empirical model of human languages.
//! Generated values cannot be deserialized, loaded as projects or committed.
//! There is one lexicon/grammar for realization, analysis and manual projection.

mod grammar;
pub mod history;
pub mod lexical;
pub mod phonology;
pub mod profile;
pub mod proof;
pub mod sound_design;
pub use profile::ProfileId;

pub use grammar::{
    ExpressionGap, Meaning, MorphKind, MorphOccurrence, NounPhrase, Number, Polarity, SpeechAct,
    Tense, Utterance, WordAnalysis,
};

use crate::rng::{RngError, RngPath, RngTree};
use phonology::{root_space, Segment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const PROFILE: &str = "telysta-preview-agglutinative.v1";
pub const REPORT_SCHEMA: &str = "telysta-language-preview.v1";
pub const LEXICON_RNG_PATH: &str = "preview.agglutinative_v1.lexicon";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Noun {
    Person,
    Child,
    Hunter,
    Traveller,
    Friend,
    Bird,
    Dog,
    Fish,
    Stone,
    Tree,
    River,
    House,
    Fire,
    Sun,
    Moon,
    Boat,
}

impl Noun {
    pub const ALL: [Self; 16] = [
        Self::Person,
        Self::Child,
        Self::Hunter,
        Self::Traveller,
        Self::Friend,
        Self::Bird,
        Self::Dog,
        Self::Fish,
        Self::Stone,
        Self::Tree,
        Self::River,
        Self::House,
        Self::Fire,
        Self::Sun,
        Self::Moon,
        Self::Boat,
    ];

    pub fn is_animate(self) -> bool {
        matches!(
            self,
            Self::Person
                | Self::Child
                | Self::Hunter
                | Self::Traveller
                | Self::Friend
                | Self::Bird
                | Self::Dog
                | Self::Fish
        )
    }

    pub fn gloss(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Child => "child",
            Self::Hunter => "hunter",
            Self::Traveller => "traveller",
            Self::Friend => "friend",
            Self::Bird => "bird",
            Self::Dog => "dog",
            Self::Fish => "fish",
            Self::Stone => "stone",
            Self::Tree => "tree",
            Self::River => "river",
            Self::House => "house",
            Self::Fire => "fire",
            Self::Sun => "sun",
            Self::Moon => "moon",
            Self::Boat => "boat",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Predicate {
    Sleep,
    Walk,
    See,
    Carry,
}

impl Predicate {
    pub const ALL: [Self; 4] = [Self::Sleep, Self::Walk, Self::See, Self::Carry];

    pub fn is_transitive(self) -> bool {
        matches!(self, Self::See | Self::Carry)
    }

    pub fn gloss(self) -> &'static str {
        match self {
            Self::Sleep => "sleep",
            Self::Walk => "walk",
            Self::See => "see",
            Self::Carry => "carry",
        }
    }
}

/// Profile-local lexical identity, independent of generated spelling or gloss.
/// These closed preview senses do not constitute a universal semantic registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Lexeme {
    Noun(Noun),
    Predicate(Predicate),
}

impl Lexeme {
    pub fn gloss(self) -> &'static str {
        match self {
            Self::Noun(n) => n.gloss(),
            Self::Predicate(p) => p.gloss(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Entry {
    lexeme: Lexeme,
    segments: Vec<Segment>,
}

/// Private generated grammar data, with no Deserialize or project conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewLanguage {
    profile: ProfileId,
    seed: u64,
    roots: BTreeMap<Lexeme, Vec<Segment>>,
    rules: Vec<history::SoundRule>,
    spelling_mode: history::SpellingMode,
    generation: Option<sound_design::SoundDesign>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IdentityReport {
    schema_version: &'static str,
    profile: &'static str,
    root_seed: String,
    rng_schema: &'static str,
    rng_path: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation: Option<sound_design::SoundDesign>,
    entries: Vec<Entry>,
}

impl PreviewLanguage {
    pub fn generate(seed: u64) -> Self {
        Self::generate_for(ProfileId::AgglutinativeV1, seed)
    }

    pub fn generate_for(profile: ProfileId, seed: u64) -> Self {
        let path = RngPath::parse(profile.lexicon_rng_path()).expect("versioned profile RNG path");
        let mut rng = RngTree::new(seed).stream(&path);
        Self::generate_using(profile, seed, |upper| rng.uniform(upper))
            .expect("legacy nonzero sampler bounds")
    }

    /// Fallible execution adapter for formal roots. The same shuffle/kernel is
    /// used as in the preview; rejected random draws also consume the budget.
    pub fn generate_budgeted(seed: u64, max_raw_draws: u64) -> Result<(Self, u64), RngError> {
        Self::generate_budgeted_for(ProfileId::AgglutinativeV1, seed, max_raw_draws)
    }

    pub fn generate_budgeted_for(
        profile: ProfileId,
        seed: u64,
        max_raw_draws: u64,
    ) -> Result<(Self, u64), RngError> {
        let path = RngPath::parse(profile.lexicon_rng_path()).expect("versioned profile RNG path");
        let mut rng = RngTree::new(seed).budgeted_stream(&path, max_raw_draws)?;
        let language = Self::generate_using(profile, seed, |upper| rng.uniform(upper))?;
        Ok((language, rng.consumed_raw_draws()))
    }

    fn generate_using(
        profile: ProfileId,
        seed: u64,
        mut sample: impl FnMut(u64) -> Result<u64, RngError>,
    ) -> Result<Self, RngError> {
        let mut pool = root_space();
        // One shared fixed-order Fisher-Yates: never retry a failed whole root
        // with a different seed or silently expand an execution budget.
        for i in (1..pool.len()).rev() {
            let j = sample((i + 1) as u64)? as usize;
            pool.swap(i, j);
        }
        let lexemes = Noun::ALL
            .into_iter()
            .map(Lexeme::Noun)
            .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate));
        Ok(Self {
            profile,
            seed,
            roots: lexemes.zip(pool).collect(),
            rules: Vec::new(),
            spelling_mode: history::SpellingMode::Phonemic,
            generation: None,
        })
    }

    pub fn profile(&self) -> ProfileId {
        self.profile
    }

    pub fn generate_configured_for(
        profile: ProfileId,
        seed: u64,
        generation: sound_design::SoundDesign,
        max_raw_draws: u64,
    ) -> Result<(Self, u64), sound_design::Error> {
        let selected = generation.generate(profile, seed, max_raw_draws)?;
        let lexemes = Noun::ALL
            .into_iter()
            .map(Lexeme::Noun)
            .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate));
        let language = Self {
            profile,
            seed,
            roots: lexemes
                .zip(selected.roots.into_iter().map(|r| r.sounds))
                .collect(),
            rules: Vec::new(),
            spelling_mode: history::SpellingMode::Phonemic,
            generation: Some(generation),
        };
        // Verify real complete words and independent grammar words, not only
        // roots or a second table of hypothetical morphemes.
        let allowed = &language
            .generation
            .as_ref()
            .expect("configured constructor")
            .phonemes;
        for sound in language.paradigm_inventory() {
            if !allowed.contains_key(&sound) {
                return Err(sound_design::Error::Invalid(
                    "complete ancestral form uses excluded sound",
                ));
            }
        }
        Ok((language, selected.consumed_raw_draws))
    }

    pub fn generation(&self) -> Option<&sound_design::SoundDesign> {
        self.generation.as_ref()
    }

    pub fn materialization_schema(&self) -> &'static str {
        if self.generation.is_some() {
            "telysta-finite-materialization-proof.v3"
        } else {
            self.profile.materialization_schema()
        }
    }

    /// Ancestral underlying stem; current word pronunciation also depends on
    /// affixes and the ordered history. Use pronunciation/realize for output.
    pub fn root(&self, lexeme: Lexeme) -> &[Segment] {
        &self.roots[&lexeme]
    }

    pub fn spelling(&self, lexeme: Lexeme) -> String {
        let word = self.root_word(lexeme);
        word.surface()
    }

    fn identity_report(&self) -> IdentityReport {
        IdentityReport {
            schema_version: if self.generation.is_some() {
                "telysta-configured-language-preview.v1"
            } else {
                REPORT_SCHEMA
            },
            profile: self.profile.as_str(),
            root_seed: self.seed.to_string(),
            rng_schema: crate::rng::RNG_TREE_SCHEMA,
            rng_path: if self.generation.is_some() {
                sound_design::rng_path(self.profile)
            } else {
                self.profile.lexicon_rng_path()
            },
            generation: self.generation.clone(),
            entries: self
                .roots
                .iter()
                .map(|(lexeme, segments)| Entry {
                    lexeme: *lexeme,
                    segments: segments.clone(),
                })
                .collect(),
        }
    }

    /// Canonical for this closed preview report only, not project/state hashing.
    pub fn report_json(&self) -> String {
        if self.rules.is_empty() && self.spelling_mode == history::SpellingMode::Phonemic {
            serde_json::to_string(&self.identity_report()).expect("closed serializable report")
        } else {
            serde_json::to_string(&history::HistoryIdentity {
                schema_version: history::HISTORY_SCHEMA,
                ancestor: self.identity_report(),
                rules: &self.rules,
                spelling_mode: self.spelling_mode,
            })
            .expect("closed history report")
        }
    }

    pub fn fingerprint(&self) -> String {
        format!("{:x}", Sha256::digest(self.report_json().as_bytes()))
    }

    /// Documentation is projected from the same generated roots and analyses.
    pub fn manual(&self, examples: &[Meaning]) -> Result<String, ExpressionGap> {
        self.preview_manual(examples, false)
    }

    pub fn manual_with_polar_questions(
        &self,
        examples: &[Meaning],
    ) -> Result<String, ExpressionGap> {
        self.preview_manual(examples, true)
    }

    fn preview_manual(
        &self,
        examples: &[Meaning],
        polar_questions: bool,
    ) -> Result<String, ExpressionGap> {
        let utterances = examples
            .iter()
            .map(|m| {
                if polar_questions {
                    self.realize_with_polar_questions(m)
                } else {
                    self.realize(m)
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let profile = self.profile().as_str();
        let mut out = format!(
            "# 语言预览说明\n\n非权威内存预览；尚未保存为项目。\n\nProfile: `{profile}`\n\nSeed: `{}`\n\nPreview SHA-256: `{}`\n\n",
            self.seed, self.fingerprint()
        );
        out.push_str("## 音系与拼写\n\n");
        let derived =
            !self.rules.is_empty() || self.spelling_mode != history::SpellingMode::Phonemic;
        let mut inventory = self.generation.as_ref().map_or_else(
            || Segment::INVENTORY.to_vec(),
            |g| g.phonemes.keys().copied().collect(),
        );
        if derived {
            inventory = self
                .roots
                .keys()
                .flat_map(|lexeme| self.pronunciation(*lexeme))
                .chain(
                    utterances
                        .iter()
                        .flat_map(|u| u.words().iter().flat_map(|w| w.segments())),
                )
                .collect();
            // Include the full finite inflectional paradigm, not only examples.
            inventory.extend(self.paradigm_inventory());
            inventory.sort();
            inventory.dedup();
            out.push_str(
                "当前范式中的音段（不宣称均形成独立音位对立；g 是 IPA ɡ 的 ASCII 转写）：\n\n",
            );
        }
        for segment in inventory {
            out.push_str(&format!(
                "- /{}/：`{:?}`\n",
                segment.symbol(),
                segment.features()
            ));
        }
        if let Some(generation) = &self.generation {
            let shapes = generation
                .root_shapes
                .keys()
                .map(|shape| {
                    serde_json::to_value(shape)
                        .expect("typed root shape")
                        .as_str()
                        .expect("shape string")
                        .to_owned()
                })
                .collect::<Vec<_>>()
                .join("、");
            out.push_str(&format!("\n祖语裸词根构型：{shapes}。这些是根型配置，未据此推断音节划分；完整词形和独立语法词由所选语法实现。未建模重音、异音；新音的音频生产仍后置。\n"));
            if derived {
                out.push_str("\n当前音段与祖语允许集分别报告；后继音变可改变祖语根型，保守拼写可与实际读音不同。\n");
            }
        } else if derived {
            out.push_str("\n祖语音节 CV、词根 CVCV；变化后可出现闭音节或其他组合，未另建后继音系合法性模型。保守拼写可与当前读音不同；分段反映当前读音。未建模重音、异音或音频。\n");
        } else if self.profile() == ProfileId::IsolatingSvoV1 {
            out.push_str("\n音节仅 CV；词根 CVCV，语法粒子 CV 且各自成词。字母与宽式音位一一对应。未建模重音、异音；音频生产后置。\n");
        } else {
            out.push_str("\n音节仅 CV；词根 CVCV，词缀 CV。字母与宽式音位一一对应。未建模重音、异音或音频。\n");
        }
        if self.profile() == ProfileId::IsolatingSvoV1 {
            out.push_str("\n## 语法与范式\n\n这是有限创作方案，不是普遍语言类型定律。句架为 NP(S) [PST ta] [NEG nu] V [NP(O)]；NP 为 N [PL mu]，空格代表独立词。无 mu 明确为单数，无 ta 明确为现在时；不是数/时态未决。ta 必须在 nu 前，否定作用于整句，不接受重复或自由换序。主语限有生名词；see/carry 必须有宾语，sleep/walk 不接受宾语。不支持指称、定指、反身推断或自由翻译。\n\n");
        } else {
            out.push_str("\n## 语法与范式\n\n这是创作 profile 的选择，不是普遍语言规则。语序为 S (O) (NEG) V；否定作用于整句。四个谓词的主语限有生名词；see/carry 需要宾语，sleep/walk 不接受宾语。名词短语的指称/定指尚未解析，不代表完整场景意义。\n\n");
        }
        out.push_str(&grammar::paradigm_manual(self));
        if polar_questions {
            out.push_str("\n### 是非问句\n\n独立句末粒子 `ma`（Q）询问整个命题是否成立。它位于陈述句框架之后，保留原句的角色、时态、数量和否定。若句中有否定，询问的就是否定命题。实际拼写、读音和音变见例句。\n");
        }
        out.push_str("\n逐词素注释采用大写语法缩写、连字符边界和显式零实现 Ø，参照 [Leipzig Glossing Rules](https://www.eva.mpg.de/lingua/resources/glossing-rules.php)。这只是记法，不是语言学真实性证明。SG/PL 为单数/复数，PRS/PST 为现在/过去，NEG 为句子否定。\n");
        if derived {
            out.push_str("\n## 词典\n\n| 词项身份 | 当前拼写 | 释义标签 |\n|---|---|---|\n");
        } else {
            out.push_str("\n## 词典\n\n| 词项身份 | 拼写 / 宽式音位 | 释义标签 |\n|---|---|---|\n");
        }
        for lexeme in self.roots.keys() {
            out.push_str(&format!(
                "| `{lexeme:?}` | {} | {} |\n",
                self.spelling(*lexeme),
                lexeme.gloss()
            ));
        }
        out.push_str("\n## 实际生成例句\n\n");
        for u in &utterances {
            out.push_str(&format!(
                "- **{}**\n  - /{}/\n  - 分段：{}\n  - IGT：{}\n  - 意义：`{:?}`\n",
                u.surface(),
                u.phonemic(),
                u.segmentation(),
                u.gloss(),
                u.meaning()
            ));
        }
        out.push_str(&self.sound_design_manual());
        out.push_str(&self.history_manual(&utterances));
        out.push_str("\n## 限制\n\n");
        out.push_str(if polar_questions {
            "支持此 profile 的陈述句、是非问句、句子否定、名词单复数与现在/过去区分；没有特指问句、命令"
        } else {
            "只支持此 profile 的陈述句、句子否定、名词单复数与现在/过去区分；没有问句、命令"
        });
        if !self.rules.is_empty() || self.spelling_mode != history::SpellingMode::Phonemic {
            out.push_str("、量化、复杂时体、自由翻译、派生词族或历史真实性验证。释义是展示标签，分析不从标签猜意义。无数据集先验或自然度评分。祖语词根互异是简化选择；音变后可合流，歧义不会用目标答案消除。\n");
        } else {
            out.push_str("、量化、复杂时体、自由翻译、派生词族、音变或历史真实性验证。释义是展示标签，分析不从标签猜意义。无数据集先验或自然度评分。全部词根在此 profile 中互异是简化选择，不是其他语言的要求。\n");
        }
        Ok(out)
    }
}
