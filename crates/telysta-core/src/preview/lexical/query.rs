use super::*;

#[derive(Clone)]
pub(super) struct NounPath {
    pub(super) phrase: LexicalNounPhrase,
    pub(super) end: usize,
    pub(super) animate: bool,
}
pub(super) struct Budget {
    pub(super) remaining: usize,
}
impl Budget {
    pub(super) fn spend(&mut self) -> Result<()> {
        if self.remaining == 0 {
            return Err(LexicalError::AnalysisBudgetExhausted);
        }
        self.remaining -= 1;
        Ok(())
    }
}
fn remember(found: &mut Option<LexicalMeaning>, candidate: LexicalMeaning) -> Result<()> {
    if let Some(prior) = found {
        if prior != &candidate {
            return Err(LexicalError::AmbiguousSurface);
        }
    } else {
        *found = Some(candidate);
    }
    Ok(())
}
impl LexicalLanguage {
    pub fn validate_meaning(&self, meaning: &LexicalMeaning) -> Result<()> {
        if meaning.speech_act != SpeechAct::Statement {
            return Err(LexicalError::UnsupportedSpeechAct);
        }
        let predicate = self.resolve_predicate(&meaning.predicate)?;
        if predicate.is_transitive() != meaning.object.is_some() {
            return Err(LexicalError::ValencyMismatch);
        }
        if !self.animate(&meaning.subject.nominal)? {
            return Err(LexicalError::AnimateSubjectRequired);
        }
        if let Some(object) = &meaning.object {
            self.animate(&object.nominal)?;
        }
        Ok(())
    }
    pub fn realize(&self, meaning: &LexicalMeaning) -> Result<LexicalUtterance> {
        self.validate_meaning(meaning)?;
        let predicate = self.resolve_predicate(&meaning.predicate)?;
        let mut words = self.nominal(&meaning.subject)?;
        if self.profile() == ProfileId::AgglutinativeV1 {
            if let Some(object) = &meaning.object {
                words.extend(self.nominal(object)?);
            }
            if meaning.polarity == Polarity::Negative {
                words.push(self.legacy_word(&[MorphKind::Negation]));
            }
            words.push(self.legacy_word(&[
                MorphKind::Root(Lexeme::Predicate(predicate)),
                if meaning.tense == Tense::Present {
                    MorphKind::Present
                } else {
                    MorphKind::Past
                },
            ]));
        } else {
            if meaning.tense == Tense::Past {
                words.push(self.legacy_word(&[MorphKind::Past]));
            }
            if meaning.polarity == Polarity::Negative {
                words.push(self.legacy_word(&[MorphKind::Negation]));
            }
            let mut kinds = vec![MorphKind::Root(Lexeme::Predicate(predicate))];
            if meaning.tense == Tense::Present {
                kinds.push(MorphKind::Present);
            }
            words.push(self.legacy_word(&kinds));
            if let Some(object) = &meaning.object {
                words.extend(self.nominal(object)?);
            }
        }
        if words.iter().map(|w| w.spelling.len()).sum::<usize>() + words.len() - 1 > 2048 {
            return Err(LexicalError::InputTooLong);
        }
        Ok(LexicalUtterance {
            schema_version: "telysta-lexical-utterance.v1",
            snapshot: self.fingerprint.clone(),
            meaning: meaning.clone(),
            words,
        })
    }
    pub fn sense_refs(&self) -> Vec<SenseRef> {
        Noun::ALL
            .into_iter()
            .map(|n| self.noun(n))
            .chain(
                self.senses
                    .keys()
                    .cloned()
                    .map(|id| SenseRef::Authored { id }),
            )
            .collect()
    }
    fn matches_tokens(words: &[LexicalWord], tokens: &[&str], at: usize) -> bool {
        at + words.len() <= tokens.len()
            && words
                .iter()
                .zip(&tokens[at..])
                .all(|(word, token)| word.spelling == *token)
    }
    /// One bounded inverse relation for this NP start. It enumerates dictionary
    /// senses and nominalizations, but parses productive compounds by matching
    /// the actual two combining-form strings at each possible boundary. It does
    /// not enumerate or materialize a permanent list of all compounds.
    fn noun_paths(&self, tokens: &[&str], at: usize, limit: usize) -> Result<Vec<NounPath>> {
        self.noun_paths_with_budget(tokens, at, &mut Budget { remaining: limit })
    }
    // Shared inverse relation for the reference layer. Its whole-sentence
    // budget includes these checks; it cannot reset the limit at every NP.
    pub(super) fn noun_paths_with_budget(
        &self,
        tokens: &[&str],
        at: usize,
        budget: &mut Budget,
    ) -> Result<Vec<NounPath>> {
        if at >= tokens.len() {
            return Ok(vec![]);
        }
        let mut result = vec![];
        let refs = self.sense_refs();
        let mut combining: BTreeMap<String, Vec<(SenseRef, bool)>> = BTreeMap::new();
        for sense in refs {
            let animate = self.sense_info(&sense)?.1;
            for number in [Number::Singular, Number::Plural] {
                budget.spend()?;
                let phrase = LexicalNounPhrase {
                    nominal: NominalExpr::Sense {
                        sense: sense.clone(),
                    },
                    number,
                };
                let words = self.nominal(&phrase)?;
                if number == Number::Singular {
                    combining
                        .entry(words[0].spelling.clone())
                        .or_default()
                        .push((sense.clone(), animate));
                }
                if Self::matches_tokens(&words, tokens, at) {
                    result.push(NounPath {
                        phrase,
                        end: at + words.len(),
                        animate,
                    });
                }
            }
        }
        for predicate in Predicate::ALL {
            for number in [Number::Singular, Number::Plural] {
                budget.spend()?;
                let phrase = LexicalNounPhrase {
                    nominal: NominalExpr::SubjectParticipantOf {
                        predicate: self.predicate(predicate),
                    },
                    number,
                };
                let words = self.nominal(&phrase)?;
                if Self::matches_tokens(&words, tokens, at) {
                    result.push(NounPath {
                        phrase,
                        end: at + words.len(),
                        animate: true,
                    });
                }
            }
        }
        let plural = if self.base.spelling_mode() == SpellingMode::Conservative {
            self.canonical_plural()
        } else {
            spell(&self.current_plural())
        };
        for number in [Number::Singular, Number::Plural] {
            let (stem, end) = if number == Number::Singular {
                (tokens[at], at + 1)
            } else if self.profile() == ProfileId::AgglutinativeV1 {
                let Some(stem) = tokens[at].strip_suffix(&plural) else {
                    continue;
                };
                (stem, at + 1)
            } else {
                if tokens.get(at + 1).is_none_or(|t| *t != plural) {
                    continue;
                }
                (tokens[at], at + 2)
            };
            for (split, _) in stem.char_indices().skip(1) {
                budget.spend()?;
                let (left, right) = stem.split_at(split);
                if let (Some(materials), Some(heads)) = (combining.get(left), combining.get(right))
                {
                    for (material, _) in materials {
                        for (head, animate) in heads {
                            budget.spend()?;
                            result.push(NounPath {
                                phrase: LexicalNounPhrase {
                                    nominal: NominalExpr::MadeOf {
                                        head: head.clone(),
                                        material: material.clone(),
                                    },
                                    number,
                                },
                                end,
                                animate: *animate,
                            });
                        }
                    }
                }
            }
        }
        Ok(result)
    }
    /// No caller-supplied target meaning participates in recognition. The limit
    /// counts candidate/split checks per NP start, with at most seven starts.
    pub fn analyze_with_budget(
        &self,
        text: &str,
        max_checks_per_phrase: usize,
    ) -> Result<LexicalUtterance> {
        if text.len() > 2048 {
            return Err(LexicalError::InputTooLong);
        }
        let tokens: Vec<_> = text.split_whitespace().collect();
        if !(2..=7).contains(&tokens.len()) {
            return Err(LexicalError::MalformedSentence);
        }
        let subjects = self.noun_paths(&tokens, 0, max_checks_per_phrase)?;
        let negative = self.legacy_word(&[MorphKind::Negation]).spelling;
        let mut found = None;
        let mut first_gap = None;
        let mut objects: BTreeMap<usize, Vec<NounPath>> = BTreeMap::new();
        if self.profile() == ProfileId::AgglutinativeV1 {
            let mut shapes = vec![];
            if tokens.len() == 2 {
                shapes.push((None, Polarity::Positive));
            }
            if tokens.len() == 3 {
                shapes.push((Some(1), Polarity::Positive));
                if tokens[1] == negative {
                    shapes.push((None, Polarity::Negative));
                }
            }
            if tokens.len() == 4 && tokens[2] == negative {
                shapes.push((Some(1), Polarity::Negative));
            }
            for predicate in Predicate::ALL {
                for tense in [Tense::Present, Tense::Past] {
                    let verb = self.legacy_word(&[
                        MorphKind::Root(Lexeme::Predicate(predicate)),
                        if tense == Tense::Present {
                            MorphKind::Present
                        } else {
                            MorphKind::Past
                        },
                    ]);
                    if tokens.last().is_none_or(|t| *t != verb.spelling) {
                        continue;
                    }
                    for (object_at, polarity) in &shapes {
                        if predicate.is_transitive() != object_at.is_some() {
                            first_gap.get_or_insert(LexicalError::ValencyMismatch);
                            continue;
                        }
                        if let Some(at) = object_at {
                            if let std::collections::btree_map::Entry::Vacant(entry) =
                                objects.entry(*at)
                            {
                                entry.insert(self.noun_paths(
                                    &tokens,
                                    *at,
                                    max_checks_per_phrase,
                                )?);
                            }
                        }
                        for subject in &subjects {
                            if subject.end != 1 {
                                continue;
                            }
                            if !subject.animate {
                                first_gap.get_or_insert(LexicalError::AnimateSubjectRequired);
                                continue;
                            }
                            let base = LexicalMeaning {
                                subject: subject.phrase.clone(),
                                predicate: self.predicate(predicate),
                                object: None,
                                polarity: *polarity,
                                tense,
                                speech_act: SpeechAct::Statement,
                            };
                            if let Some(at) = object_at {
                                for object in &objects[at] {
                                    if object.end != at + 1 {
                                        continue;
                                    }
                                    let mut meaning = base.clone();
                                    meaning.object = Some(object.phrase.clone());
                                    remember(&mut found, meaning)?;
                                }
                            } else {
                                remember(&mut found, base)?;
                            }
                        }
                    }
                }
            }
        } else {
            let past = self.legacy_word(&[MorphKind::Past]).spelling;
            for subject in &subjects {
                // Filter selection before an object cross-product, including
                // malicious dictionaries with thousands of homophonous parses.
                if !subject.animate {
                    first_gap.get_or_insert(LexicalError::AnimateSubjectRequired);
                    continue;
                }
                let mut tenses = vec![(Tense::Present, subject.end)];
                if tokens.get(subject.end).is_some_and(|t| *t == past) {
                    tenses.push((Tense::Past, subject.end + 1));
                }
                for (tense, after_tense) in tenses {
                    let mut polarities = vec![(Polarity::Positive, after_tense)];
                    if tokens.get(after_tense).is_some_and(|t| *t == negative) {
                        polarities.push((Polarity::Negative, after_tense + 1));
                    }
                    for (polarity, verb_at) in polarities {
                        for predicate in Predicate::ALL {
                            let word =
                                self.legacy_word(&[MorphKind::Root(Lexeme::Predicate(predicate))]);
                            if tokens.get(verb_at).is_none_or(|t| *t != word.spelling) {
                                continue;
                            }
                            let after_verb = verb_at + 1;
                            let base = LexicalMeaning {
                                subject: subject.phrase.clone(),
                                predicate: self.predicate(predicate),
                                object: None,
                                polarity,
                                tense,
                                speech_act: SpeechAct::Statement,
                            };
                            if predicate.is_transitive() {
                                if after_verb >= tokens.len() {
                                    first_gap.get_or_insert(LexicalError::ValencyMismatch);
                                    continue;
                                }
                                if let std::collections::btree_map::Entry::Vacant(entry) =
                                    objects.entry(after_verb)
                                {
                                    entry.insert(self.noun_paths(
                                        &tokens,
                                        after_verb,
                                        max_checks_per_phrase,
                                    )?);
                                }
                                for object in &objects[&after_verb] {
                                    if object.end != tokens.len() {
                                        continue;
                                    }
                                    let mut meaning = base.clone();
                                    meaning.object = Some(object.phrase.clone());
                                    remember(&mut found, meaning)?;
                                }
                            } else if after_verb == tokens.len() {
                                remember(&mut found, base)?;
                            } else {
                                first_gap.get_or_insert(LexicalError::ValencyMismatch);
                            }
                        }
                    }
                }
            }
        }
        self.realize(&found.ok_or_else(|| first_gap.unwrap_or(LexicalError::MalformedSentence))?)
    }
    pub fn analyze(&self, text: &str) -> Result<LexicalUtterance> {
        self.analyze_with_budget(text, ANALYSIS_BUDGET)
    }
}
