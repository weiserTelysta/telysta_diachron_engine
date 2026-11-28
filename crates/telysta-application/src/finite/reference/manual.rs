use super::*;
use std::fmt::Write;
use telysta_core::preview::{MorphKind, Polarity};

fn block(out: &mut String, text: &str) {
    out.push_str(&super::super::code_block(text, "text"));
}
fn json(out: &mut String, value: &impl Serialize) {
    out.push_str(&super::super::code_block(
        &serde_json::to_string_pretty(value).expect("closed read projection"),
        "json",
    ));
}
fn evidence(out: &mut String, label: &str, value: &impl Serialize) {
    writeln!(out, "<details>\n<summary>{label}</summary>\n").unwrap();
    json(out, value);
    out.push_str("</details>\n\n");
}
fn morph(kind: MorphKind) -> String {
    match kind {
        MorphKind::Root(Lexeme::Noun(noun)) => format!("名词词根：{}", noun.gloss()),
        MorphKind::Root(Lexeme::Predicate(predicate)) => format!("谓词词根：{}", predicate.gloss()),
        MorphKind::Singular => "单数".into(),
        MorphKind::Plural => "复数".into(),
        MorphKind::Present => "现在时".into(),
        MorphKind::Past => "过去时".into(),
        MorphKind::Negation => "否定".into(),
        MorphKind::PolarQuestion => "是非疑问".into(),
    }
}
fn contributions(word: &LexicalWord) -> String {
    word.parts
        .iter()
        .map(|part| match &part.contribution {
            Contribution::Root { .. } => "词根".into(),
            Contribution::Source { role, .. } => match role {
                SourceRole::Root => "词根来源",
                SourceRole::Material => "材料来源",
                SourceRole::Head => "中心来源",
                SourceRole::Predicate => "谓词来源",
            }
            .into(),
            Contribution::Number { number } => if *number == Number::Singular {
                "单数"
            } else {
                "复数"
            }
            .into(),
            Contribution::Nominalizer { .. } => "主语参与者名词化".into(),
            Contribution::Legacy { contribution } => morph(*contribution),
        })
        .collect::<Vec<_>>()
        .join(" + ")
}
fn sense_label(catalog: &Catalog, sense: &SenseRef) -> String {
    catalog
        .lexical_component
        .senses
        .iter()
        .find(|s| &s.reference == sense)
        .map(|s| s.label.clone())
        .unwrap_or_else(|| serde_json::to_string(sense).unwrap())
}
fn nominal(catalog: &Catalog, expression: &NominalExpr) -> String {
    match expression {
        NominalExpr::Sense { sense } => sense_label(catalog, sense),
        NominalExpr::MadeOf { head, material } => format!(
            "以{}为材料的{}",
            sense_label(catalog, material),
            sense_label(catalog, head)
        ),
        NominalExpr::SubjectParticipantOf { predicate } => {
            format!("{}的主语参与者", predicate.0.lexeme().gloss())
        }
    }
}
fn phrase(catalog: &Catalog, phrase: &LexicalNounPhrase) -> String {
    format!(
        "{}（{}）",
        nominal(catalog, &phrase.nominal),
        if phrase.number == Number::Singular {
            "单数"
        } else {
            "复数"
        }
    )
}
fn mention(catalog: &Catalog, value: &Mention) -> String {
    match value {
        Mention::Common { phrase: value } => phrase(catalog, value),
        Mention::Named { name, referent } => format!(
            "专名 {} → {}",
            catalog
                .names
                .iter()
                .find(|n| n.record.request.id == *name)
                .map(|n| n.record.request.label.clone())
                .unwrap_or_else(|| serde_json::to_string(name).unwrap()),
            serde_json::to_string(referent).unwrap()
        ),
        Mention::Deictic { role } => match role {
            DeicticRole::Speaker => "本行说话者（第一人称）",
            DeicticRole::Addressee => "本行受话者（第二人称）",
        }
        .into(),
    }
}
fn answer(out: &mut String, catalog: &Catalog, plan: &SentencePlan) {
    let (subject, predicate, object, tense, polarity) = match plan {
        SentencePlan::Bootstrap { utterance } => {
            let m = utterance.meaning();
            (
                format!("{}（{:?}）", m.subject.noun.gloss(), m.subject.number),
                m.predicate.gloss().to_owned(),
                m.object
                    .map(|p| format!("{}（{:?}）", p.noun.gloss(), p.number))
                    .unwrap_or_else(|| "无".into()),
                m.tense,
                m.polarity,
            )
        }
        SentencePlan::Lexical { utterance } => {
            let m = &utterance.meaning;
            (
                phrase(catalog, &m.subject),
                m.predicate.0.lexeme().gloss().to_owned(),
                m.object
                    .as_ref()
                    .map(|p| phrase(catalog, p))
                    .unwrap_or_else(|| "无".into()),
                m.tense,
                m.polarity,
            )
        }
        SentencePlan::Reference { utterance } => {
            let m = &utterance.meaning;
            (
                mention(catalog, &m.subject),
                m.predicate.0.lexeme().gloss().to_owned(),
                m.object
                    .as_ref()
                    .map(|m| mention(catalog, m))
                    .unwrap_or_else(|| "无".into()),
                m.tense,
                m.polarity,
            )
        }
    };
    block(
        out,
        &format!(
            "答案：主语 {subject}；谓词 {predicate}；宾语 {object}；{}；{}。",
            if tense == Tense::Past {
                "过去时"
            } else {
                "现在时"
            },
            if polarity == Polarity::Negative {
                "否定"
            } else {
                "肯定"
            }
        ),
    );
}
fn view(out: &mut String, catalog: &Catalog, value: &EvaluationView) {
    if let Some(sentence) = &value.sentence {
        block(
            out,
            &format!(
                "表面句：{}\n音位读音：/{}/\n词素分段：{}",
                sentence.surface, sentence.phonemic, sentence.segmentation
            ),
        );
        answer(out, catalog, &sentence.plan);
        out.push_str("逐词说明（Ø表示该贡献在此处没有可听音段）：\n\n");
        match &sentence.plan {
            SentencePlan::Bootstrap { utterance } => {
                for (index, word) in utterance.words().iter().enumerate() {
                    block(
                        out,
                        &format!(
                            "{}. {} /{}/：{}",
                            index + 1,
                            word.surface(),
                            word.segments()
                                .into_iter()
                                .map(Segment::symbol)
                                .collect::<String>(),
                            word.morphs()
                                .iter()
                                .map(|m| morph(m.kind()))
                                .collect::<Vec<_>>()
                                .join(" + ")
                        ),
                    );
                }
            }
            SentencePlan::Lexical { utterance } => {
                for (index, word) in utterance.words.iter().enumerate() {
                    block(
                        out,
                        &format!(
                            "{}. {} /{}/ [{}]：{}",
                            index + 1,
                            word.spelling,
                            word.phonemic(),
                            word.segmentation(),
                            contributions(word)
                        ),
                    );
                }
            }
            SentencePlan::Reference { utterance } => {
                for (index, token) in utterance.words.iter().enumerate() {
                    let explanation = match token {
                        ReferenceToken::Lexical { word } => contributions(word),
                        ReferenceToken::Name { .. } => "专名词形；个体由本行命名关联确定".into(),
                        ReferenceToken::Deictic { role, .. } => match role {
                            DeicticRole::Speaker => "第一人称词：本行说话者",
                            DeicticRole::Addressee => "第二人称词：本行受话者",
                        }
                        .into(),
                    };
                    block(
                        out,
                        &format!(
                            "{}. {} /{}/ [{}]：{}",
                            index + 1,
                            token.spelling(),
                            token
                                .phones()
                                .into_iter()
                                .map(Segment::symbol)
                                .collect::<String>(),
                            token.segmentation(),
                            explanation
                        ),
                    );
                }
            }
        }
        match &value.reading {
            Some(ReadingView::Gap { code }) => block(
                out,
                &format!("独立读法：缺口或歧义 {code:?}。生成成功不能据此选择唯一读法。"),
            ),
            Some(_) => out.push_str("独立读法：在给定语境和当前支持范围内唯一。\n\n"),
            None => out.push_str("尚无独立读法。\n\n"),
        }
    } else {
        out.push_str("此输入在该语言位置尚不能得到唯一可用表达：\n\n");
        json(out, &value.evaluation);
    }
    evidence(out, "完整输入、分析与来源位置", value);
}
fn form(out: &mut String, label: &str, form: &lexical::FormView) {
    block(
        out,
        &format!(
            "{label}：{}\n音位 /{}/；分段 {}。",
            form.surface, form.phonemic, form.segmentation
        ),
    );
    if !form.homophones.is_empty() || !form.homographs.is_empty() {
        out.push_str("存在同音或同形的已登记完整形式；整句是否歧义须以独立分析为准。\n\n");
    }
}
pub(super) fn build(loaded: &LoadedFiniteProject, report: &ProjectReport) -> Result<String> {
    if report.snapshot.history_head != *loaded.project.head()
        || report.snapshot.state_semantic_hash != *loaded.project.state_hash()
    {
        return Err(invalid("manual snapshot does not match actual project"));
    }
    let mut out=String::from("# 已保存语言使用手册\n\n本文对应当前保存修订。拼写、实际读音、造词、句用、原始台词和作者确认分别说明。\n\n");
    evidence(
        &mut out,
        "项目版本与追踪",
        &serde_json::json!({"projectId":loaded.project.project_id(),"languageId":loaded.project.language_id(),"branch":loaded.project.active_branch(),"historyHead":loaded.project.head(),"stateSemanticHash":loaded.project.state_hash(),"authority":loaded.authority,"workspaceRoot":report.workspace_root,"snapshot":report.snapshot}),
    );
    out.push_str("## 读音与拼写\n\n词条分别列出拼写、音位读音和词素分段；词间空格保留真实语法词界。保守拼写可以保持旧写法，同时实际读音已经改变。词素贡献与音段来源见各项追踪。\n\n## 普通名词与义项\n\n同一词形可以有多个不同义项；标签相同不合并身份。材料复合与谓词主语参与者名词化属于显式构词关系，能拼合不自动决定作者释义。\n\n");
    for (index, entry) in report.catalog.lexical_component.senses.iter().enumerate() {
        writeln!(out, "### 义项 {}\n", index + 1).unwrap();
        block(&mut out, &format!("{}\n{}", entry.label, entry.definition));
        form(&mut out, "单数", &entry.singular);
        form(&mut out, "复数", &entry.plural);
        evidence(&mut out, "义项身份、构词关系与完整词形", entry);
    }
    out.push_str("## 谓词及语法词界\n\n比较现在与过去的完整谓词表达；时态可能由词内形态或独立语法词承担。否定及主宾语位置见后面的实际例句，不由词序名称推定表达机制。\n\n");
    for entry in &report.catalog.lexical_component.predicates {
        writeln!(out, "### {}\n", entry.label).unwrap();
        form(&mut out, "词根", &entry.root);
        form(&mut out, "现在", &entry.present);
        form(&mut out, "过去", &entry.past);
    }
    out.push_str("## 专名与人物、说话者\n\n专名词形、世界中的个体和交际角色分别保存。当前支持单词、单数不变专名，以及可选的独立单数第一、第二人称词。第一人称随每行说话者改变指称；同名两人或同一人的多种表达仍可能形成结构歧义。\n\n");
    if !report.snapshot.reference_enabled {
        out.push_str("当前语言位置尚未启用专名和交际角色层；其他历史位置的场景与资料仍保留。\n\n");
    }
    for (index, entry) in report.catalog.names.iter().enumerate() {
        writeln!(out, "### 专名词条 {}\n", index + 1).unwrap();
        block(
            &mut out,
            &format!(
                "{}\n{}",
                entry.record.request.label, entry.record.request.definition
            ),
        );
        form(&mut out, "当前名字词形", &entry.form);
        evidence(&mut out, "名字形成位置、来源与未来音变", entry);
    }
    if report.snapshot.reference_enabled && report.catalog.deictic_words.is_empty() {
        out.push_str("当前独立人称词已禁用，不能自动改用名字或省略主语。\n\n");
    }
    for entry in &report.catalog.deictic_words {
        form(
            &mut out,
            match entry.role {
                DeicticRole::Speaker => "第一人称",
                DeicticRole::Addressee => "第二人称",
            },
            &entry.form,
        );
    }
    out.push_str("## 渐进例句与练习\n\n练习：先找出主语、宾语、数量、时态和否定，再对照答案及逐词贡献。每个例句都由本修订生成，再用表面文本独立分析；遇到歧义保留歧义。\n\n");
    for (index, lesson) in report.lessons.iter().enumerate() {
        writeln!(out, "### 练习 {}\n", index + 1).unwrap();
        match lesson {
            EvaluationAttempt::View { value } => view(&mut out, &report.catalog, value),
            EvaluationAttempt::InputError { error } => {
                out.push_str("此例当前无法构造：\n\n");
                json(&mut out, error);
            }
        }
    }
    out.push_str("## 保存的短场景\n\n行的顺序和语境属于场景修订；只改语境也建立新来源。原始台词及其资料快照继续保留，当前读法按原始语境重新计算。练习：交换说话者和受话者，检查哪些指称改变。\n\n");
    for (index, scene) in report.scenes.iter().enumerate() {
        writeln!(out, "### 场景 {}\n", index + 1).unwrap();
        block(&mut out, &format!("{}\n{}", scene.label, scene.annotation));
        for (line_index, line) in scene.lines.iter().enumerate() {
            writeln!(out, "#### 台词 {}\n", line_index + 1).unwrap();
            let source = report
                .sources
                .iter()
                .find(|s| s.source.id == line.source_id)
                .ok_or_else(|| invalid("Scene line lacks actual retained source"))?;
            block(&mut out, &source.source.annotation);
            out.push_str("原始输入与保存时语境：\n\n");
            json(&mut out, &source.source.input);
            if let Some(context) = &source.source.source_reference_context {
                evidence(&mut out, "台词保存时的角色资料", context);
            }
            out.push_str("来源位置的读法：\n\n");
            view(&mut out, &report.catalog, &source.source_view);
            out.push_str("当前位置、原始语境下的读法：\n\n");
            view(&mut out, &report.catalog, &source.current_view);
        }
        evidence(&mut out, "场景、行与来源身份", scene);
    }
    evidence(
        &mut out,
        "全部场景修订及角色资料历史",
        &serde_json::json!({"sceneHistory":report.scene_history,"referentHistory":report.referent_history}),
    );
    out.push_str("## 作者材料、来源与当前读法\n\n未决原文保持原拼写，不自动猜测词义或读音。已从当前场景移除的行仍能在历史来源中找到。\n\n");
    for (index, source) in report.sources.iter().enumerate() {
        writeln!(out, "### 来源 {}\n", index + 1).unwrap();
        block(&mut out, &source.source.annotation);
        json(&mut out, &source.source.input);
        out.push_str("来源读法：\n\n");
        view(&mut out, &report.catalog, &source.source_view);
        out.push_str("当前读法：\n\n");
        view(&mut out, &report.catalog, &source.current_view);
        evidence(
            &mut out,
            "原始来源与摘要",
            &serde_json::json!({"source":source.source,"sourceHash":source.source_hash,"working":source.working,"retainedByScene":source.retained_by_scene}),
        );
    }
    out.push_str("## 作者确认的意图\n\n作者意图与原文读法分别展示。确认一个名字或意义，不使未知原文自动可读，也不替换原台词语境。\n\n");
    for (index, canon) in report.canon.active.iter().enumerate() {
        writeln!(out, "### 确认 {}\n", index + 1).unwrap();
        out.push_str("原文的当前读法：\n\n");
        view(&mut out, &report.catalog, &canon.current_source);
        out.push_str("独立的作者意图：\n\n");
        match &canon.intent {
            IntentView::Meaning { value } => view(&mut out, &report.catalog, value),
            IntentView::NamedReferent {
                form: value,
                context,
                ..
            } => {
                form(&mut out, "所确认的名字词形", value);
                evidence(&mut out, "确认时独立语境与资料", context);
            }
            IntentView::UndecidedSpelling {} => out.push_str("含义及读音未决，仅保留原拼写。\n\n"),
            value => json(&mut out, value),
        }
        evidence(
            &mut out,
            "确认记录、原始来源及独立语境",
            &canon.confirmation,
        );
    }
    evidence(&mut out, "确认与撤销历史", &report.canon.decisions);
    for (label, value) in [
        ("临时句用查询", report.query.as_ref()),
        ("独立原文分析", report.analysis.as_ref()),
    ] {
        if let Some(value) = value {
            writeln!(out, "## {label}\n").unwrap();
            view(&mut out, &report.catalog, value);
        }
    }
    if let Some(value) = &report.formation {
        out.push_str("## 临时构词预览\n\n此表达尚未登记为新词条。\n\n");
        json(&mut out, value);
    }
    if let Some(value) = &report.prepared_command {
        out.push_str(
            "## 待预览的作者草稿\n\n草稿尚未预留身份或保存；须检查完整修改预览并显式提交。\n\n",
        );
        json(&mut out, value);
    }
    if let Some(value) = &report.comparison {
        out.push_str("## 分支与真实共同祖先对照\n\n相同输入分别在三方实际语言位置求值；缺席形式保持缺口。\n\n");
        for side in [&value.ancestor, &value.current, &value.other] {
            block(&mut out, &side.label);
            view(&mut out, &side.catalog, &side.sentence);
        }
        evidence(&mut out, "三方完整词形与历史路径", value);
    }
    if let Some(value) = &report.impact {
        out.push_str("## 尚未提交的修改影响\n\n词形、独立读法、台词来源、角色资料、场景行与确认状态分别比较。以下为同一请求的纯候选，未保存。\n\n");
        json(&mut out, value);
    }
    Ok(out)
}
