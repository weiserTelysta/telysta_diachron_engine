//! Open Phonology Profile (`B01`), Deterministic Bounded Root Generator (`B01B`, `C34`),
//! and Three-Mode Lexicon Search (`B03`, `C25`).

use crate::entity::{Lexeme, Sense};
use crate::rng::{RngPath, RngTree};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Project-level segmentation policy (`B01`, `C25`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentationMode {
    /// Greedily matches the longest phoneme registered in the project's inventory (e.g. `t͡ʃ` as 1 segment).
    #[default]
    GreedyLongestFirst,
    /// Splits strictly by whitespace tokens.
    ExplicitSpaceSeparated,
}

/// Author-owned open phonology & minimal orthography profile (`B01`).
/// Allows arbitrary custom symbols, combining diacritics, and non-IPA symbols.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhonologyProfile {
    pub consonants: Vec<String>,
    pub vowels: Vec<String>,
    pub syllable_templates: Vec<String>,
    pub forbidden_sequences: Vec<String>,
    pub forbid_identical_adjacent: bool,
    /// Mapping from orthographic multigraph/letter (e.g. `"sh"`) to IPA segment (e.g. `"ʃ"`).
    pub orthography_map: BTreeMap<String, String>,
    pub segmentation_mode: SegmentationMode,
}

impl Default for PhonologyProfile {
    fn default() -> Self {
        let mut orthography_map = BTreeMap::new();
        orthography_map.insert("sh".into(), "ʃ".into());
        orthography_map.insert("ch".into(), "t͡ʃ".into());
        orthography_map.insert("th".into(), "θ".into());
        orthography_map.insert("ng".into(), "ŋ".into());
        Self {
            consonants: ["p", "b", "t", "d", "k", "g", "m", "n", "s", "r", "l", "h"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            vowels: ["a", "e", "i", "o", "u"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            syllable_templates: vec!["CV".into(), "CVC".into(), "V".into()],
            forbidden_sequences: vec!["pp".into(), "tt".into(), "kk".into()],
            forbid_identical_adjacent: true,
            orthography_map,
            segmentation_mode: SegmentationMode::GreedyLongestFirst,
        }
    }
}

fn is_ipa_continuing_modifier(ch: char) -> bool {
    ch == '\u{0361}'
        || ch == '\u{035C}'
        || ch == 'ː'
        || ch == 'ˑ'
        || ('\u{0300}'..='\u{036F}').contains(&ch)
        || matches!(ch, 'ʰ' | 'ʲ' | 'ʷ' | 'ˠ' | 'ˤ' | 'ⁿ' | 'ˡ' | 'ʼ')
}

impl PhonologyProfile {
    pub fn all_inventory_segments(&self) -> Vec<String> {
        let mut all: BTreeSet<String> = BTreeSet::new();
        for c in &self.consonants {
            if !c.trim().is_empty() {
                all.insert(c.trim().to_string());
            }
        }
        for v in &self.vowels {
            if !v.trim().is_empty() {
                all.insert(v.trim().to_string());
            }
        }
        let mut sorted: Vec<String> = all.into_iter().collect();
        // Longest char length first, then lexicographical for strict determinism.
        sorted.sort_by(|a, b| {
            b.chars()
                .count()
                .cmp(&a.chars().count())
                .then_with(|| a.cmp(b))
        });
        sorted
    }

    /// Returns unique segments from `segments` that are NOT currently registered in this phonology's
    /// consonant or vowel inventory (`3B06`). Never mutates the inventory.
    pub fn unregistered_segments(&self, segments: &[String]) -> Vec<String> {
        let known: BTreeSet<&str> = self
            .consonants
            .iter()
            .chain(self.vowels.iter())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let mut seen = BTreeSet::new();
        let mut missing = Vec::new();
        for seg in segments {
            let trimmed = seg.trim();
            if !trimmed.is_empty() && !known.contains(trimmed) && seen.insert(trimmed) {
                missing.push(trimmed.to_string());
            }
        }
        missing
    }

    /// Segment a raw IPA string according to the project's `SegmentationMode` (`C25`, `3B06`).
    ///
    /// In `GreedyLongestFirst`, never amputates a base symbol (e.g. `t` or `a`) when immediately
    /// followed by an attached tie-bar (`t͡ʃ`), combining diacritic, length mark (`aː`), or
    /// superscript modifier (`tʲ`, `kʰ`) — keeps the atomic IPA unit intact and lets callers
    /// inspect `unregistered_segments` for out-of-inventory warnings.
    pub fn segment_ipa(&self, raw: &str) -> Vec<String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        if self.segmentation_mode == SegmentationMode::ExplicitSpaceSeparated
            || trimmed.contains(' ')
        {
            return trimmed.split_whitespace().map(str::to_string).collect();
        }

        let inventory = self.all_inventory_segments();
        let chars: Vec<char> = trimmed.chars().collect();
        let mut out = Vec::new();
        let mut idx = 0usize;

        while idx < chars.len() {
            let mut matched = false;
            for seg in &inventory {
                let seg_chars: Vec<char> = seg.chars().collect();
                let end = idx + seg_chars.len();
                if end <= chars.len() && chars[idx..end] == seg_chars[..] {
                    // Guard against slicing base symbol off an unregistered complex IPA unit (`t͡ʃ`, `tʲ`, `aː`).
                    if end < chars.len() && is_ipa_continuing_modifier(chars[end]) {
                        continue;
                    }
                    out.push(seg.clone());
                    idx = end;
                    matched = true;
                    break;
                }
            }
            if !matched {
                // Keep combining tie-bar sequences (`t͡ʃ`), diacritics, length marks (`aː`),
                // and superscript modifiers (`tʲ`, `kʰ`) grouped as one atomic segment.
                let mut token = String::new();
                token.push(chars[idx]);
                idx += 1;
                while idx < chars.len() {
                    let ch = chars[idx];
                    if ch == '\u{0361}' || ch == '\u{035C}' {
                        token.push(ch);
                        idx += 1;
                        if idx < chars.len() {
                            token.push(chars[idx]);
                            idx += 1;
                        }
                    } else if is_ipa_continuing_modifier(ch) {
                        token.push(ch);
                        idx += 1;
                    } else {
                        break;
                    }
                }
                out.push(token);
            }
        }
        out
    }

    /// Explicit helper converting orthographic spelling into suggested IPA segments using `orthography_map`.
    pub fn guess_ipa_from_spelling(&self, spelling: &str) -> Vec<String> {
        let lower = spelling.trim().to_lowercase();
        if lower.is_empty() {
            return Vec::new();
        }
        let mut rules: Vec<(&String, &String)> = self.orthography_map.iter().collect();
        rules.sort_by(|a, b| {
            b.0.chars()
                .count()
                .cmp(&a.0.chars().count())
                .then_with(|| a.0.cmp(b.0))
        });

        let chars: Vec<char> = lower.chars().collect();
        let mut out = Vec::new();
        let mut idx = 0usize;
        while idx < chars.len() {
            if chars[idx].is_whitespace() {
                idx += 1;
                continue;
            }
            let mut hit = false;
            for (grapheme, ipa_seg) in &rules {
                let g: Vec<char> = grapheme.chars().collect();
                if !g.is_empty()
                    && idx + g.len() <= chars.len()
                    && chars[idx..idx + g.len()] == g[..]
                {
                    out.push((*ipa_seg).clone());
                    idx += g.len();
                    hit = true;
                    break;
                }
            }
            if !hit {
                out.push(chars[idx].to_string());
                idx += 1;
            }
        }
        out
    }

    /// Render a clean readable spelling from generated IPA segments using reverse `orthography_map`.
    pub fn render_spelling_from_ipa(&self, segments: &[String]) -> String {
        let mut reverse: BTreeMap<&str, &str> = BTreeMap::new();
        for (grapheme, ipa_seg) in &self.orthography_map {
            reverse.entry(ipa_seg.as_str()).or_insert(grapheme.as_str());
        }
        let mut out = String::new();
        for seg in segments {
            if let Some(g) = reverse.get(seg.as_str()) {
                out.push_str(g);
            } else {
                out.push_str(seg);
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedRootCandidate {
    pub spelling: String,
    pub ipa_segments: Vec<String>,
    pub ipa_spaced: String,
}

/// Honest termination status distinguishing finite combinatorial exhaustion from attempt-budget cutoff (`C34`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RootGenerationStatus {
    Completed,
    SpaceExhausted,
    BudgetExhausted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootGenerationReport {
    pub seed: u64,
    pub requested: usize,
    pub status: RootGenerationStatus,
    pub attempts_used: u64,
    pub max_attempts: u64,
    pub estimated_max_space: Option<u64>,
    pub candidates: Vec<GeneratedRootCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootGenerationRequest {
    pub seed: u64,
    pub count: usize,
    pub min_syllables: usize,
    pub max_syllables: usize,
    pub max_attempts: u64,
}

fn estimate_upper_bound_space(
    profile: &PhonologyProfile,
    min_syl: usize,
    max_syl: usize,
) -> Option<u64> {
    let c_len = profile.consonants.len() as u64;
    let v_len = profile.vowels.len() as u64;
    let mut per_syllable: u64 = 0;
    for tmpl in &profile.syllable_templates {
        let mut ways: u64 = 1;
        for ch in tmpl.chars() {
            let mult = match ch {
                'C' => c_len,
                'V' => v_len,
                _ => 1,
            };
            ways = ways.checked_mul(mult)?;
        }
        per_syllable = per_syllable.checked_add(ways)?;
    }
    let mut total: u64 = 0;
    for k in min_syl..=max_syl {
        let pow = per_syllable.checked_pow(k as u32)?;
        total = total.checked_add(pow)?;
    }
    Some(total)
}

fn count_exact_available_in_small_space(
    profile: &PhonologyProfile,
    existing_lower: &BTreeSet<String>,
    min_syl: usize,
    max_syl: usize,
    cap: usize,
) -> Option<usize> {
    let mut single_syllables: Vec<Vec<String>> = Vec::new();
    for tmpl in &profile.syllable_templates {
        let mut partials: Vec<Vec<String>> = vec![Vec::new()];
        for slot in tmpl.chars() {
            let mut next = Vec::new();
            match slot {
                'C' => {
                    if profile.consonants.is_empty() {
                        partials.clear();
                        break;
                    }
                    for p in &partials {
                        for c in &profile.consonants {
                            let mut extended = p.clone();
                            extended.push(c.clone());
                            next.push(extended);
                            if next.len() > cap {
                                return None;
                            }
                        }
                    }
                }
                'V' => {
                    if profile.vowels.is_empty() {
                        partials.clear();
                        break;
                    }
                    for p in &partials {
                        for v in &profile.vowels {
                            let mut extended = p.clone();
                            extended.push(v.clone());
                            next.push(extended);
                            if next.len() > cap {
                                return None;
                            }
                        }
                    }
                }
                other => {
                    for p in &partials {
                        let mut extended = p.clone();
                        extended.push(other.to_string());
                        next.push(extended);
                    }
                }
            }
            partials = next;
        }
        single_syllables.extend(partials);
        if single_syllables.len() > cap {
            return None;
        }
    }

    let mut available: BTreeSet<String> = BTreeSet::new();
    for k in min_syl..=max_syl {
        let mut words: Vec<Vec<String>> = vec![Vec::new()];
        for _ in 0..k {
            let mut next = Vec::new();
            for w in &words {
                for syl in &single_syllables {
                    let mut combined = w.clone();
                    combined.extend(syl.iter().cloned());
                    next.push(combined);
                    if next.len() > cap {
                        return None;
                    }
                }
            }
            words = next;
        }
        for segs in words {
            let spelling = profile.render_spelling_from_ipa(&segs);
            let key = spelling.to_lowercase();
            if !existing_lower.contains(&key) && is_valid_candidate(&segs, &spelling, profile) {
                available.insert(key);
            }
        }
    }
    Some(available.len())
}

fn is_valid_candidate(segments: &[String], spelling: &str, profile: &PhonologyProfile) -> bool {
    if segments.is_empty() || spelling.is_empty() {
        return false;
    }
    if profile.forbid_identical_adjacent && segments.windows(2).any(|w| w[0] == w[1]) {
        return false;
    }
    let joined_ipa = segments.join("");
    for bad in &profile.forbidden_sequences {
        let b = bad.trim();
        if !b.is_empty() && (joined_ipa.contains(b) || spelling.contains(b)) {
            return false;
        }
    }
    true
}

/// Deterministic, zero-IO bounded root generator (`B01B`, `C34`).
/// Never materializes Cartesian products and cleanly distinguishes `SpaceExhausted` vs `BudgetExhausted`.
pub fn generate_roots(
    profile: &PhonologyProfile,
    existing_spellings: &BTreeSet<String>,
    req: &RootGenerationRequest,
) -> RootGenerationReport {
    let min_syl = req.min_syllables.max(1);
    let max_syl = req.max_syllables.max(min_syl).min(6);
    let max_attempts = req.max_attempts.clamp(1, 50_000);
    let requested = req.count.min(500);

    let estimated = estimate_upper_bound_space(profile, min_syl, max_syl);
    if profile.syllable_templates.is_empty()
        || (profile.consonants.is_empty() && profile.vowels.is_empty())
        || estimated == Some(0)
    {
        return RootGenerationReport {
            seed: req.seed,
            requested,
            status: RootGenerationStatus::SpaceExhausted,
            attempts_used: 0,
            max_attempts,
            estimated_max_space: Some(0),
            candidates: Vec::new(),
        };
    }

    let tree = RngTree::new(req.seed);
    let path = RngPath::parse("telysta.root_forge.v1").expect("static valid rng path");
    let mut stream = tree.stream(&path);

    let mut seen: BTreeSet<String> = existing_spellings
        .iter()
        .map(|s| s.to_lowercase())
        .collect();
    let mut candidates = Vec::new();
    let mut attempts_used: u64 = 0;

    while candidates.len() < requested && attempts_used < max_attempts {
        attempts_used += 1;
        let syl_span = (max_syl - min_syl + 1) as u64;
        let Ok(syl_offset) = stream.uniform(syl_span) else {
            break;
        };
        let syl_count = min_syl + syl_offset as usize;
        let mut segments: Vec<String> = Vec::new();
        let mut valid_draw = true;

        for _ in 0..syl_count {
            let Ok(tmpl_idx) = stream.uniform(profile.syllable_templates.len() as u64) else {
                valid_draw = false;
                break;
            };
            let tmpl = &profile.syllable_templates[tmpl_idx as usize];
            for slot in tmpl.chars() {
                match slot {
                    'C' => {
                        if profile.consonants.is_empty() {
                            valid_draw = false;
                            break;
                        }
                        let Ok(i) = stream.uniform(profile.consonants.len() as u64) else {
                            valid_draw = false;
                            break;
                        };
                        segments.push(profile.consonants[i as usize].clone());
                    }
                    'V' => {
                        if profile.vowels.is_empty() {
                            valid_draw = false;
                            break;
                        }
                        let Ok(i) = stream.uniform(profile.vowels.len() as u64) else {
                            valid_draw = false;
                            break;
                        };
                        segments.push(profile.vowels[i as usize].clone());
                    }
                    other => segments.push(other.to_string()),
                }
            }
            if !valid_draw {
                break;
            }
        }

        if !valid_draw {
            continue;
        }
        let spelling = profile.render_spelling_from_ipa(&segments);
        let key = spelling.to_lowercase();
        if !seen.contains(&key) && is_valid_candidate(&segments, &spelling, profile) {
            seen.insert(key);
            candidates.push(GeneratedRootCandidate {
                spelling,
                ipa_spaced: segments.join(" "),
                ipa_segments: segments,
            });
        }
    }

    let existing_lower: BTreeSet<String> = existing_spellings
        .iter()
        .map(|s| s.to_lowercase())
        .collect();
    let status = if candidates.len() >= requested {
        RootGenerationStatus::Completed
    } else if let Some(max_space) = estimated {
        if max_space <= 4096 {
            // Exact finite-space verification (`3B06`): NEVER subtract disjoint dictionary words
            // like `zz` from a `{pa, ta}` space!
            match count_exact_available_in_small_space(
                profile,
                &existing_lower,
                min_syl,
                max_syl,
                4096,
            ) {
                Some(exact_available) if exact_available < requested => {
                    RootGenerationStatus::SpaceExhausted
                }
                _ => RootGenerationStatus::BudgetExhausted,
            }
        } else {
            RootGenerationStatus::BudgetExhausted
        }
    } else {
        RootGenerationStatus::BudgetExhausted
    };

    RootGenerationReport {
        seed: req.seed,
        requested,
        status,
        attempts_used,
        max_attempts,
        estimated_max_space: estimated,
        candidates,
    }
}

/// Three independent search modes (`B03`, `C25`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LexiconSearchMode {
    ExactLiteral,
    GlossContains,
    PhonemeSequence,
}

/// Search lexemes cleanly under one of the 3 distinct search semantics (`C25`).
pub fn search_lexemes<'a>(
    lexemes: &'a [Lexeme],
    senses: &[Sense],
    profile: &PhonologyProfile,
    mode: LexiconSearchMode,
    query: &str,
) -> Vec<&'a Lexeme> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return lexemes.iter().collect();
    }
    match mode {
        LexiconSearchMode::ExactLiteral => lexemes
            .iter()
            .filter(|l| l.citation_spelling == trimmed)
            .collect(),
        LexiconSearchMode::GlossContains => {
            let needle = trimmed.to_lowercase();
            lexemes
                .iter()
                .filter(|l| {
                    senses
                        .iter()
                        .filter(|s| s.lexeme_id == l.id && !s.retired)
                        .any(|s| {
                            s.glosses
                                .values()
                                .any(|g| g.to_lowercase().contains(&needle))
                        })
                })
                .collect()
        }
        LexiconSearchMode::PhonemeSequence => {
            let q_segs = profile.segment_ipa(trimmed);
            if q_segs.is_empty() {
                return Vec::new();
            }
            lexemes
                .iter()
                .filter(|l| {
                    let Some(raw_ipa) = l.underlying_ipa.as_deref() else {
                        return false;
                    };
                    let segs = profile.segment_ipa(raw_ipa);
                    segs.windows(q_segs.len()).any(|w| w == q_segs.as_slice())
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::{LexemeId, SenseId};

    #[test]
    fn c34_root_generator_is_deterministic_and_distinguishes_space_vs_budget_exhaustion() {
        let tiny = PhonologyProfile {
            consonants: vec!["p".into()],
            vowels: vec!["a".into()],
            syllable_templates: vec!["CV".into()],
            forbidden_sequences: vec![],
            forbid_identical_adjacent: false,
            orthography_map: BTreeMap::new(),
            segmentation_mode: SegmentationMode::GreedyLongestFirst,
        };
        let req = RootGenerationRequest {
            seed: 42,
            count: 5,
            min_syllables: 1,
            max_syllables: 1,
            max_attempts: 100,
        };
        let rep = generate_roots(&tiny, &BTreeSet::new(), &req);
        assert_eq!(rep.candidates.len(), 1);
        assert_eq!(rep.status, RootGenerationStatus::SpaceExhausted);

        // Large space with tiny budget MUST report BudgetExhausted, never SpaceExhausted!
        let large = PhonologyProfile::default();
        let tight_req = RootGenerationRequest {
            seed: 42,
            count: 50,
            min_syllables: 2,
            max_syllables: 3,
            max_attempts: 5,
        };
        let r1 = generate_roots(&large, &BTreeSet::new(), &tight_req);
        let r2 = generate_roots(&large, &BTreeSet::new(), &tight_req);
        assert_eq!(r1, r2); // strict determinism
        assert_eq!(r1.status, RootGenerationStatus::BudgetExhausted);
    }

    #[test]
    fn c25_three_search_modes_handle_short_chinese_and_multicodepoint_phonemes() {
        let mut profile = PhonologyProfile::default();
        profile.consonants.push("t͡ʃ".into());
        profile.consonants.push("ʃ".into());

        let l1 = Lexeme {
            id: LexemeId::new("lex_1").unwrap(),
            citation_spelling: "cha".into(),
            underlying_ipa: Some("t͡ʃa".into()),
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        };
        let l2 = Lexeme {
            id: LexemeId::new("lex_2").unwrap(),
            citation_spelling: "sha".into(),
            underlying_ipa: Some("ʃa".into()),
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        };
        let mut g1 = BTreeMap::new();
        g1.insert("zh-CN".into(), "古海港".into());
        g1.insert("en".into(), "ancient harbor".into());
        let mut g2 = BTreeMap::new();
        g2.insert("zh-CN".into(), "外海".into());
        let senses = vec![
            Sense {
                id: SenseId::new("sns_1").unwrap(),
                lexeme_id: l1.id.clone(),
                glosses: g1,
                register: None,
                semantic_note: None,
                retired: false,
            },
            Sense {
                id: SenseId::new("sns_2").unwrap(),
                lexeme_id: l2.id.clone(),
                glosses: g2,
                register: None,
                semantic_note: None,
                retired: false,
            },
        ];
        let lexemes = vec![l1, l2];

        // 1. Short 1-char Chinese gloss substring "海" hits BOTH "古海港" and "外海"
        let by_gloss = search_lexemes(
            &lexemes,
            &senses,
            &profile,
            LexiconSearchMode::GlossContains,
            "海",
        );
        assert_eq!(by_gloss.len(), 2);

        // 2. Phoneme search for `t͡ʃ` matches ONLY `cha`, while `ʃ` matches ONLY `sha` (NOT inside `t͡ʃ`!)
        let by_affricate = search_lexemes(
            &lexemes,
            &senses,
            &profile,
            LexiconSearchMode::PhonemeSequence,
            "t͡ʃ",
        );
        assert_eq!(by_affricate.len(), 1);
        assert_eq!(by_affricate[0].citation_spelling, "cha");

        let by_fric = search_lexemes(
            &lexemes,
            &senses,
            &profile,
            LexiconSearchMode::PhonemeSequence,
            "ʃ",
        );
        assert_eq!(by_fric.len(), 1);
        assert_eq!(by_fric[0].citation_spelling, "sha");

        // 3. Exact literal matches exact spelling only
        let by_exact = search_lexemes(
            &lexemes,
            &senses,
            &profile,
            LexiconSearchMode::ExactLiteral,
            "cha",
        );
        assert_eq!(by_exact.len(), 1);
    }

    #[test]
    fn step3b06_segment_ipa_preserves_affricates_modifiers_and_flags_unregistered() {
        let default_profile = PhonologyProfile::default();
        // Default profile contains `t` and `a`, NOT `t͡ʃ`, `tʲ`, or `aː`.
        // MUST keep complex IPA units intact rather than chopping into orphan tie-bars/modifiers!
        let seg_aff = default_profile.segment_ipa("t\u{0361}ʃi");
        assert_eq!(seg_aff, vec!["t\u{0361}ʃ", "i"]);
        assert_eq!(
            default_profile.unregistered_segments(&seg_aff),
            vec!["t\u{0361}ʃ"]
        );

        let seg_pal = default_profile.segment_ipa("tʲi");
        assert_eq!(seg_pal, vec!["tʲ", "i"]);
        assert_eq!(default_profile.unregistered_segments(&seg_pal), vec!["tʲ"]);

        let seg_long = default_profile.segment_ipa("aː");
        assert_eq!(seg_long, vec!["aː"]);
        assert_eq!(default_profile.unregistered_segments(&seg_long), vec!["aː"]);
    }

    #[test]
    fn step3b06_root_generator_never_subtracts_disjoint_existing_words_from_space() {
        let two_word_space = PhonologyProfile {
            consonants: vec!["p".into(), "t".into()],
            vowels: vec!["a".into()],
            syllable_templates: vec!["CV".into()],
            forbidden_sequences: vec![],
            forbid_identical_adjacent: false,
            orthography_map: BTreeMap::new(),
            segmentation_mode: SegmentationMode::GreedyLongestFirst,
        };
        let disjoint_existing: BTreeSet<String> = ["zz".into(), "yy".into()].into_iter().collect();
        // Space has {pa, ta} = 2 available words; existing has {zz, yy} (0 overlap).
        // With max_attempts = 1 we can draw at most 1 word -> MUST report BudgetExhausted, NOT SpaceExhausted!
        let rep = generate_roots(
            &two_word_space,
            &disjoint_existing,
            &RootGenerationRequest {
                seed: 0,
                count: 2,
                min_syllables: 1,
                max_syllables: 1,
                max_attempts: 1,
            },
        );
        assert_eq!(rep.seed, 0);
        assert_eq!(rep.candidates.len(), 1);
        assert_eq!(rep.status, RootGenerationStatus::BudgetExhausted);

        // When BOTH {pa, ta} actually exist, space truly has 0 remaining -> SpaceExhausted!
        let overlapping_existing: BTreeSet<String> =
            ["pa".into(), "ta".into()].into_iter().collect();
        let rep_full = generate_roots(
            &two_word_space,
            &overlapping_existing,
            &RootGenerationRequest {
                seed: 0,
                count: 2,
                min_syllables: 1,
                max_syllables: 1,
                max_attempts: 10,
            },
        );
        assert_eq!(rep_full.candidates.len(), 0);
        assert_eq!(rep_full.status, RootGenerationStatus::SpaceExhausted);
    }
}
