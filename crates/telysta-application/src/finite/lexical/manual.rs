use super::*;
use std::fmt::Write;

fn meaning(p: &FiniteProject, view: &EvaluationView) -> Option<LexicalMeaning> {
    match view.sentence.as_ref().map(|v| &v.plan) {
        Some(SentencePlan::Lexical { utterance }) => Some(utterance.meaning.clone()),
        Some(SentencePlan::Bootstrap { utterance }) => Some(compare::adapt(p, utterance.meaning())),
        None => None,
    }
}
pub(super) fn build(loaded: &LoadedFiniteProject, report: &LexicalProjectReport) -> Result<String> {
    let p = &loaded.project;
    let mut out=format!("# 已保存语言使用手册\n\n项目：{}\n\n语言：{}\n\n分支：{}\n\n历史 head：{}\n\n档案 authority：{}\n\n",p.project_id().as_str(),p.language_id().as_str(),p.active_branch().as_str(),p.head(),loaded.authority);
    let mut examples = report
        .query
        .iter()
        .filter(|q| &q.history_head == p.head())
        .chain(report.samples.iter().map(|s| &s.current_view))
        .filter_map(|v| meaning(p, v))
        .take(8)
        .collect::<Vec<_>>();
    // A newly enabled language already has a usable core vocabulary. Teach
    // actual supported forms even before the author saves a sentence sample.
    if examples.is_empty() {
        if let Some(l) = p.lexical_component() {
            let preferred = |animate| {
                report
                    .catalog
                    .senses
                    .iter()
                    .find(|s| {
                        s.record.is_some()
                            && s.animate == animate
                            && s.singular.surface.len() <= 128
                    })
                    .map(|s| s.reference.clone())
            };
            let actor = preferred(true).unwrap_or_else(|| l.noun(Noun::Person));
            let object = preferred(false).unwrap_or_else(|| l.noun(Noun::House));
            let phrase = |sense, number| LexicalNounPhrase {
                nominal: NominalExpr::Sense { sense },
                number,
            };
            let simple = LexicalMeaning {
                subject: phrase(actor.clone(), Number::Singular),
                predicate: l.predicate(Predicate::Sleep),
                object: None,
                polarity: Polarity::Positive,
                tense: Tense::Present,
                speech_act: SpeechAct::Statement,
            };
            let mut past = simple.clone();
            past.subject.number = Number::Plural;
            past.predicate = l.predicate(Predicate::Walk);
            past.tense = Tense::Past;
            past.polarity = Polarity::Negative;
            let mut compound = simple.clone();
            compound.predicate = l.predicate(Predicate::Carry);
            compound.tense = Tense::Past;
            compound.object = Some(LexicalNounPhrase {
                nominal: NominalExpr::MadeOf {
                    head: object.clone(),
                    material: l.noun(Noun::Stone),
                },
                number: Number::Plural,
            });
            let mut derived = simple.clone();
            derived.subject.nominal = NominalExpr::SubjectParticipantOf {
                predicate: l.predicate(Predicate::Carry),
            };
            derived.predicate = l.predicate(Predicate::See);
            derived.object = Some(phrase(object, Number::Singular));
            derived.polarity = Polarity::Negative;
            examples.extend(
                [simple, past, compound, derived]
                    .into_iter()
                    .filter(|m| l.realize(m).is_ok()),
            );
        }
    }
    if let Some(l) = p.lexical_component() {
        out.push_str(&l.teaching_content(&examples).map_err(invalid)?);
    } else {
        out.push_str("当前分支尚未启用扩展词汇层；其他分支的原文、义项来源与确认记录继续保留。下列为此历史位置的既有语言。\n\n");
        let mut legacy = report
            .query
            .iter()
            .filter(|q| &q.history_head == p.head())
            .chain(report.samples.iter().map(|s| &s.current_view))
            .filter_map(|v| match v.sentence.as_ref().map(|u| &u.plan) {
                Some(SentencePlan::Bootstrap { utterance }) => Some(utterance.meaning().clone()),
                _ => None,
            })
            .take(8)
            .collect::<Vec<_>>();
        if legacy.is_empty() {
            for predicate in Predicate::ALL {
                legacy.push(Meaning {
                    subject: NounPhrase {
                        noun: Noun::Person,
                        number: if predicate == Predicate::Walk {
                            Number::Plural
                        } else {
                            Number::Singular
                        },
                    },
                    predicate,
                    object: predicate.is_transitive().then_some(NounPhrase {
                        noun: Noun::House,
                        number: Number::Plural,
                    }),
                    polarity: if predicate == Predicate::Walk {
                        Polarity::Negative
                    } else {
                        Polarity::Positive
                    },
                    tense: if predicate == Predicate::Sleep {
                        Tense::Present
                    } else {
                        Tense::Past
                    },
                    speech_act: SpeechAct::Statement,
                });
            }
        }
        let body = p.bootstrap_language().manual(&legacy).map_err(invalid)?;
        out.push_str(
            body.strip_prefix(super::super::PREVIEW_MANUAL_PREFIX)
                .unwrap_or(&body),
        );
    }
    out.push_str("\n## 保存的作者材料与当前读法\n\n原始输入与来源证据保持，当前分析和作者确认分别列出。生成成功不证明读法唯一。\n\n");
    for (i, s) in report.samples.iter().enumerate() {
        writeln!(out, "### 材料 {}\n\n", i + 1).unwrap();
        out.push_str(&super::super::code_block(
            &serde_json::to_string_pretty(&s.source).expect("saved source"),
            "json",
        ));
        for (label, v) in [
            ("来源位置的原输入", &s.source_view),
            ("当前位置的同一输入", &s.current_view),
        ] {
            writeln!(out, "{label}（{}）：\n", v.history_head).unwrap();
            if let Some(u) = &v.sentence {
                out.push_str(&super::super::code_block(
                    &format!(
                        "表面句：{}\n读音：/{}/\n分段：{}",
                        u.surface, u.phonemic, u.segmentation
                    ),
                    "text",
                ));
            }
            out.push_str(&super::super::code_block(
                &serde_json::to_string(&v.evaluation).unwrap(),
                "json",
            ));
            out.push_str(&super::super::code_block(
                &serde_json::to_string(&v.reading).unwrap(),
                "json",
            ));
        }
    }
    out.push_str("\n## 作者确认\n\n关联义项或意义属于作者意图，原文的当前读法独立展示；未决拼写不自动获得读音。\n\n");
    out.push_str(&super::super::code_block(
        &serde_json::to_string_pretty(&report.canon).unwrap(),
        "json",
    ));
    if report.formation.is_some() {
        out.push_str(
            "\n## 临时构词预览\n\n此表达没有分配永久词项/义项身份；显式造词提交才会保存。\n\n",
        );
        out.push_str(&super::super::code_block(
            &serde_json::to_string_pretty(&report.formation).unwrap(),
            "json",
        ));
    }
    if report.query.is_some() || report.analysis.is_some() {
        out.push_str("\n## 临时查询与独立分析\n\n以下输入按所列历史位置求值，尚未存入作者材料；未能分析的原文仍完整保留。\n\n");
        for (label, value) in [
            ("查询", report.query.as_ref()),
            ("独立分析", report.analysis.as_ref()),
        ] {
            if let Some(value) = value {
                writeln!(out, "{label}：\n").unwrap();
                out.push_str(&super::super::code_block(
                    &serde_json::to_string_pretty(value).unwrap(),
                    "json",
                ));
            }
        }
    }
    if report.prepared_command.is_some() {
        out.push_str("\n## 造词草稿\n\n下列为候选提交参数，身份尚未保留，尚未保存；完整有效性以修改预览和正式提交为准。\n\n");
        out.push_str(&super::super::code_block(
            &serde_json::to_string_pretty(&report.prepared_command).unwrap(),
            "json",
        ));
    }
    if report.comparison.is_some() {
        out.push_str("\n## 历史分支对照\n\n");
        out.push_str(&super::super::code_block(
            &serde_json::to_string_pretty(&report.comparison).unwrap(),
            "json",
        ));
    }
    if report.impact.is_some() {
        out.push_str(
            "\n## 修改影响预览\n\n候选结果尚未提交，来源输入、作者意图及可用义项分别比较。\n\n",
        );
        out.push_str(&super::super::code_block(
            &serde_json::to_string_pretty(&report.impact).unwrap(),
            "json",
        ));
    }
    Ok(out)
}
