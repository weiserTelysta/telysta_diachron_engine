//! Non-authoritative test-only spike. Loaded solely in an isolated core copy.
use super::*;
use serde::Serialize;

type R<T> = std::result::Result<T, Gap>;
#[derive(Debug, Clone, PartialEq, Eq)]
enum Gap {
    Context,
    Foreign,
    Binding,
    Name,
    Role,
    Animate,
    Valency,
    Prefix,
    Word,
    Ambiguous,
    Budget,
    Length,
    Malformed,
    Id,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Referent {
    project: String,
    key: String,
}
fn entity(key: &str) -> Referent {
    Referent {
        project: "project-a".into(),
        key: key.into(),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
enum Role {
    Speaker,
    Addressee,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
enum Mention {
    Common(LexicalNounPhrase),
    Named { name: LexemeId, referent: Referent },
    Deictic(Role),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Clause {
    subject: Mention,
    predicate: Predicate,
    object: Option<Mention>,
    tense: Tense,
    polarity: Polarity,
}
#[derive(Debug, Clone, Serialize)]
struct ContextInput {
    speaker: Option<Referent>,
    addressee: Option<Referent>,
    #[serde(serialize_with = "entity_rows")]
    entities: BTreeMap<Referent, String>,
    names: Vec<(LexemeId, Referent)>,
}
fn entity_rows<S: serde::Serializer>(
    rows: &BTreeMap<Referent, String>,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    rows.iter().collect::<Vec<_>>().serialize(serializer)
}
#[derive(Clone)]
enum ParseMention {
    Known(Mention),
    UnresolvedName,
    UnresolvedRole,
}
impl ContextInput {
    fn validate(&self, language: &LanguageId) -> R<()> {
        for r in self.entities.keys() {
            if r.project != "project-a" {
                return Err(Gap::Foreign);
            }
        }
        for r in self
            .speaker
            .iter()
            .chain(self.addressee.iter())
            .chain(self.names.iter().map(|(_, r)| r))
        {
            if !self.entities.contains_key(r) {
                return Err(Gap::Context);
            }
        }
        let mut pairs = std::collections::BTreeSet::new();
        for (n, r) in &self.names {
            if n.language_id() != language {
                return Err(Gap::Foreign);
            }
            if !pairs.insert((n.clone(), r.clone())) {
                return Err(Gap::Binding);
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone)]
struct Form {
    owner: LexemeId,
    parts: Vec<Vec<Segment>>,
    canonical: String,
    prefix: Vec<SoundRule>,
    at: FormationPoint,
    animate: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct RefWord {
    owner: LexemeId,
    spelling: String,
    phones: Vec<Segment>,
    traces: Vec<AbsoluteTrace>,
    at: FormationPoint,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
enum Word {
    Common(LexicalWord),
    Reference(RefWord),
}
impl Word {
    fn spelling(&self) -> &str {
        match self {
            Self::Common(w) => &w.spelling,
            Self::Reference(w) => &w.spelling,
        }
    }
}
#[derive(Clone)]
struct ReferenceLanguage {
    lexical: LexicalLanguage,
    names: BTreeMap<LexemeId, Form>,
    pronouns: BTreeMap<Role, Form>,
}
impl ReferenceLanguage {
    fn form(&self, f: &Form) -> R<RefWord> {
        let rules = self.lexical.base.rules();
        if !rules.starts_with(&f.prefix) {
            return Err(Gap::Prefix);
        }
        let (parts, traces) =
            transform(&f.parts, &rules[f.prefix.len()..]).map_err(|_| Gap::Word)?;
        let phones: Vec<_> = parts.into_iter().flatten().collect();
        if phones.is_empty() || !phones.iter().any(|p| p.is_vowel()) || phones.len() > 258 {
            return Err(Gap::Word);
        }
        Ok(RefWord {
            owner: f.owner.clone(),
            spelling: if self.lexical.base.spelling_mode() == SpellingMode::Conservative {
                f.canonical.clone()
            } else {
                spell(&phones)
            },
            phones,
            traces: traces
                .into_iter()
                .enumerate()
                .map(|(i, trace)| AbsoluteTrace {
                    step: f.prefix.len() + i,
                    trace,
                })
                .collect(),
            at: f.at.clone(),
        })
    }
    fn add_name(
        &self,
        key: &str,
        parts: Vec<Vec<Segment>>,
        canonical: String,
        animate: bool,
    ) -> R<(Self, LexemeId)> {
        let id = LexemeId::new(self.lexical.language_id().clone(), key).map_err(|_| Gap::Id)?;
        if self.names.contains_key(&id)
            || self.lexical.entries.contains_key(&id)
            || self.pronouns.values().any(|p| p.owner == id)
        {
            return Err(Gap::Id);
        }
        let f = Form {
            owner: id.clone(),
            parts,
            canonical,
            animate,
            prefix: self.lexical.base.rules().to_vec(),
            at: point(self.lexical.base.rules().len()),
        };
        self.form(&f)?;
        let mut next = self.clone();
        next.names.insert(id.clone(), f);
        Ok((next, id))
    }
    fn literal(&self, key: &str, phones: Vec<Segment>, animate: bool) -> R<(Self, LexemeId)> {
        if phones.is_empty() || phones.len() > 32 {
            return Err(Gap::Length);
        }
        let canonical = spell(&phones);
        self.add_name(key, vec![phones], canonical, animate)
    }
    fn from_nominal(
        &self,
        key: &str,
        expression: NominalExpr,
        animate: bool,
    ) -> R<(Self, LexemeId)> {
        let words = self
            .lexical
            .nominal(&LexicalNounPhrase {
                nominal: expression,
                number: Number::Singular,
            })
            .map_err(|_| Gap::Word)?;
        if words.len() != 1 {
            return Err(Gap::Word);
        }
        let w = &words[0];
        self.add_name(
            key,
            w.parts.iter().map(|p| p.phones.clone()).collect(),
            w.canonical_spelling.clone(),
            animate,
        )
    }
    fn evolve(&self, changes: &[BuiltinChange], mode: SpellingMode) -> R<Self> {
        let mut next = self.clone();
        next.lexical = self.lexical.evolve(changes, mode).map_err(|_| Gap::Word)?;
        for f in next.names.values().chain(next.pronouns.values()) {
            next.form(f)?;
        }
        Ok(next)
    }
    fn resolve(&self, m: &Mention, ctx: &ContextInput) -> R<Option<Referent>> {
        ctx.validate(self.lexical.language_id())?;
        match m {
            Mention::Common(_) => Ok(None),
            Mention::Named { name, referent } => {
                if !self.names.contains_key(name) {
                    return Err(Gap::Name);
                }
                if !ctx.names.contains(&(name.clone(), referent.clone())) {
                    return Err(Gap::Binding);
                }
                Ok(Some(referent.clone()))
            }
            Mention::Deictic(role) => Ok(Some(
                match role {
                    Role::Speaker => ctx.speaker.clone(),
                    Role::Addressee => ctx.addressee.clone(),
                }
                .ok_or(Gap::Context)?,
            )),
        }
    }
    fn np(&self, m: &Mention, ctx: &ContextInput) -> R<(Vec<Word>, bool)> {
        self.resolve(m, ctx)?;
        match m {
            Mention::Common(p) => Ok((
                self.lexical
                    .nominal(p)
                    .map_err(|_| Gap::Word)?
                    .into_iter()
                    .map(Word::Common)
                    .collect(),
                self.lexical.animate(&p.nominal).map_err(|_| Gap::Word)?,
            )),
            Mention::Named { name, .. } => {
                let f = self.names.get(name).ok_or(Gap::Name)?;
                Ok((vec![Word::Reference(self.form(f)?)], f.animate))
            }
            Mention::Deictic(role) => {
                let f = self.pronouns.get(role).ok_or(Gap::Role)?;
                Ok((vec![Word::Reference(self.form(f)?)], f.animate))
            }
        }
    }
    // Slot order and every fixed contribution come from the real core witness;
    // no copied PL/PST/NEG string or surface-based placeholder substitution.
    fn plan(&self, c: &Clause) -> Vec<Slot> {
        let witness = Meaning {
            subject: NounPhrase {
                noun: Noun::Person,
                number: Number::Singular,
            },
            predicate: c.predicate,
            object: c.predicate.is_transitive().then_some(NounPhrase {
                noun: Noun::House,
                number: Number::Singular,
            }),
            tense: c.tense,
            polarity: c.polarity,
            speech_act: SpeechAct::Statement,
        };
        self.lexical
            .base
            .realize(&witness)
            .unwrap()
            .words()
            .iter()
            .map(|w| {
                if w.morphs()
                    .iter()
                    .any(|m| m.kind() == MorphKind::Root(Lexeme::Noun(Noun::Person)))
                {
                    Slot::Subject
                } else if w
                    .morphs()
                    .iter()
                    .any(|m| m.kind() == MorphKind::Root(Lexeme::Noun(Noun::House)))
                {
                    Slot::Object
                } else {
                    Slot::Fixed(
                        self.lexical
                            .legacy_word(&w.morphs().iter().map(|m| m.kind()).collect::<Vec<_>>()),
                    )
                }
            })
            .collect()
    }
    fn realize(&self, c: &Clause, ctx: &ContextInput) -> R<Vec<Word>> {
        if c.predicate.is_transitive() != c.object.is_some() {
            return Err(Gap::Valency);
        }
        let (subject, animate) = self.np(&c.subject, ctx)?;
        if !animate {
            return Err(Gap::Animate);
        }
        let object = c
            .object
            .as_ref()
            .map(|m| self.np(m, ctx))
            .transpose()?
            .map(|p| p.0);
        let mut words = vec![];
        for slot in self.plan(c) {
            match slot {
                Slot::Subject => words.extend(subject.clone()),
                Slot::Object => words.extend(object.clone().unwrap()),
                Slot::Fixed(w) => words.push(Word::Common(w)),
            }
        }
        if words.len() > 7 || surface(&words).len() > 2048 {
            return Err(Gap::Length);
        }
        Ok(words)
    }
    fn paths(
        &self,
        tokens: &[&str],
        at: usize,
        ctx: &ContextInput,
        budget: &mut usize,
    ) -> R<Vec<(ParseMention, usize, bool)>> {
        let mut out = self
            .lexical
            .noun_paths(tokens, at, ANALYSIS_BUDGET)
            .map_err(|_| Gap::Budget)?
            .into_iter()
            .map(|p| {
                (
                    ParseMention::Known(Mention::Common(p.phrase)),
                    p.end,
                    p.animate,
                )
            })
            .collect::<Vec<_>>();
        for (id, f) in &self.names {
            spend(budget)?;
            if tokens.get(at) == Some(&self.form(f)?.spelling.as_str()) {
                let bindings: Vec<_> = ctx.names.iter().filter(|(n, _)| n == id).collect();
                if bindings.is_empty() {
                    out.push((ParseMention::UnresolvedName, at + 1, f.animate));
                }
                for (_, r) in bindings {
                    spend(budget)?;
                    out.push((
                        ParseMention::Known(Mention::Named {
                            name: id.clone(),
                            referent: r.clone(),
                        }),
                        at + 1,
                        f.animate,
                    ));
                }
            }
        }
        for (role, f) in &self.pronouns {
            spend(budget)?;
            if tokens.get(at) == Some(&self.form(f)?.spelling.as_str()) {
                let m = Mention::Deictic(*role);
                let path = if self.resolve(&m, ctx).is_ok() {
                    ParseMention::Known(m)
                } else {
                    ParseMention::UnresolvedRole
                };
                out.push((path, at + 1, f.animate));
            }
        }
        Ok(out)
    }
    fn analyze(&self, text: &str, ctx: &ContextInput, mut budget: usize) -> R<Clause> {
        ctx.validate(self.lexical.language_id())?;
        if text.len() > 2048 {
            return Err(Gap::Length);
        }
        let tokens: Vec<_> = text.split_whitespace().collect();
        if !(2..=7).contains(&tokens.len()) {
            return Err(Gap::Malformed);
        }
        let mut paths = BTreeMap::new();
        let mut found = None;
        let mut unresolved_complete = false;
        for predicate in Predicate::ALL {
            for tense in [Tense::Present, Tense::Past] {
                for polarity in [Polarity::Positive, Polarity::Negative] {
                    spend(&mut budget)?;
                    let base = Clause {
                        subject: Mention::Deictic(Role::Speaker),
                        predicate,
                        object: None,
                        tense,
                        polarity,
                    };
                    let plan = self.plan(&base);
                    let mut stack = vec![(0usize, 0usize, None, None)];
                    while let Some((i, cursor, subject, object)) = stack.pop() {
                        spend(&mut budget)?;
                        if i == plan.len() {
                            if cursor == tokens.len() {
                                if let Some(subject) = subject {
                                    let (ParseMention::Known(subject), object) = (subject, object)
                                    else {
                                        unresolved_complete = true;
                                        continue;
                                    };
                                    let object = match object {
                                        Some(ParseMention::Known(m)) => Some(m),
                                        None => None,
                                        _ => {
                                            unresolved_complete = true;
                                            continue;
                                        }
                                    };
                                    let c = Clause {
                                        subject,
                                        object,
                                        ..base.clone()
                                    };
                                    if surface(&self.realize(&c, ctx)?)
                                        != text.split_whitespace().collect::<Vec<_>>().join(" ")
                                    {
                                        return Err(Gap::Malformed);
                                    }
                                    if found.as_ref().is_some_and(|p| p != &c) {
                                        return Err(Gap::Ambiguous);
                                    }
                                    found = Some(c);
                                }
                            }
                            continue;
                        }
                        match &plan[i] {
                            Slot::Fixed(w) => {
                                if tokens.get(cursor) == Some(&w.spelling.as_str()) {
                                    stack.push((i + 1, cursor + 1, subject, object));
                                }
                            }
                            slot => {
                                if let std::collections::btree_map::Entry::Vacant(e) =
                                    paths.entry(cursor)
                                {
                                    e.insert(self.paths(&tokens, cursor, ctx, &mut budget)?);
                                }
                                for (m, end, animate) in &paths[&cursor] {
                                    spend(&mut budget)?;
                                    if matches!(slot, Slot::Subject) {
                                        if *animate {
                                            stack.push((
                                                i + 1,
                                                *end,
                                                Some(m.clone()),
                                                object.clone(),
                                            ));
                                        }
                                    } else {
                                        stack.push((i + 1, *end, subject.clone(), Some(m.clone())));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if unresolved_complete {
            Err(Gap::Context)
        } else {
            found.ok_or(Gap::Malformed)
        }
    }
}
enum Slot {
    Subject,
    Object,
    Fixed(LexicalWord),
}
fn spend(b: &mut usize) -> R<()> {
    if *b == 0 {
        Err(Gap::Budget)
    } else {
        *b -= 1;
        Ok(())
    }
}
fn surface(words: &[Word]) -> String {
    words
        .iter()
        .map(Word::spelling)
        .collect::<Vec<_>>()
        .join(" ")
}
fn point(n: usize) -> FormationPoint {
    FormationPoint {
        head: crate::finite::HistoryHead::parse(format!("{n:064x}")).unwrap(),
        branch: crate::finite::BranchId::main(),
    }
}
fn language(p: ProfileId) -> ReferenceLanguage {
    let lexical = LexicalLanguage::enable(
        LanguageId::new("reference-spike").unwrap(),
        PreviewLanguage::generate_for(p, 42),
        point(0),
    )
    .unwrap();
    let mut l = ReferenceLanguage {
        lexical,
        names: BTreeMap::new(),
        pronouns: BTreeMap::new(),
    };
    for (role, key, phones) in [
        (
            Role::Speaker,
            "speaker",
            vec![Segment::A, Segment::L, Segment::A],
        ),
        (
            Role::Addressee,
            "addressee",
            vec![Segment::U, Segment::T, Segment::U],
        ),
    ] {
        let owner = LexemeId::new(l.lexical.language_id().clone(), key).unwrap();
        l.pronouns.insert(
            role,
            Form {
                owner,
                canonical: spell(&phones),
                parts: vec![phones],
                prefix: vec![],
                at: point(0),
                animate: true,
            },
        );
    }
    l
}
fn context(names: Vec<(LexemeId, Referent)>) -> ContextInput {
    ContextInput {
        speaker: Some(entity("aria")),
        addressee: Some(entity("borin")),
        entities: [
            (entity("aria"), "Aria".into()),
            (entity("borin"), "Borin".into()),
        ]
        .into_iter()
        .collect(),
        names,
    }
}
fn clause(subject: Mention) -> Clause {
    Clause {
        subject,
        predicate: Predicate::Sleep,
        object: None,
        tense: Tense::Present,
        polarity: Polarity::Positive,
    }
}
const PROFILES: [ProfileId; 2] = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1];

#[test]
fn names_do_not_create_an_artificial_common_sense_and_roundtrip_both_profiles() {
    for p in PROFILES {
        let l = language(p);
        let before = l.lexical.sense_refs();
        let (l, name) = l
            .literal("aria-name", vec![Segment::A, Segment::P, Segment::A], true)
            .unwrap();
        assert_eq!(l.lexical.sense_refs(), before);
        let ctx = context(vec![(name.clone(), entity("aria"))]);
        let c = clause(Mention::Named {
            name,
            referent: entity("aria"),
        });
        let words = l.realize(&c, &ctx).unwrap();
        assert_eq!(l.analyze(&surface(&words), &ctx, 65536).unwrap(), c);
    }
}
#[test]
fn same_i_changes_referent_with_roles_not_with_lexical_label() {
    for p in PROFILES {
        let l = language(p);
        let first = context(vec![]);
        let mut second = first.clone();
        std::mem::swap(&mut second.speaker, &mut second.addressee);
        let c = clause(Mention::Deictic(Role::Speaker));
        assert_eq!(
            surface(&l.realize(&c, &first).unwrap()),
            surface(&l.realize(&c, &second).unwrap())
        );
        assert_eq!(l.resolve(&c.subject, &first).unwrap(), Some(entity("aria")));
        assert_eq!(
            l.resolve(&c.subject, &second).unwrap(),
            Some(entity("borin"))
        );
        assert_eq!(
            l.analyze(&surface(&l.realize(&c, &second).unwrap()), &second, 65536)
                .unwrap(),
            c
        );
    }
}
#[test]
fn actual_common_plural_past_negative_words_and_roles_are_preserved() {
    for p in PROFILES {
        let l = language(p);
        let ctx = context(vec![]);
        let common = LexicalNounPhrase {
            nominal: NominalExpr::Sense {
                sense: l.lexical.noun(Noun::House),
            },
            number: Number::Plural,
        };
        let c = Clause {
            subject: Mention::Deictic(Role::Speaker),
            predicate: Predicate::Carry,
            object: Some(Mention::Common(common.clone())),
            tense: Tense::Past,
            polarity: Polarity::Negative,
        };
        let words = l.realize(&c, &ctx).unwrap();
        let text = surface(&words);
        assert_eq!(l.analyze(&text, &ctx, 65536).unwrap(), c);
        for w in l.lexical.nominal(&common).unwrap() {
            assert!(words.iter().any(|x| x.spelling() == w.spelling));
        }
        assert_eq!(
            words.len(),
            if p == ProfileId::IsolatingSvoV1 { 6 } else { 4 }
        );
    }
}
#[test]
fn missing_context_and_pronoun_scheme_are_explicit_gaps() {
    let mut l = language(PROFILES[0]);
    let mut ctx = context(vec![]);
    ctx.speaker = None;
    assert_eq!(
        l.realize(&clause(Mention::Deictic(Role::Speaker)), &ctx),
        Err(Gap::Context)
    );
    ctx.speaker = Some(entity("aria"));
    l.pronouns.clear();
    assert_eq!(
        l.realize(&clause(Mention::Deictic(Role::Speaker)), &ctx),
        Err(Gap::Role)
    );
}
#[test]
fn same_name_two_people_is_genuine_ambiguity_and_no_binding_is_not_guessed() {
    for p in PROFILES {
        let (l, name) = language(p)
            .literal(
                "shared-name",
                vec![Segment::A, Segment::P, Segment::A],
                true,
            )
            .unwrap();
        let ctx = context(vec![
            (name.clone(), entity("aria")),
            (name.clone(), entity("borin")),
        ]);
        let c = clause(Mention::Named {
            name: name.clone(),
            referent: entity("aria"),
        });
        let text = surface(&l.realize(&c, &ctx).unwrap());
        assert_eq!(l.analyze(&text, &ctx, 65536), Err(Gap::Ambiguous));
        assert_eq!(l.analyze(&text, &context(vec![]), 65536), Err(Gap::Context));
    }
}
#[test]
fn explicit_common_to_name_conversion_keeps_both_structural_paths() {
    let l = language(PROFILES[0]);
    let e = NominalExpr::Sense {
        sense: l.lexical.noun(Noun::Person),
    };
    let (l, name) = l.from_nominal("person-as-name", e, true).unwrap();
    let ctx = context(vec![(name.clone(), entity("aria"))]);
    let c = clause(Mention::Named {
        name,
        referent: entity("aria"),
    });
    assert_eq!(
        l.analyze(&surface(&l.realize(&c, &ctx).unwrap()), &ctx, 65536),
        Err(Gap::Ambiguous)
    );
}
#[test]
fn late_names_skip_prior_changes_and_keep_conservative_birth_spelling() {
    for p in PROFILES {
        let (l, old) = language(p)
            .literal("old", vec![Segment::A, Segment::P, Segment::A], true)
            .unwrap();
        let l = l
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Conservative,
            )
            .unwrap();
        let (l, late) = l
            .literal("late", vec![Segment::A, Segment::P, Segment::A], true)
            .unwrap();
        assert_eq!(spell(&l.form(&l.names[&old]).unwrap().phones), "aba");
        assert_eq!(spell(&l.form(&l.names[&late]).unwrap().phones), "apa");
        let l = l
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Conservative,
            )
            .unwrap();
        let w = l.form(&l.names[&late]).unwrap();
        assert_eq!(w.spelling, "apa");
        assert_eq!(spell(&w.phones), "aba");
        assert_eq!(w.traces[0].step, 1);
    }
}
#[test]
fn candidate_invalid_pronoun_and_equal_length_wrong_prefix_never_replace_source() {
    let mut l = language(PROFILES[0]);
    let f = l.pronouns.get_mut(&Role::Speaker).unwrap();
    f.parts = vec![vec![Segment::M, Segment::I]];
    f.canonical = "mi".into();
    let before = surface(
        &l.realize(&clause(Mention::Deictic(Role::Speaker)), &context(vec![]))
            .unwrap(),
    );
    assert!(matches!(
        l.evolve(
            &[BuiltinChange::FinalFrontVowelLoss],
            SpellingMode::Phonemic
        ),
        Err(Gap::Word)
    ));
    assert_eq!(
        surface(
            &l.realize(&clause(Mention::Deictic(Role::Speaker)), &context(vec![]))
                .unwrap()
        ),
        before
    );
    let (mut l, name) = language(PROFILES[0])
        .evolve(
            &[BuiltinChange::IntervocalicVoicing],
            SpellingMode::Phonemic,
        )
        .unwrap()
        .literal("born", vec![Segment::A, Segment::P, Segment::A], true)
        .unwrap();
    l.lexical = language(PROFILES[0])
        .lexical
        .evolve(&[BuiltinChange::SibilantStopMerger], SpellingMode::Phonemic)
        .unwrap();
    assert_eq!(l.form(&l.names[&name]), Err(Gap::Prefix));
}
#[test]
fn metadata_rename_preserves_entity_identity_and_original_turn_context() {
    let l = language(PROFILES[0]);
    let original = context(vec![]);
    let mut current = original.clone();
    current
        .entities
        .insert(entity("aria"), "Aria renamed".into());
    let c = clause(Mention::Deictic(Role::Speaker));
    let before = l.resolve(&c.subject, &original).unwrap();
    assert_eq!(l.resolve(&c.subject, &current).unwrap(), before);
    assert_eq!(original.entities[&entity("aria")], "Aria");
    assert_eq!(
        surface(&l.realize(&c, &original).unwrap()),
        surface(&l.realize(&c, &current).unwrap())
    );
}
#[test]
fn one_referent_has_distinct_names_without_collapsing_the_lexical_paths() {
    let (l, first) = language(PROFILES[0])
        .literal(
            "first-alias",
            vec![Segment::A, Segment::P, Segment::A],
            true,
        )
        .unwrap();
    let (l, second) = l
        .literal(
            "second-alias",
            vec![Segment::E, Segment::K, Segment::E],
            true,
        )
        .unwrap();
    let ctx = context(vec![
        (first.clone(), entity("aria")),
        (second.clone(), entity("aria")),
    ]);
    for name in [first, second] {
        let c = clause(Mention::Named {
            name,
            referent: entity("aria"),
        });
        assert_eq!(l.resolve(&c.subject, &ctx).unwrap(), Some(entity("aria")));
        assert_eq!(
            l.analyze(&surface(&l.realize(&c, &ctx).unwrap()), &ctx, 65536)
                .unwrap(),
            c
        );
    }
}
#[test]
fn grammatical_animacy_belongs_to_the_name_not_world_display_labels() {
    for p in PROFILES {
        let (l, name) = language(p)
            .literal("place", vec![Segment::A, Segment::P, Segment::A], false)
            .unwrap();
        let ctx = context(vec![(name.clone(), entity("aria"))]);
        let mention = Mention::Named {
            name,
            referent: entity("aria"),
        };
        assert_eq!(l.realize(&clause(mention.clone()), &ctx), Err(Gap::Animate));
        let c = Clause {
            subject: Mention::Deictic(Role::Speaker),
            predicate: Predicate::See,
            object: Some(mention),
            ..clause(Mention::Deictic(Role::Speaker))
        };
        assert_eq!(
            l.analyze(&surface(&l.realize(&c, &ctx).unwrap()), &ctx, 65536)
                .unwrap(),
            c
        );
    }
}
#[test]
fn unresolved_name_matching_negation_does_not_poison_an_impossible_np_path() {
    for p in PROFILES {
        let l = language(p);
        let neg = l.lexical.legacy_word(&[MorphKind::Negation]);
        let (l, _) = l.literal("particle-homonym", neg.phones(), true).unwrap();
        let ctx = context(vec![]);
        let c = Clause {
            polarity: Polarity::Negative,
            ..clause(Mention::Deictic(Role::Speaker))
        };
        assert_eq!(
            l.analyze(&surface(&l.realize(&c, &ctx).unwrap()), &ctx, 65536)
                .unwrap(),
            c
        );
    }
}
#[test]
fn unused_context_name_absent_at_current_head_does_not_erase_deictic_reference() {
    let l = language(PROFILES[0]);
    let absent = LexemeId::new(l.lexical.language_id().clone(), "other-branch-name").unwrap();
    let ctx = context(vec![(absent.clone(), entity("aria"))]);
    let c = clause(Mention::Deictic(Role::Speaker));
    assert_eq!(
        l.analyze(&surface(&l.realize(&c, &ctx).unwrap()), &ctx, 65536)
            .unwrap(),
        c
    );
    assert_eq!(
        l.realize(
            &clause(Mention::Named {
                name: absent,
                referent: entity("aria")
            }),
            &ctx
        ),
        Err(Gap::Name)
    );
}
#[test]
fn foreign_context_budget_and_long_input_fail_without_partial_reading() {
    let l = language(PROFILES[0]);
    let mut ctx = context(vec![]);
    let foreign = Referent {
        project: "other".into(),
        key: "aria".into(),
    };
    ctx.entities.insert(foreign, "Aria".into());
    assert_eq!(
        l.realize(&clause(Mention::Deictic(Role::Speaker)), &ctx),
        Err(Gap::Foreign)
    );
    let ctx = context(vec![]);
    let text = surface(
        &l.realize(&clause(Mention::Deictic(Role::Speaker)), &ctx)
            .unwrap(),
    );
    assert_eq!(l.analyze(&text, &ctx, 0), Err(Gap::Budget));
    assert_eq!(l.analyze(&"a".repeat(2049), &ctx, 65536), Err(Gap::Length));
}
#[test]
fn two_turn_scene_report_is_actual_rust_output_not_a_fixed_translation() {
    for p in PROFILES {
        let l = language(p);
        let one = context(vec![]);
        let mut two = one.clone();
        std::mem::swap(&mut two.speaker, &mut two.addressee);
        let c = clause(Mention::Deictic(Role::Speaker));
        let rows: Vec<_> = [one, two].into_iter().map(|ctx| { let words = l.realize(&c, &ctx).unwrap(); let text = surface(&words); let reading = l.analyze(&text, &ctx, 65536).unwrap(); serde_json::json!({"input":c,"context":ctx,"surface":text,"words":words,"reading":reading,"subjectReferent":l.resolve(&c.subject,&ctx).unwrap()}) }).collect();
        println!(
            "SCENE_PROBE_REPORT {}",
            serde_json::json!({"profile":p,"scope":"isolated pure spike;not a saved scene or validated DAG","lines":rows})
        );
    }
}
