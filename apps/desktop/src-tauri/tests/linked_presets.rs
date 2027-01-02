use telysta_core::linked::{preview, Companion, Outcome, Scope, Trial, TrialStep};

#[test]
fn shipped_examples_match_both_explicit_outcomes() {
    let presets: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../src/lib/linkedPresets.json")).unwrap();
    assert!(!presets.is_empty());
    for p in presets {
        let mut req = Trial {
            seed: 0,
            scope: Scope::Event,
            words: vec![p["sample"].as_str().unwrap().into()],
            vowels: vec!["a".to_owned(), "u".to_owned()],
            steps: vec![TrialStep {
                key: 1,
                rule: p["rule"].as_str().unwrap().into(),
                chance: 100,
                companion: None,
            }],
        };
        let plain = preview(&req).unwrap();
        assert_eq!(plain[0].steps[0].output, p["primary"]);
        req.steps[0].companion = Some(Companion {
            output: p["output"].as_str().unwrap().into(),
            chance: 100,
        });
        let joint = preview(&req).unwrap();
        assert_eq!(joint[0].steps[0].output, p["joint"]);
        assert_eq!(joint[0].steps[0].hits.len(), 1);
        assert_eq!(joint[0].steps[0].hits[0].outcome, Outcome::Linked);
    }
}

#[test]
fn basic_rule_labels_match_the_deterministic_engine() {
    use telysta_core::id::{EventId, RuleId};
    use telysta_core::sound_change::{SoundChangeRule, MAX_OUTPUT_SEGMENTS};
    let examples: serde_json::Value =
        serde_json::from_str(include_str!("../../src/lib/ruleExamples.json")).unwrap();
    let vowels = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for (id, entry) in examples.as_object().unwrap() {
        let rule = SoundChangeRule::parse_minimal(
            RuleId::new("rul_ui").unwrap(),
            EventId::new("evt_ui").unwrap(),
            entry["rule"].as_str().unwrap(),
            &vowels,
        )
        .unwrap();
        let input: Vec<_> = entry["input"]
            .as_str()
            .unwrap()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        assert_eq!(
            rule.apply_bounded(&input, MAX_OUTPUT_SEGMENTS)
                .unwrap()
                .output
                .join(" "),
            entry["output"],
            "{id}"
        );
    }
}

#[test]
fn natural_class_rules_parse_in_deterministic_engine() {
    use telysta_core::id::{EventId, RuleId};
    use telysta_core::sound_change::{SoundChangeRule, MAX_OUTPUT_SEGMENTS};
    let src = include_str!("../../src/lib/naturalClassRules.ts");
    let vowels = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut parsed_count = 0usize;
    for line in src.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("rule: '") {
            let dsl = rest.trim_end_matches("',");
            let rule = SoundChangeRule::parse_minimal(
                RuleId::new("rul_nc").unwrap(),
                EventId::new("evt_nc").unwrap(),
                dsl,
                &vowels,
            )
            .unwrap_or_else(|err| panic!("natural class rule failed to parse: {dsl}: {err:?}"));
            let sample = vec!["a".to_owned(), "p".to_owned(), "a".to_owned()];
            let _ = rule.apply_bounded(&sample, MAX_OUTPUT_SEGMENTS).unwrap();
            parsed_count += 1;
        }
    }
    assert!(
        parsed_count >= 16,
        "expected >= 16 natural-class rules, found {parsed_count}"
    );
}

// N09: inputs/outputs are segment sequences. Never derive expectations from the DSL.
// Each row has a positive, a nonmatching control, and a boundary/contrast example.
#[test]
fn natural_class_catalog_matches_segment_examples_and_controls() {
    use std::collections::BTreeMap;
    use telysta_core::id::{EventId, RuleId};
    use telysta_core::sound_change::{SoundChangeRule, MAX_OUTPUT_SEGMENTS};

    let mut rules = BTreeMap::new();
    let mut pending = None;
    for line in include_str!("../../src/lib/naturalClassRules.ts")
        .lines()
        .map(str::trim)
    {
        if let Some(id) = line
            .strip_prefix("id: 'nc_")
            .and_then(|s| s.strip_suffix("',"))
        {
            assert!(pending.replace(id).is_none(), "missing rule before {id}");
        }
        if let Some(dsl) = line
            .strip_prefix("rule: '")
            .and_then(|s| s.strip_suffix("',"))
        {
            let id = pending.take().expect("rule missing a catalog id");
            assert!(rules.insert(id, dsl).is_none(), "duplicate {id}");
        }
    }
    assert!(pending.is_none());
    let vowels = ["a", "e", "i", "o", "u"]
        .map(str::to_string)
        .into_iter()
        .collect();
    let cases = [
        (
            "intervocalic_stop_voicing",
            "a p a t a k a",
            "a b a d a g a",
            "s p a",
            "p a k",
            "p a k",
        ),
        (
            "intervocalic_spirantization",
            "a b a d a g a",
            "a β a ð a ɣ a",
            "a b r",
            "b i g",
            "b i g",
        ),
        (
            "voiceless_stop_spirantization",
            "p a t a k",
            "f a θ a x",
            "b d g",
            "p",
            "f",
        ),
        (
            "word_final_devoicing",
            "a z",
            "a s",
            "d a",
            "b d g v",
            "b d g f",
        ),
        (
            "velar_palatalization_series",
            "k i g e",
            "t͡ʃ i d͡ʒ e",
            "k a g u",
            "i k",
            "i k",
        ),
        (
            "coronal_palatalization",
            "t i d j s i n j",
            "t͡ʃ i d͡ʒ j ʃ i ɲ j",
            "t a",
            "i t",
            "i t",
        ),
        (
            "nasal_labial_assimilation",
            "a n p a n b",
            "a m p a m b",
            "n t",
            "p n",
            "p n",
        ),
        (
            "nasal_velar_assimilation",
            "n k a n g",
            "ŋ k a ŋ g",
            "n p",
            "k n",
            "k n",
        ),
        (
            "intervocalic_rhotacism",
            "a s a z a",
            "a r a r a",
            "t s a",
            "s a z",
            "s a z",
        ),
        (
            "diphthong_monophthongization",
            "a i a u",
            "eː oː",
            "a t i",
            "a i a",
            "eː a",
        ),
        ("back_vowel_fronting", "k u t o", "k y t ø", "i e", "o", "ø"),
        ("mid_vowel_raising", "e t o", "i t u", "i u", "e", "i"),
        (
            "final_stop_deletion_series",
            "a k",
            "a",
            "t a",
            "a p t",
            "a p",
        ),
        (
            "final_high_vowel_apocope",
            "t i",
            "t",
            "i t",
            "a i u",
            "a i",
        ),
        (
            "intervocalic_debuccalization",
            "i s e",
            "i h e",
            "i s t",
            "s i s",
            "s i s",
        ),
        (
            "coda_l_vocalization",
            "a l",
            "a w",
            "a l a",
            "l a l",
            "l a w",
        ),
    ];
    for (id, input, output, control, edge, edge_output) in cases {
        let dsl = rules
            .remove(id)
            .unwrap_or_else(|| panic!("missing nc_{id}"));
        let rule = SoundChangeRule::parse_minimal(
            RuleId::new("rul_nc").unwrap(),
            EventId::new("evt_nc").unwrap(),
            dsl,
            &vowels,
        )
        .unwrap();
        for (before, after) in [(input, output), (control, control), (edge, edge_output)] {
            let segments: Vec<_> = before.split_whitespace().map(str::to_string).collect();
            let result = rule.apply_bounded(&segments, MAX_OUTPUT_SEGMENTS).unwrap();
            assert_eq!(
                result.output,
                after.split_whitespace().collect::<Vec<_>>(),
                "{id} / {before}"
            );
        }
    }
    assert!(rules.is_empty(), "unverified rules {rules:?}");
}
