use super::super::query::Budget;
use super::*;

#[derive(Clone)]
enum Slot {
    Subject,
    Object,
    Fixed(Box<LexicalWord>),
}
#[derive(Clone)]
struct Path {
    mention: Option<Mention>,
    end: usize,
    animate: bool,
}
#[derive(Clone)]
struct Partial {
    slot: usize,
    cursor: usize,
    subject: Option<Path>,
    object: Option<Path>,
}
impl ReferenceLanguage {
    // Actual typed contributions determine the NP slots, order and fixed words.
    // This does not replace substrings or maintain a second grammar table.
    fn plan(&self, predicate: Predicate, tense: Tense, polarity: Polarity) -> R<Vec<Slot>> {
        let witness = Meaning {
            subject: NounPhrase {
                noun: Noun::Person,
                number: Number::Singular,
            },
            predicate,
            object: predicate.is_transitive().then_some(NounPhrase {
                noun: Noun::House,
                number: Number::Singular,
            }),
            tense,
            polarity,
            speech_act: SpeechAct::Statement,
        };
        let utterance = self
            .lexical
            .base
            .realize(&witness)
            .map_err(|e| invalid(e.to_string()))?;
        Ok(utterance
            .words()
            .iter()
            .map(|word| {
                if word.morphs().iter().any(|part| {
                    part.kind() == MorphKind::Root(crate::preview::Lexeme::Noun(Noun::Person))
                }) {
                    Slot::Subject
                } else if word.morphs().iter().any(|part| {
                    part.kind() == MorphKind::Root(crate::preview::Lexeme::Noun(Noun::House))
                }) {
                    Slot::Object
                } else {
                    Slot::Fixed(Box::new(
                        self.lexical.legacy_word(
                            &word
                                .morphs()
                                .iter()
                                .map(|part| part.kind())
                                .collect::<Vec<_>>(),
                        ),
                    ))
                }
            })
            .collect())
    }
    fn nominal(
        &self,
        mention: &Mention,
        context: &ReferenceContext,
    ) -> R<(Vec<ReferenceToken>, bool)> {
        self.resolve_mention(mention, context)?;
        Ok(match mention {
            Mention::Common { phrase } => (
                self.lexical
                    .nominal(phrase)?
                    .into_iter()
                    .map(|word| ReferenceToken::Lexical { word })
                    .collect(),
                self.lexical.animate(&phrase.nominal)?,
            ),
            Mention::Named { name, .. } => (
                vec![ReferenceToken::Name {
                    word: self.name_word(name)?,
                }],
                self.names[name].form.animate,
            ),
            Mention::Deictic { role } => (
                vec![ReferenceToken::Deictic {
                    role: *role,
                    word: self.deictic_word(*role)?,
                }],
                self.pronoun_form(*role)?.animate,
            ),
        })
    }
    pub fn realize(
        &self,
        meaning: &ReferenceMeaning,
        context: &ReferenceContext,
    ) -> R<ReferenceUtterance> {
        context.check_scope(self)?;
        if meaning.speech_act != SpeechAct::Statement {
            return Err(ReferenceError::UnsupportedSpeechAct);
        }
        let predicate = self.lexical.resolve_predicate(&meaning.predicate)?;
        if predicate.is_transitive() != meaning.object.is_some() {
            return Err(ReferenceError::ValencyMismatch);
        }
        let (subject, animate) = self.nominal(&meaning.subject, context)?;
        if !animate {
            return Err(ReferenceError::AnimateSubjectRequired);
        }
        let object = meaning
            .object
            .as_ref()
            .map(|object| self.nominal(object, context))
            .transpose()?
            .map(|pair| pair.0);
        let mut words = vec![];
        for slot in self.plan(predicate, meaning.tense, meaning.polarity)? {
            match slot {
                Slot::Subject => words.extend(subject.clone()),
                Slot::Object => words.extend(
                    object
                        .as_ref()
                        .expect("validated transitive object")
                        .clone(),
                ),
                Slot::Fixed(word) => words.push(ReferenceToken::Lexical { word: *word }),
            }
        }
        let result = ReferenceUtterance {
            schema_version: "telysta-reference-utterance.v1",
            snapshot: self.fingerprint.clone(),
            meaning: meaning.clone(),
            context: context.input().clone(),
            subject_referent: self.resolve_mention(&meaning.subject, context)?,
            object_referent: meaning
                .object
                .as_ref()
                .map(|object| self.resolve_mention(object, context))
                .transpose()?
                .flatten(),
            words,
        };
        if result.words.len() > 7 || result.surface().len() > 2048 {
            return Err(ReferenceError::InputTooLong);
        }
        Ok(result)
    }
    fn paths(
        &self,
        tokens: &[&str],
        at: usize,
        context: &ReferenceContext,
        budget: &mut Budget,
    ) -> R<Vec<Path>> {
        let mut out = self
            .lexical
            .noun_paths_with_budget(tokens, at, budget)?
            .into_iter()
            .map(|path| Path {
                mention: Some(Mention::Common {
                    phrase: path.phrase,
                }),
                end: path.end,
                animate: path.animate,
            })
            .collect::<Vec<_>>();
        for (id, record) in &self.names {
            budget.spend()?;
            let word = self.project_form(&record.form)?;
            if tokens.get(at).is_none_or(|token| *token != word.spelling) {
                continue;
            }
            let pairs: Vec<_> = context
                .input()
                .names
                .iter()
                .filter(|pair| &pair.name == id)
                .collect();
            if pairs.is_empty() {
                out.push(Path {
                    mention: None,
                    end: at + 1,
                    animate: record.form.animate,
                });
            }
            for pair in pairs {
                budget.spend()?;
                out.push(Path {
                    mention: Some(Mention::Named {
                        name: id.clone(),
                        referent: pair.referent.clone(),
                    }),
                    end: at + 1,
                    animate: record.form.animate,
                });
            }
        }
        if self.active_pronouns.is_some() {
            for role in [DeicticRole::Speaker, DeicticRole::Addressee] {
                budget.spend()?;
                let form = self.pronoun_form(role)?;
                let word = self.project_form(form)?;
                if tokens.get(at).is_some_and(|token| *token == word.spelling) {
                    let mention = Mention::Deictic { role };
                    let mention = match self.resolve_mention(&mention, context) {
                        Ok(_) => Some(mention),
                        Err(ReferenceError::MissingRole(_)) => None,
                        Err(error) => return Err(error),
                    };
                    out.push(Path {
                        mention,
                        end: at + 1,
                        animate: form.animate,
                    });
                }
            }
        }
        Ok(out)
    }
    /// Independent recognition: no target Meaning is an argument. The shared
    /// budget covers NP candidate/split checks and complete sentence search.
    /// Exhaustion never returns a partially searched unique reading.
    pub fn analyze_with_budget(
        &self,
        text: &str,
        context: &ReferenceContext,
        limit: usize,
    ) -> R<ReferenceUtterance> {
        context.check_scope(self)?;
        if text.len() > 2048 {
            return Err(ReferenceError::InputTooLong);
        }
        let tokens: Vec<_> = text.split_whitespace().collect();
        if !(2..=7).contains(&tokens.len()) {
            return Err(ReferenceError::MalformedSentence);
        }
        let mut budget = Budget { remaining: limit };
        let paths = (0..tokens.len())
            .map(|at| self.paths(&tokens, at, context, &mut budget))
            .collect::<R<Vec<_>>>()?;
        let mut known = vec![false; tokens.len()];
        for (start, candidates) in paths.iter().enumerate() {
            for path in candidates {
                known[start..path.end].fill(true);
            }
        }
        let mut plans = vec![];
        for predicate in Predicate::ALL {
            for tense in [Tense::Present, Tense::Past] {
                for polarity in [Polarity::Positive, Polarity::Negative] {
                    budget.spend()?;
                    let plan = self.plan(predicate, tense, polarity)?;
                    for slot in &plan {
                        if let Slot::Fixed(word) = slot {
                            for (at, token) in tokens.iter().enumerate() {
                                if *token == word.spelling {
                                    known[at] = true;
                                }
                            }
                        }
                    }
                    plans.push((predicate, tense, polarity, plan));
                }
            }
        }
        if let Some((at, _)) = known.iter().enumerate().find(|(_, known)| !**known) {
            return Err(ReferenceError::UnknownWord(tokens[at].into()));
        }
        let mut found = None;
        let mut unresolved_complete = false;
        let mut inanimate_complete = false;
        for (predicate, tense, polarity, plan) in plans {
            let mut stack = vec![Partial {
                slot: 0,
                cursor: 0,
                subject: None,
                object: None,
            }];
            while let Some(state) = stack.pop() {
                budget.spend()?;
                if state.slot == plan.len() {
                    if state.cursor != tokens.len() {
                        continue;
                    }
                    let subject = state.subject.expect("every grammar plan has a subject");
                    if !subject.animate {
                        inanimate_complete = true;
                        continue;
                    }
                    let Some(subject) = subject.mention else {
                        unresolved_complete = true;
                        continue;
                    };
                    let object = match state.object {
                        Some(Path {
                            mention: Some(object),
                            ..
                        }) => Some(object),
                        Some(_) => {
                            unresolved_complete = true;
                            continue;
                        }
                        None => None,
                    };
                    let meaning = ReferenceMeaning {
                        subject,
                        object,
                        predicate: self.lexical.predicate(predicate),
                        tense,
                        polarity,
                        speech_act: SpeechAct::Statement,
                    };
                    if found.as_ref().is_some_and(|prior| prior != &meaning) {
                        return Err(ReferenceError::AmbiguousSurface);
                    }
                    found = Some(meaning);
                    continue;
                }
                match &plan[state.slot] {
                    Slot::Fixed(word) => {
                        if tokens
                            .get(state.cursor)
                            .is_some_and(|token| *token == word.spelling)
                        {
                            stack.push(Partial {
                                slot: state.slot + 1,
                                cursor: state.cursor + 1,
                                ..state
                            });
                        }
                    }
                    slot => {
                        if let Some(candidates) = paths.get(state.cursor) {
                            for path in candidates {
                                budget.spend()?;
                                let mut next = state.clone();
                                next.slot += 1;
                                next.cursor = path.end;
                                if matches!(slot, Slot::Subject) {
                                    next.subject = Some(path.clone());
                                } else {
                                    next.object = Some(path.clone());
                                }
                                stack.push(next);
                            }
                        }
                    }
                }
            }
        }
        if unresolved_complete {
            return Err(ReferenceError::MissingContext);
        }
        let meaning = found.ok_or(if inanimate_complete {
            ReferenceError::AnimateSubjectRequired
        } else {
            ReferenceError::MalformedSentence
        })?;
        let utterance = self.realize(&meaning, context)?;
        if utterance.surface() != tokens.join(" ") {
            return Err(invalid(
                "inverse relation disagrees with forward realization",
            ));
        }
        Ok(utterance)
    }
    pub fn analyze(&self, text: &str, context: &ReferenceContext) -> R<ReferenceUtterance> {
        self.analyze_with_budget(text, context, super::super::ANALYSIS_BUDGET)
    }
}
