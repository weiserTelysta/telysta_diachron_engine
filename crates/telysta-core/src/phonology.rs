//! Open Phonology Profile (`B01`), Deterministic Bounded Root Generator (`B01B`, `C34`),
//! and Three-Mode Lexicon Search (`B03`, `C25`).

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::entity::{Lexeme, Sense};
use crate::rng::{RngPath, RngTree};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Weighted phoneme or cluster unit for v2 phonotactic word-shape recipes (`W2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightedUnit {
    /// One or more IPA segments (e.g. `["t", "r"]` for an onset cluster, `["a"]` for a nucleus).
    pub segments: Vec<String>,
    /// Positive selection weight (`>= 1`).
    pub weight: u32,
}

/// Weighted syllable template entry for v2 recipes (`W2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightedTemplate {
    /// Pattern string using `O` (onset pool), `N` (nucleus pool), `K` (coda pool), or classic `C`/`V`.
    pub pattern: String,
    pub weight: u32,
}

/// Optional backward-compatible v2 phonotactic & weighted word-shape recipe (`W2`).
/// Stored inside `PhonologyProfile.word_shape_v2` (`#[serde(default)]`) so `v3` JSON remains
/// 100% compatible and v1 seed-42 behavior is untouched when `enabled == false` or `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordShapeRecipeV2 {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_recipe_version")]
    pub recipe_version: u32,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub onsets: Vec<WeightedUnit>,
    #[serde(default)]
    pub nuclei: Vec<WeightedUnit>,
    #[serde(default)]
    pub codas: Vec<WeightedUnit>,
    /// Optional fixed syllable sequence (e.g. `["VC", "CCV"]` for `as.tra`). When non-empty,
    /// each word draws exactly these templates in order.
    #[serde(default)]
    pub fixed_syllable_sequence: Vec<String>,
    /// Weighted general syllable templates used when `fixed_syllable_sequence` is empty.
    #[serde(default)]
    pub templates: Vec<WeightedTemplate>,
    /// Optional weight per template count (`1..=6`). Missing lengths default to weight 1.
    #[serde(default)]
    pub length_weights: BTreeMap<usize, u32>,
    /// Segment-boundary-aware forbidden sequences (e.g. `["t", "r"]` or `["ʃ"]`).
    /// Never false-matches `ʃ` inside atomic affricate `t͡ʃ`.
    #[serde(default)]
    pub forbidden_segment_sequences: Vec<Vec<String>>,
    /// Separate orthographic substring bans (distinct from segment-level bans).
    #[serde(default)]
    pub forbidden_spelling_substrings: Vec<String>,
}

fn default_recipe_version() -> u32 {
    2
}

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
    /// Optional v2 phonotactic & weighted word-shape recipe (`W2`). Backward-compatible on `v3`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word_shape_v2: Option<WordShapeRecipeV2>,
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
            word_shape_v2: None,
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
    /// Per-template/syllable segment groups (e.g. `[["a","s"], ["t","r","a"]]` for `as·tra`, `W1`/`W2`).
    #[serde(default)]
    pub template_boundaries: Vec<Vec<String>>,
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
    /// `1` for classic v1 template sampler, `2` when `word_shape_v2` is active (`W2`).
    #[serde(default = "default_v1_recipe")]
    pub recipe_version: u32,
    /// Exact histogram of emitted candidates by template/syllable count (`W1`/`W2`).
    #[serde(default)]
    pub length_distribution: BTreeMap<usize, usize>,
    /// Structured tallies explaining why attempts were rejected (`W2`).
    #[serde(default)]
    pub rejection_summary: BTreeMap<String, u64>,
}

fn default_v1_recipe() -> u32 {
    1
}

/// Strict shared validation for `RootGenerationRequest` (`W1`):
/// enforces `1 <= min_syllables <= max_syllables <= 6`, `1 <= count <= 500`, and non-empty templates.
/// Never silently clamps `7..7` or `3..2` into bogus results.
pub fn validate_root_generation_request(
    profile: &PhonologyProfile,
    req: &RootGenerationRequest,
) -> Result<(), Diagnostic> {
    if req.min_syllables < 1 || req.min_syllables > 6 {
        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
            .with_param("detail", "invalid_min_syllables")
            .with_param("field", "minSyllables")
            .with_param("value", req.min_syllables.to_string()));
    }
    if req.max_syllables < 1 || req.max_syllables > 6 {
        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
            .with_param("detail", "invalid_max_syllables")
            .with_param("field", "maxSyllables")
            .with_param("value", req.max_syllables.to_string()));
    }
    if req.min_syllables > req.max_syllables {
        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
            .with_param("detail", "reversed_syllable_range")
            .with_param("min", req.min_syllables.to_string())
            .with_param("max", req.max_syllables.to_string()));
    }
    if req.count < 1 || req.count > 500 {
        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
            .with_param("detail", "invalid_root_count")
            .with_param("field", "count")
            .with_param("value", req.count.to_string()));
    }
    let v2_active = profile.word_shape_v2.as_ref().is_some_and(|r| r.enabled);
    if !v2_active && profile.syllable_templates.is_empty() {
        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
            .with_param("detail", "empty_syllable_templates")
            .with_param("field", "syllableTemplates"));
    }
    if let Some(v2) = profile.word_shape_v2.as_ref().filter(|r| r.enabled) {
        if v2.fixed_syllable_sequence.is_empty() && v2.templates.is_empty() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "empty_syllable_templates")
                .with_param("field", "wordShapeV2.templates"));
        }
    }
    Ok(())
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

/// Validated deterministic root generator (`W1`, `W2`, `C34`).
/// Rejects out-of-range (`0`, `> 6`) or reversed (`3–2`) syllable parameters with explicit
/// `DiagnosticCode::InvalidInput` instead of silently clamping.
pub fn generate_roots_checked(
    profile: &PhonologyProfile,
    existing_spellings: &BTreeSet<String>,
    req: &RootGenerationRequest,
) -> Result<RootGenerationReport, Diagnostic> {
    validate_root_generation_request(profile, req)?;
    if let Some(v2) = profile.word_shape_v2.as_ref().filter(|r| r.enabled) {
        return Ok(generate_roots_v2(profile, v2, existing_spellings, req));
    }
    Ok(generate_roots(profile, existing_spellings, req))
}

fn draw_weighted_index(
    stream: &mut crate::rng::DeterministicRng,
    weights: &[u64],
) -> Option<usize> {
    let total: u64 = weights.iter().copied().sum();
    if total == 0 {
        return None;
    }
    let pick = stream.uniform(total).ok()?;
    let mut acc = 0u64;
    for (idx, &w) in weights.iter().enumerate() {
        acc += w;
        if pick < acc {
            return Some(idx);
        }
    }
    weights.len().checked_sub(1)
}

fn contains_segment_subsequence(haystack: &[String], needle: &[String]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn check_v2_candidate(
    segments: &[String],
    spelling: &str,
    profile: &PhonologyProfile,
    recipe: &WordShapeRecipeV2,
) -> Result<(), &'static str> {
    if segments.is_empty() || spelling.is_empty() {
        return Err("empty_candidate");
    }
    if profile.forbid_identical_adjacent && segments.windows(2).any(|w| w[0] == w[1]) {
        return Err("identical_adjacent");
    }
    for bad_seq in &recipe.forbidden_segment_sequences {
        let cleaned: Vec<String> = bad_seq
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !cleaned.is_empty() && contains_segment_subsequence(segments, &cleaned) {
            return Err("forbidden_segment");
        }
    }
    for bad_sub in &recipe.forbidden_spelling_substrings {
        let b = bad_sub.trim();
        if !b.is_empty() && spelling.contains(b) {
            return Err("forbidden_spelling");
        }
    }
    for bad in &profile.forbidden_sequences {
        let b = bad.trim();
        if !b.is_empty() && spelling.contains(b) {
            return Err("forbidden_spelling");
        }
    }
    Ok(())
}

/// Resolve positional onset/nucleus/coda units for a single syllable pattern (`W2`).
/// Supports explicit `O`/`N`/`K` slots AND classic `C`/`V` templates (e.g. `VC`, `CCV`):
/// - Leading `C+` run before first `V` draws from `onsets` (matching cluster length if available);
/// - Trailing `C+` run after last `V` draws from `codas` (matching cluster length if available);
/// - `V` draws from `nuclei` (falling back to `profile.vowels`).
fn draw_v2_syllable(
    pattern: &str,
    profile: &PhonologyProfile,
    recipe: &WordShapeRecipeV2,
    stream: &mut crate::rng::DeterministicRng,
) -> Result<Vec<String>, &'static str> {
    let chars: Vec<char> = pattern.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.is_empty() {
        return Err("empty_template");
    }

    let fallback_c: Vec<WeightedUnit> = profile
        .consonants
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| WeightedUnit {
            segments: vec![s.trim().to_string()],
            weight: 1,
        })
        .collect();
    let fallback_v: Vec<WeightedUnit> = profile
        .vowels
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| WeightedUnit {
            segments: vec![s.trim().to_string()],
            weight: 1,
        })
        .collect();

    let pick_unit = |pool: &[WeightedUnit],
                     exact_len: Option<usize>,
                     fallback: &[WeightedUnit],
                     st: &mut crate::rng::DeterministicRng|
     -> Option<Vec<String>> {
        let active: Vec<&WeightedUnit> = if !pool.is_empty() {
            let matching: Vec<&WeightedUnit> = pool
                .iter()
                .filter(|u| {
                    u.weight > 0
                        && !u.segments.is_empty()
                        && exact_len.is_none_or(|len| u.segments.len() == len)
                })
                .collect();
            if !matching.is_empty() {
                matching
            } else if exact_len.is_none() {
                pool.iter()
                    .filter(|u| u.weight > 0 && !u.segments.is_empty())
                    .collect()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        if !active.is_empty() {
            let weights: Vec<u64> = active.iter().map(|u| u.weight as u64).collect();
            let idx = draw_weighted_index(st, &weights)?;
            return Some(active[idx].segments.clone());
        }
        if let Some(len) = exact_len {
            if fallback.is_empty() {
                return None;
            }
            let mut out = Vec::with_capacity(len);
            let weights: Vec<u64> = fallback.iter().map(|u| u.weight.max(1) as u64).collect();
            for _ in 0..len {
                let idx = draw_weighted_index(st, &weights)?;
                out.extend(fallback[idx].segments.iter().cloned());
            }
            return Some(out);
        }
        if fallback.is_empty() {
            return None;
        }
        let weights: Vec<u64> = fallback.iter().map(|u| u.weight.max(1) as u64).collect();
        let idx = draw_weighted_index(st, &weights)?;
        Some(fallback[idx].segments.clone())
    };

    let first_vowel = chars.iter().position(|&c| c == 'V' || c == 'N');
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            'O' => {
                let unit = pick_unit(&recipe.onsets, None, &fallback_c, stream)
                    .ok_or("empty_onset_pool")?;
                out.extend(unit);
                i += 1;
            }
            'N' => {
                let unit = pick_unit(&recipe.nuclei, None, &fallback_v, stream)
                    .ok_or("empty_nucleus_pool")?;
                out.extend(unit);
                i += 1;
            }
            'K' => {
                let unit =
                    pick_unit(&recipe.codas, None, &fallback_c, stream).ok_or("empty_coda_pool")?;
                out.extend(unit);
                i += 1;
            }
            'V' => {
                let unit = pick_unit(&recipe.nuclei, None, &fallback_v, stream)
                    .ok_or("empty_nucleus_pool")?;
                out.extend(unit);
                i += 1;
            }
            'C' => {
                let run_start = i;
                while i < chars.len() && chars[i] == 'C' {
                    i += 1;
                }
                let run_len = i - run_start;
                let is_onset = first_vowel.is_some_and(|v_pos| run_start < v_pos);
                let is_coda = first_vowel.is_some_and(|v_pos| run_start > v_pos);
                let pool = if is_onset {
                    &recipe.onsets
                } else if is_coda {
                    &recipe.codas
                } else {
                    &recipe.onsets
                };
                // If an explicit positional pool is defined with cluster entries matching `run_len`,
                // draw one unit cleanly; otherwise fall back to `run_len` consonants.
                let unit =
                    pick_unit(pool, Some(run_len), &fallback_c, stream).ok_or(if is_onset {
                        "empty_onset_pool"
                    } else {
                        "empty_coda_pool"
                    })?;
                out.extend(unit);
            }
            other => {
                out.push(other.to_string());
                i += 1;
            }
        }
    }
    Ok(out)
}

fn generate_roots_v2(
    profile: &PhonologyProfile,
    recipe: &WordShapeRecipeV2,
    existing_spellings: &BTreeSet<String>,
    req: &RootGenerationRequest,
) -> RootGenerationReport {
    let min_syl = req.min_syllables.clamp(1, 6);
    let max_syl = req.max_syllables.clamp(min_syl, 6);
    let max_attempts = req.max_attempts.clamp(1, 50_000);
    let requested = req.count.min(500);

    let tree = RngTree::new(req.seed);
    let path = RngPath::parse("telysta.root_forge.v2").expect("static valid rng path");
    let mut stream = tree.stream(&path);

    let mut seen: BTreeSet<String> = existing_spellings
        .iter()
        .map(|s| s.to_lowercase())
        .collect();
    let mut candidates = Vec::new();
    let mut length_distribution: BTreeMap<usize, usize> = BTreeMap::new();
    let mut rejection_summary: BTreeMap<String, u64> = BTreeMap::new();
    let mut attempts_used: u64 = 0;

    let lengths: Vec<usize> = (min_syl..=max_syl).collect();
    let length_weights: Vec<u64> = lengths
        .iter()
        .map(|len| recipe.length_weights.get(len).copied().unwrap_or(1).max(1) as u64)
        .collect();
    let template_weights: Vec<u64> = recipe
        .templates
        .iter()
        .map(|t| t.weight.max(1) as u64)
        .collect();

    // Detect trivial finite single-choice exhaustion (e.g. locked VC.CCV with banned `tr`)
    let mut consecutive_rejects = 0u64;
    let mut only_fixed_impossible = false;

    while candidates.len() < requested && attempts_used < max_attempts {
        attempts_used += 1;

        let chosen_patterns: Vec<&str> = if !recipe.fixed_syllable_sequence.is_empty() {
            recipe
                .fixed_syllable_sequence
                .iter()
                .map(String::as_str)
                .collect()
        } else {
            let Some(len_idx) = draw_weighted_index(&mut stream, &length_weights) else {
                *rejection_summary
                    .entry("invalid_length_weights".into())
                    .or_default() += 1;
                break;
            };
            let syl_count = lengths[len_idx];
            let mut pats = Vec::with_capacity(syl_count);
            for _ in 0..syl_count {
                let Some(t_idx) = draw_weighted_index(&mut stream, &template_weights) else {
                    break;
                };
                pats.push(recipe.templates[t_idx].pattern.as_str());
            }
            if pats.len() != syl_count {
                *rejection_summary
                    .entry("empty_template".into())
                    .or_default() += 1;
                break;
            }
            pats
        };

        let mut boundaries: Vec<Vec<String>> = Vec::with_capacity(chosen_patterns.len());
        let mut segments: Vec<String> = Vec::new();
        let mut draw_err: Option<&'static str> = None;

        for pat in &chosen_patterns {
            match draw_v2_syllable(pat, profile, recipe, &mut stream) {
                Ok(syl_segs) => {
                    segments.extend(syl_segs.iter().cloned());
                    boundaries.push(syl_segs);
                }
                Err(reason) => {
                    draw_err = Some(reason);
                    break;
                }
            }
        }
        if let Some(reason) = draw_err {
            *rejection_summary.entry(reason.into()).or_default() += 1;
            consecutive_rejects += 1;
            if consecutive_rejects >= 32 && candidates.is_empty() {
                only_fixed_impossible = true;
                break;
            }
            continue;
        }

        let spelling = profile.render_spelling_from_ipa(&segments);
        let key = spelling.to_lowercase();
        if seen.contains(&key) {
            *rejection_summary.entry("duplicate".into()).or_default() += 1;
            consecutive_rejects += 1;
            continue;
        }
        match check_v2_candidate(&segments, &spelling, profile, recipe) {
            Ok(()) => {
                consecutive_rejects = 0;
                seen.insert(key);
                *length_distribution.entry(boundaries.len()).or_default() += 1;
                candidates.push(GeneratedRootCandidate {
                    spelling,
                    ipa_spaced: segments.join(" "),
                    ipa_segments: segments,
                    template_boundaries: boundaries,
                });
            }
            Err(reason) => {
                *rejection_summary.entry(reason.into()).or_default() += 1;
                consecutive_rejects += 1;
            }
        }
    }

    // Check whether a locked fixed-sequence single-unit space was exhausted cleanly
    let single_unit_locked = !recipe.fixed_syllable_sequence.is_empty()
        && recipe.onsets.len() <= 1
        && recipe.nuclei.len() <= 1
        && recipe.codas.len() <= 1;

    let status = if candidates.len() >= requested {
        RootGenerationStatus::Completed
    } else if only_fixed_impossible || single_unit_locked {
        RootGenerationStatus::SpaceExhausted
    } else {
        RootGenerationStatus::BudgetExhausted
    };

    RootGenerationReport {
        seed: req.seed,
        requested,
        status,
        attempts_used,
        max_attempts,
        estimated_max_space: single_unit_locked.then_some(candidates.len() as u64),
        candidates,
        recipe_version: recipe.recipe_version.max(2),
        length_distribution,
        rejection_summary,
    }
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
            recipe_version: 1,
            length_distribution: BTreeMap::new(),
            rejection_summary: BTreeMap::new(),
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
    let mut length_distribution: BTreeMap<usize, usize> = BTreeMap::new();
    let mut rejection_summary: BTreeMap<String, u64> = BTreeMap::new();
    let mut attempts_used: u64 = 0;

    while candidates.len() < requested && attempts_used < max_attempts {
        attempts_used += 1;
        let syl_span = (max_syl - min_syl + 1) as u64;
        let Ok(syl_offset) = stream.uniform(syl_span) else {
            break;
        };
        let syl_count = min_syl + syl_offset as usize;
        let mut segments: Vec<String> = Vec::new();
        let mut boundaries: Vec<Vec<String>> = Vec::with_capacity(syl_count);
        let mut valid_draw = true;

        for _ in 0..syl_count {
            let Ok(tmpl_idx) = stream.uniform(profile.syllable_templates.len() as u64) else {
                valid_draw = false;
                break;
            };
            let tmpl = &profile.syllable_templates[tmpl_idx as usize];
            let mut syl_segs: Vec<String> = Vec::new();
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
                        syl_segs.push(profile.consonants[i as usize].clone());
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
                        syl_segs.push(profile.vowels[i as usize].clone());
                    }
                    other => syl_segs.push(other.to_string()),
                }
            }
            if !valid_draw {
                break;
            }
            segments.extend(syl_segs.iter().cloned());
            boundaries.push(syl_segs);
        }

        if !valid_draw {
            *rejection_summary.entry("invalid_draw".into()).or_default() += 1;
            continue;
        }
        let spelling = profile.render_spelling_from_ipa(&segments);
        let key = spelling.to_lowercase();
        if seen.contains(&key) {
            *rejection_summary.entry("duplicate".into()).or_default() += 1;
        } else if is_valid_candidate(&segments, &spelling, profile) {
            seen.insert(key);
            *length_distribution.entry(boundaries.len()).or_default() += 1;
            candidates.push(GeneratedRootCandidate {
                spelling,
                ipa_spaced: segments.join(" "),
                ipa_segments: segments,
                template_boundaries: boundaries,
            });
        } else {
            *rejection_summary.entry("forbidden".into()).or_default() += 1;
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
        recipe_version: 1,
        length_distribution,
        rejection_summary,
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
            word_shape_v2: None,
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
            word_shape_v2: None,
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
