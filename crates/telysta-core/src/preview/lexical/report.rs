//! Read-only kernel evidence and a tutorial generated from the same snapshot.
//! These documents have no loader and are not finite-project proofs or imports.
use super::*;
use std::fmt::Write;

pub const REPORT_SCHEMA: &str = "telysta-lexical-kernel-report.v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IndependentReading {
    Unique { meaning: Box<LexicalMeaning> },
    Ambiguous,
    Gap { gap: LexicalError },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalReport {
    json: String,
    sha256: String,
}
impl LexicalReport {
    pub fn json(&self) -> &str {
        &self.json
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OwnerForms {
    owner: LexemeRef,
    singular: Vec<LexicalWord>,
    plural: Vec<LexicalWord>,
}

#[derive(Serialize)]
struct Witness {
    utterance: LexicalUtterance,
    reading: IndependentReading,
}

#[derive(Serialize)]
struct SegmentDefinition {
    segment: Segment,
    symbol: &'static str,
    features: super::super::phonology::Features,
}

#[derive(Serialize)]
struct BootstrapComponent {
    scope: &'static str,
    proof: serde_json::Value,
}

impl LexicalLanguage {
    pub fn independent_reading(&self, surface: &str) -> IndependentReading {
        match self.analyze(surface) {
            Ok(parsed) => IndependentReading::Unique {
                meaning: Box::new(parsed.meaning),
            },
            Err(LexicalError::AmbiguousSurface) => IndependentReading::Ambiguous,
            Err(gap) => IndependentReading::Gap { gap },
        }
    }

    /// Includes every registered owner's complete SG/PL paradigms and birth
    /// plans, every sense, and the actual inverse reading of selected witnesses.
    /// Productive expressions remain a rule, not a pre-enumerated dictionary.
    pub fn materialization_report(&self, examples: &[LexicalMeaning]) -> Result<LexicalReport> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Document<'a> {
            schema_version: &'static str,
            kernel: &'static str,
            snapshot: &'a str,
            language_id: &'a LanguageId,
            declared_activation: &'a FormationPoint,
            bootstrap_component: BootstrapComponent,
            entries: Vec<&'a Entry>,
            senses: Vec<&'a SenseRecord>,
            paradigms: Vec<OwnerForms>,
            segment_definitions: Vec<SegmentDefinition>,
            witnesses: Vec<Witness>,
        }
        let mut owners: Vec<_> = Noun::ALL.into_iter().map(|n| self.noun_owner(n)).collect();
        owners.extend(
            self.entries
                .keys()
                .cloned()
                .map(|id| LexemeRef::Authored { id }),
        );
        let paradigms = owners
            .into_iter()
            .map(|owner| {
                Ok(OwnerForms {
                    singular: self.owner_forms(&owner, Number::Singular)?,
                    plural: self.owner_forms(&owner, Number::Plural)?,
                    owner,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let witnesses = examples
            .iter()
            .map(|meaning| {
                let utterance = self.realize(meaning)?;
                let reading = self.independent_reading(&utterance.surface());
                if let IndependentReading::Unique { meaning: parsed } = &reading {
                    if parsed.as_ref() != meaning {
                        return Err(invalid("independent reading disagrees with witness"));
                    }
                }
                Ok(Witness { utterance, reading })
            })
            .collect::<Result<Vec<_>>>()?;
        let bootstrap = self.bootstrap_materialization();
        let doc = Document {
            schema_version: REPORT_SCHEMA,
            kernel: KERNEL,
            snapshot: &self.fingerprint,
            language_id: &self.language_id,
            declared_activation: &self.activated,
            bootstrap_component: BootstrapComponent {
                scope: "bootstrap-only; construction readings are not the active lexical relation",
                proof: serde_json::from_str(bootstrap.json()).expect("closed bootstrap proof"),
            },
            entries: self.entries.values().collect(),
            senses: self.senses.values().collect(),
            paradigms,
            segment_definitions: Segment::CONFIGURABLE_ALL
                .into_iter()
                .map(|segment| SegmentDefinition {
                    segment,
                    symbol: segment.symbol(),
                    features: segment.features(),
                })
                .collect(),
            witnesses,
        };
        let json = serde_json::to_string(&doc).expect("closed lexical report");
        Ok(LexicalReport {
            sha256: format!("{:x}", Sha256::digest(json.as_bytes())),
            json,
        })
    }

    /// All examples, exercise answers and readings use this exact snapshot.
    /// User labels/definitions are emitted only inside dynamically sized fences.
    pub fn manual(&self, examples: &[LexicalMeaning]) -> Result<String> {
        self.manual_content(examples, true)
    }
    /// Teaching content without a claim about project persistence. A validated
    /// application supplies the actual project/source context around this body.
    pub fn teaching_content(&self, examples: &[LexicalMeaning]) -> Result<String> {
        self.manual_content(examples, false)
    }
    fn manual_content(&self, examples: &[LexicalMeaning], kernel_notice: bool) -> Result<String> {
        let report = self.materialization_report(examples)?;
        let mut out = format!(
            "# 语言使用手册\n\n语言：{}\n\n快照：{}\n\n内核：{}；同版报告 SHA256：{}\n\n",
            self.language_id.as_str(),
            self.fingerprint,
            KERNEL,
            report.sha256()
        );
        if kernel_notice {
            out.push_str("本手册根据当前语言快照生成。形成位置是调用方提供的上下文；当前示例尚未接入正式语言项目的保存与来源核验。\n\n");
        }
        out.push_str("## 发音与书写\n\n下表列出允许使用的音段；并非每个音都必定出现在当前词库。拼写与音位读音分别展示。\n\n|符号|特征|\n|---|---|\n");
        for segment in Segment::CONFIGURABLE_ALL {
            writeln!(
                out,
                "|{}|{}|",
                segment.symbol(),
                describe(segment.features())
            )
            .unwrap();
        }
        out.push_str("\n## 句法、否定与数\n\n");
        out.push_str(if self.profile() == ProfileId::AgglutinativeV1 {
            "陈述句顺序为 S O NEG V。无宾语谓词省去 O。复数在名词同一个词内表示；过去时在谓词同一个词内表示。否定使用独立词。\n\n"
        } else {
            "陈述句顺序为 S PST NEG V O。无宾语谓词省去 O。复数、过去时、否定均以独立词表示；当前时为零形式。构词仍允许同一个词内的复合和派生。\n\n"
        });
        let past = if self.profile() == ProfileId::AgglutinativeV1 {
            vec![
                MorphKind::Root(Lexeme::Predicate(Predicate::Sleep)),
                MorphKind::Past,
            ]
        } else {
            vec![MorphKind::Past]
        };
        for (label, kinds) in [
            ("否定 NEG", vec![MorphKind::Negation]),
            ("过去 PST（按句法展示完整词）", past),
        ] {
            let word = self.legacy_word(&kinds);
            writeln!(
                out,
                "{label}：拼写 {}，音位 /{}/。\n",
                word.spelling,
                word.phonemic()
            )
            .unwrap();
        }
        let plural_spelling = if self.base.spelling_mode() == SpellingMode::Conservative {
            self.canonical_plural()
        } else {
            spell(&self.current_plural())
        };
        writeln!(out, "复数 PL 贡献：拼写 {plural_spelling}，音位 /{}/；绑定贡献可不含元音，须结合下列完整范式阅读。\n", spell(&self.current_plural())).unwrap();
        out.push_str("及物框架要求主语和宾语，不及物框架只有主语。当前主语要求有生；义项的有生性由内置框架或作者声明，不从中文标签猜测。\n\n");
        for predicate in Predicate::ALL {
            let word = self.legacy_word(&[
                MorphKind::Root(Lexeme::Predicate(predicate)),
                MorphKind::Present,
            ]);
            writeln!(
                out,
                "{}：{}，/{}/，{}。\n",
                predicate.gloss(),
                word.spelling,
                word.phonemic(),
                if predicate.is_transitive() {
                    "主语＋宾语"
                } else {
                    "只有主语"
                }
            )
            .unwrap();
        }
        out.push_str("## 词项与义项\n\n词项保存一套词形；同一词项可以有多个独立义项。相同拼写不能合并身份。下列每个义项都使用当前同版的 SG/PL 完整词形。\n\n");
        for noun in Noun::ALL {
            writeln!(out, "### 内置义项 {}\n", noun.gloss()).unwrap();
            self.manual_sense(&mut out, &self.noun(noun))?;
        }
        for record in self.senses.values() {
            out.push_str("### 作者义项\n\n标签：\n\n");
            fence(&mut out, &record.label);
            out.push_str("释义（作者元数据）：\n\n");
            fence(&mut out, &record.definition);
            self.manual_sense(
                &mut out,
                &SenseRef::Authored {
                    id: record.id.clone(),
                },
            )?;
            out.push_str("结构关系：\n\n");
            fence(&mut out, &serde_json::to_string(&record.meaning).unwrap());
        }
        out.push_str("## 生产性构词\n\n材料关系配方：材料义项的当前自由单数形式 ＋ 中心义项的当前自由单数形式，合成一个词，继承中心的有生性。关系必须显式指定；“树”不会自动等于“木材”。任意可用名词义项对都可临时组合，无需先登记词条。\n\n");
        let compound = NominalExpr::MadeOf {
            material: self.noun(Noun::Stone),
            head: self.noun(Noun::House),
        };
        self.manual_expression(&mut out, &compound)?;
        out.push_str("主语参与者配方：当前谓词的现在时形式 ＋ na。表示惯常参与该谓词主语角色者，未填的其他角色作存在解释；不能据此声称其一定是有意施事。两套句法均可使用这种词内派生。\n\n");
        for predicate in Predicate::ALL {
            self.manual_expression(
                &mut out,
                &NominalExpr::SubjectParticipantOf {
                    predicate: self.predicate(predicate),
                },
            )?;
        }
        out.push_str("临时表达保持结构，不分配词项或义项 ID。词汇化后才获得独立身份；生产式不直接嵌套，已造词的义项可以再参加构词。\n\n## 形成时点与历史\n\n已造词保留形成时的完整单复数词形，之后的音变作用于这些完整词形；临时构词使用当前来源形式，不重放形成之前的音变。保守拼写保留独立的规范基底，不能用拼写相同推断读音或身份相同。\n\n");
        for entry in self.entries.values() {
            writeln!(
                out,
                "词项 {}：形成上下文与此前规则\n",
                entry.id.entity_id().as_str()
            )
            .unwrap();
            fence(&mut out, &serde_json::to_string(&entry.birth).unwrap());
            for number in [Number::Singular, Number::Plural] {
                let birth = if number == Number::Singular {
                    &entry.forms.singular
                } else {
                    &entry.forms.plural
                };
                let then = birth
                    .iter()
                    .map(|w| {
                        spell(
                            &w.parts
                                .iter()
                                .flat_map(|p| p.phones.iter().copied())
                                .collect::<Vec<_>>(),
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let now = self.project_entry(entry, number)?;
                writeln!(
                    out,
                    "{number:?}：形成时 /{then}/；当前 {}，/{}/。\n",
                    surface(&now),
                    phonemic(&now)
                )
                .unwrap();
            }
            let expression = match &entry.formation {
                Formation::Root { .. } => None,
                Formation::MadeOf { head, material } => Some(NominalExpr::MadeOf {
                    head: head.clone(),
                    material: material.clone(),
                }),
                Formation::SubjectParticipantOf { predicate } => {
                    Some(NominalExpr::SubjectParticipantOf {
                        predicate: predicate.clone(),
                    })
                }
            };
            if let Some(expression) = expression {
                out.push_str("按相同配方现在临时形成（与旧词身份独立）：\n\n");
                self.manual_expression(&mut out, &expression)?;
            }
        }
        out.push_str("## 例句、练习与独立读法\n\n练习：逐词指出主语、宾语、数、时、否定和构词来源；再将句子交给独立分析器。答案与当前快照绑定，遇到歧义时保留歧义。\n\n");
        for (i, meaning) in examples.iter().enumerate() {
            let utterance = self.realize(meaning)?;
            writeln!(
                out,
                "### 练习 {}\n\n{}\n\n音位：/{}/\n\n分段：{}\n",
                i + 1,
                utterance.surface(),
                utterance.phonemic(),
                utterance.segmentation()
            )
            .unwrap();
            out.push_str("答案（结构化意义）：\n\n");
            fence(&mut out, &serde_json::to_string(meaning).unwrap());
            out.push_str("实际独立读法：\n\n");
            fence(
                &mut out,
                &serde_json::to_string(&self.independent_reading(&utterance.surface())).unwrap(),
            );
        }
        Ok(out)
    }

    fn manual_sense(&self, out: &mut String, sense: &SenseRef) -> Result<()> {
        fence(out, &serde_json::to_string(sense).unwrap());
        for number in [Number::Singular, Number::Plural] {
            let words = self.nominal(&LexicalNounPhrase {
                nominal: NominalExpr::Sense {
                    sense: sense.clone(),
                },
                number,
            })?;
            writeln!(
                out,
                "{number:?}：{}，/{}/，分段 {}。\n",
                surface(&words),
                phonemic(&words),
                words
                    .iter()
                    .map(LexicalWord::segmentation)
                    .collect::<Vec<_>>()
                    .join(" ")
            )
            .unwrap();
        }
        Ok(())
    }
    fn manual_expression(&self, out: &mut String, expression: &NominalExpr) -> Result<()> {
        fence(out, &serde_json::to_string(expression).unwrap());
        for number in [Number::Singular, Number::Plural] {
            let words = self.nominal(&LexicalNounPhrase {
                nominal: expression.clone(),
                number,
            })?;
            writeln!(
                out,
                "{number:?}：{}，/{}/，分段 {}。\n",
                surface(&words),
                phonemic(&words),
                words
                    .iter()
                    .map(LexicalWord::segmentation)
                    .collect::<Vec<_>>()
                    .join(" ")
            )
            .unwrap();
        }
        Ok(())
    }
}
fn surface(words: &[LexicalWord]) -> String {
    words
        .iter()
        .map(|w| w.spelling.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}
fn phonemic(words: &[LexicalWord]) -> String {
    words
        .iter()
        .map(LexicalWord::phonemic)
        .collect::<Vec<_>>()
        .join(" ")
}
fn fence(out: &mut String, text: &str) {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    writeln!(out, "{fence}\n{text}\n{fence}\n").unwrap();
}

fn describe(features: super::super::phonology::Features) -> String {
    use super::super::phonology::{Backness, Features, Height, Manner, Place};
    match features {
        Features::Consonant {
            place,
            manner,
            voiced,
        } => format!(
            "{}{}{}",
            if voiced { "浊" } else { "清" },
            match place {
                Place::Labial => "双唇",
                Place::Alveolar => "齿龈",
                Place::Velar => "软腭",
            },
            match manner {
                Manner::Stop => "塞音",
                Manner::Nasal => "鼻音",
                Manner::Fricative => "擦音",
                Manner::LateralApproximant => "边近音",
                Manner::Trill => "颤音",
            }
        ),
        Features::Vowel {
            height,
            backness,
            rounded,
        } => format!(
            "{}{}{}元音",
            match backness {
                Backness::Front => "前",
                Backness::Central => "央",
                Backness::Back => "后",
            },
            match height {
                Height::High => "闭",
                Height::CloseMid => "半闭",
                Height::Low => "开",
            },
            if rounded { "圆唇" } else { "不圆唇" }
        ),
    }
}
