use super::*;
use std::fmt::Write;

pub const REPORT_SCHEMA: &str = "telysta-reference-kernel-report.v1";

/// Pure, ordered teaching inputs, without saved Scene/Line/source identities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneLineInput {
    pub meaning: ReferenceMeaning,
    pub context: ReferenceContext,
    pub annotation: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ReferenceReading {
    Unique {
        meaning: Box<ReferenceMeaning>,
        subject_referent: Option<ReferentId>,
        object_referent: Option<ReferentId>,
    },
    Ambiguous,
    Gap {
        gap: ReferenceError,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceReport {
    json: String,
    sha256: String,
}
impl ReferenceReport {
    pub fn json(&self) -> &str {
        &self.json
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}
impl ReferenceLanguage {
    pub fn independent_reading(&self, text: &str, context: &ReferenceContext) -> ReferenceReading {
        match self.analyze(text, context) {
            Ok(utterance) => ReferenceReading::Unique {
                meaning: Box::new(utterance.meaning),
                subject_referent: utterance.subject_referent,
                object_referent: utterance.object_referent,
            },
            Err(ReferenceError::AmbiguousSurface) => ReferenceReading::Ambiguous,
            Err(gap) => ReferenceReading::Gap { gap },
        }
    }
    pub fn materialization_report(&self, lines: &[SceneLineInput]) -> R<ReferenceReport> {
        if lines.len() > 16 {
            return Err(ReferenceError::Capacity);
        }
        #[derive(Serialize)]
        struct NameForm<'a> {
            record: &'a NameRecord,
            word: ReferenceWord,
        }
        #[derive(Serialize)]
        struct RoleWord {
            role: DeicticRole,
            word: ReferenceWord,
        }
        #[derive(Serialize)]
        struct Witness<'a> {
            annotation: &'a str,
            utterance: ReferenceUtterance,
            reading: ReferenceReading,
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Document<'a> {
            schema_version: &'static str,
            scope: &'static str,
            kernel: &'static str,
            snapshot: &'a str,
            project_id: &'a ProjectId,
            language_id: &'a crate::finite::LanguageId,
            declared_activation: &'a FormationPoint,
            lexical_component: serde_json::Value,
            names: Vec<NameForm<'a>>,
            all_deictic_birth_plans: Vec<&'a BirthForm>,
            active_deictic_words: Vec<RoleWord>,
            witnesses: Vec<Witness<'a>>,
        }
        let names = self
            .names
            .values()
            .map(|record| {
                Ok(NameForm {
                    record,
                    word: self.project_form(&record.form)?,
                })
            })
            .collect::<R<Vec<_>>>()?;
        let roles = if self.active_pronouns.is_some() {
            [DeicticRole::Speaker, DeicticRole::Addressee]
                .into_iter()
                .map(|role| {
                    Ok(RoleWord {
                        role,
                        word: self.deictic_word(role)?,
                    })
                })
                .collect::<R<Vec<_>>>()?
        } else {
            vec![]
        };
        let witnesses = lines
            .iter()
            .map(|line| {
                if line.annotation.len() > 2048 {
                    return Err(invalid("line annotation exceeds2048 bytes"));
                }
                let utterance = self.realize(&line.meaning, &line.context)?;
                let reading = self.independent_reading(&utterance.surface(), &line.context);
                if let ReferenceReading::Unique { meaning, .. } = &reading {
                    if meaning.as_ref() != &line.meaning {
                        return Err(invalid("independent reading disagrees with witness"));
                    }
                }
                Ok(Witness {
                    annotation: &line.annotation,
                    utterance,
                    reading,
                })
            })
            .collect::<R<Vec<_>>>()?;
        let lexical = self.lexical.materialization_report(&[])?;
        let json = serde_json::to_string(&Document {
            schema_version: REPORT_SCHEMA,
            scope: "pure reference kernel; declared formation/registry inputs, no saved Scene or project authority",
            kernel: KERNEL, snapshot: &self.fingerprint, project_id: &self.project_id,
            language_id: self.language_id(), declared_activation: &self.activated,
            lexical_component: serde_json::from_str(lexical.json()).expect("closed lexical report"),
            names, all_deictic_birth_plans: self.pronouns.values().collect(),
            active_deictic_words: roles, witnesses,
        }).expect("closed reference report");
        Ok(ReferenceReport {
            sha256: format!("{:x}", Sha256::digest(json.as_bytes())),
            json,
        })
    }
    /// A same-snapshot chapter for the eventual combined manual. This does not
    /// claim complete combined-reference grammar or saved-project provenance.
    pub fn teaching_content(&self, lines: &[SceneLineInput]) -> R<String> {
        let report = self.materialization_report(lines)?;
        let mut out = format!(
            "# 名字、交际角色与短场景\n\n语言：{}\n\n快照：{}\n\n同版报告 SHA256：{}\n\n这是纯内核教学篇。形成点与个体声明由调用方提供，尚不证明已保存的项目历史或场景。\n\n",
            self.language_id().as_str(), self.fingerprint(), report.sha256(),
        );
        out.push_str("## 三种表达与上下文\n\n普通名词表达类别或构词意义；名字词项需由本行的命名关联指向个体；第一、第二人称按本行说话者与受话者求值。同一个‘我’在换说话者后可以指向另一人。显示名不决定词义、有生性或指称。\n\n本片专名为单词、单数不变形式，代词可选独立单数方案。不把此选择推广为所有语言的规律。没有上下文时保留缺口；同名、同音或不同表达指同一个体时仍保留结构歧义。\n\n");
        out.push_str("## 当前名字词形\n\n");
        for (i, record) in self.names.values().enumerate() {
            let word = self.project_form(&record.form)?;
            writeln!(out, "### 名字词条 {}\n\n作者标签与定义：\n", i + 1).unwrap();
            fence(
                &mut out,
                &format!("{}\n{}", record.request.label, record.request.definition),
            );
            writeln!(
                out,
                "{}，音位 /{}/。\n",
                word.spelling,
                spell(&word.parts.iter().flatten().copied().collect::<Vec<_>>())
            )
            .unwrap();
            out.push_str("<details>\n<summary>词项身份、形成与音变证据</summary>\n\n");
            fence(
                &mut out,
                &serde_json::to_string(&record.request).expect("closed name input"),
            );
            fence(
                &mut out,
                &serde_json::to_string(&word).expect("closed name word"),
            );
            out.push_str("</details>\n\n");
        }
        out.push_str("## 独立人称词与语法词界\n\n");
        if self.active_pronouns.is_some() {
            for role in [DeicticRole::Speaker, DeicticRole::Addressee] {
                let word = self.deictic_word(role)?;
                writeln!(
                    out,
                    "{}：{}，音位 /{}/。\n",
                    role_label(role),
                    word.spelling,
                    spell(&word.parts.iter().flatten().copied().collect::<Vec<_>>())
                )
                .unwrap();
            }
        } else {
            out.push_str("当前独立人称词已禁用；请求第一或第二人称时给出缺口。\n\n");
        }
        out.push_str("台词仍使用本语言的实际词序、数、时态与独立否定词。下面逐词证据分别保留语法词和词内形态；名字与代词不会自动变成复数或从世界资料猜语法。\n\n## 注释台词与练习\n\n练习：指出每行的说话者、句子主语、宾语、时态与否定；交换说话者/受话者后检查哪个指称改变。再独立分析原文，保留实际歧义。\n\n");
        for (i, line) in lines.iter().enumerate() {
            let utterance = self.realize(&line.meaning, &line.context)?;
            writeln!(
                out,
                "### 台词 {}\n\n{}\n\n音位 /{}/；分段 {}。\n",
                i + 1,
                utterance.surface(),
                utterance.phonemic(),
                utterance.segmentation()
            )
            .unwrap();
            writeln!(
                out,
                "说话者：{}；受话者：{}。\n\n主语：{}；谓词：{}；宾语：{}；{}，{}。\n",
                who(line.context.input().speaker.as_ref()),
                who(line.context.input().addressee.as_ref()),
                mention_label(&line.meaning.subject),
                predicate_label(self.lexical.resolve_predicate(&line.meaning.predicate)?),
                line.meaning
                    .object
                    .as_ref()
                    .map(mention_label)
                    .unwrap_or_else(|| "无".into()),
                if line.meaning.tense == Tense::Past {
                    "过去时"
                } else {
                    "现在时"
                },
                if line.meaning.polarity == Polarity::Negative {
                    "否定"
                } else {
                    "肯定"
                },
            )
            .unwrap();
            out.push_str("|词|音位|词内分段|用途|\n|---|---|---|---|\n");
            for word in &utterance.words {
                writeln!(
                    out,
                    "|{}|/{}/|{}|{}|",
                    word.spelling(),
                    spell(&word.phones()),
                    word.segmentation(),
                    token_label(word)
                )
                .unwrap();
            }
            out.push('\n');
            out.push_str("作者注释（不参与解析）：\n\n");
            fence(&mut out, &line.annotation);
            let reading = self.independent_reading(&utterance.surface(), &line.context);
            match &reading {
                ReferenceReading::Unique {
                    subject_referent,
                    object_referent,
                    ..
                } => {
                    writeln!(
                        out,
                        "独立分析：唯一结构读法。主语所指：{}；宾语所指：{}。\n",
                        who(subject_referent.as_ref()),
                        who(object_referent.as_ref())
                    )
                    .unwrap();
                }
                ReferenceReading::Ambiguous => {
                    out.push_str("独立分析：存在多个结构读法，保留歧义。\n\n")
                }
                ReferenceReading::Gap { gap } => {
                    writeln!(out, "独立分析缺口：{gap}。\n").unwrap();
                }
            }
            out.push_str("<details>\n<summary>本行上下文、意义、词形与独立分析证据</summary>\n\n");
            fence(
                &mut out,
                &serde_json::to_string(&utterance).expect("closed utterance"),
            );
            fence(
                &mut out,
                &serde_json::to_string(&reading).expect("closed reading"),
            );
            out.push_str("</details>\n\n");
        }
        Ok(out)
    }
}
fn role_label(role: DeicticRole) -> &'static str {
    match role {
        DeicticRole::Speaker => "说话者（第一人称）",
        DeicticRole::Addressee => "受话者（第二人称）",
    }
}
fn who(referent: Option<&ReferentId>) -> String {
    referent
        .map(|r| format!("个体 `{}`", r.key()))
        .unwrap_or_else(|| "未指定个体".into())
}
fn mention_label(mention: &Mention) -> String {
    match mention {
        Mention::Named { referent, .. } => format!("名字表达，指{}", who(Some(referent))),
        Mention::Deictic { role } => format!("{}表达", role_label(*role)),
        Mention::Common { phrase } => format!(
            "普通名词表达（{}）",
            if phrase.number == Number::Plural {
                "复数"
            } else {
                "单数"
            }
        ),
    }
}
fn predicate_label(predicate: Predicate) -> &'static str {
    match predicate {
        Predicate::Sleep => "睡觉",
        Predicate::Walk => "行走",
        Predicate::See => "看见",
        Predicate::Carry => "携带",
    }
}
fn token_label(token: &ReferenceToken) -> String {
    use super::super::Contribution;
    match token {
        ReferenceToken::Name { .. } => "专名（单数不变）".into(),
        ReferenceToken::Deictic { role, .. } => format!("{}独立词", role_label(*role)),
        ReferenceToken::Lexical { word } => word
            .parts
            .iter()
            .map(|part| match &part.contribution {
                Contribution::Legacy { contribution } => match contribution {
                    MorphKind::Root(crate::preview::Lexeme::Noun(noun)) => {
                        format!("{}词根", noun.gloss())
                    }
                    MorphKind::Root(crate::preview::Lexeme::Predicate(predicate)) => {
                        format!("{}词根", predicate_label(*predicate))
                    }
                    MorphKind::Singular => "单数（零形式）".into(),
                    MorphKind::Plural => "复数".into(),
                    MorphKind::Present => "现在时（零形式）".into(),
                    MorphKind::Past => "过去时".into(),
                    MorphKind::Negation => "否定".into(),
                    MorphKind::PolarQuestion => "是非疑问".into(),
                },
                Contribution::Root { .. } => "名词词根".into(),
                Contribution::Source { .. } => "构词来源".into(),
                Contribution::Number { number } => if *number == Number::Plural {
                    "复数"
                } else {
                    "单数（零形式）"
                }
                .into(),
                Contribution::Nominalizer { .. } => "参与者名词化".into(),
            })
            .collect::<Vec<_>>()
            .join(" + "),
    }
}
fn fence(out: &mut String, text: &str) {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let marker = "`".repeat(3.max(longest + 1));
    writeln!(out, "{marker}\n{text}\n{marker}\n").unwrap();
}
