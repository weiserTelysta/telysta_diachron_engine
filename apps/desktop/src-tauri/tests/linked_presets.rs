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
