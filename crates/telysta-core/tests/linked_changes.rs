use telysta_core::linked::{preview, Companion, Outcome, Scope, Trial, TrialStep};

fn step(key: u32, rule: &str, primary: u8, linked: Option<(&str, u8)>) -> TrialStep {
    TrialStep {
        key,
        rule: rule.into(),
        chance: primary,
        companion: linked.map(|(output, chance)| Companion {
            output: output.into(),
            chance,
        }),
    }
}

fn trial(words: &[&str]) -> Trial {
    Trial {
        seed: 42,
        scope: Scope::Event,
        vowels: vec!["a".into(), "i".into()],
        words: words.iter().map(|s| s.to_string()).collect(),
        steps: vec![step(7, "k -> kʲ / * _ i", 100, Some(("t͡ʃ", 100)))],
    }
}

#[test]
fn c07_parent_required_only_its_hits_can_change() {
    let mut req = trial(&["k i kʲ i k a k i", "kʲ i"]);
    let rows = preview(&req).unwrap();
    assert_eq!(rows[0].steps[0].output, "t͡ʃ i kʲ i k a t͡ʃ i");
    assert_eq!(
        rows[0].steps[0]
            .hits
            .iter()
            .map(|h| h.offset)
            .collect::<Vec<_>>(),
        [0, 6]
    );
    assert!(rows[1].steps[0].hits.is_empty());
    req.steps[0].chance = 0;
    let off = preview(&req).unwrap();
    assert_eq!(off[0].steps[0].output, req.words[0]);
    assert!(off[0].steps[0]
        .hits
        .iter()
        .all(|h| h.outcome == Outcome::Skipped && h.companion_roll.is_none()));
    req.steps[0].chance = 100;
    req.steps[0].companion = None;
    let plain = preview(&req).unwrap();
    assert_eq!(plain[0].steps[0].output, "kʲ i kʲ i k a kʲ i");
    assert!(plain[0].steps[0]
        .hits
        .iter()
        .all(|h| h.outcome == Outcome::Primary && h.companion_roll.is_none()));
    req.steps[0].companion = Some(Companion {
        output: "t͡ʃ".into(),
        chance: 0,
    });
    assert_eq!(
        preview(&req).unwrap()[0].steps[0].output,
        plain[0].steps[0].output
    );
}

#[test]
fn c21_event_draws_are_shared_and_later_steps_run_on_realized_output() {
    let mut req = trial(&["a n", "p a n", "a", "ã"]);
    req.steps = vec![
        step(4, "a n -> a / * _ #", 100, Some(("ã", 100))),
        step(6, "ã -> õ / * _ #", 100, None),
    ];
    let rows = preview(&req).unwrap();
    assert_eq!(rows[0].steps[0].output, "ã");
    assert_eq!(
        rows[0].steps[0].hits[0].primary_roll,
        rows[1].steps[0].hits[0].primary_roll
    );
    assert_eq!(
        rows[0].steps[0].hits[0].companion_roll,
        rows[1].steps[0].hits[0].companion_roll
    );
    assert_eq!(rows[1].steps[1].output, "p õ");
    assert_eq!(rows[2].steps[1].output, "a");
    assert!(rows[3].steps[0].hits.is_empty());
    req.steps.reverse();
    assert_eq!(preview(&req).unwrap()[1].steps[1].output, "p ã");
}

#[test]
fn c21_site_streams_survive_insertions_replay_and_toggling_the_companion() {
    let mut req = trial(&["k i k i k i k i", "a k i"]);
    req.scope = Scope::Site;
    let rows = preview(&req).unwrap();
    assert_eq!(rows, preview(&req).unwrap());
    let draws = |r: &telysta_core::linked::Trace| {
        r.steps
            .last()
            .unwrap()
            .hits
            .iter()
            .map(|h| h.primary_roll)
            .collect::<Vec<_>>()
    };
    let first = draws(&rows[0]);
    assert!(first.iter().any(|v| *v != first[0]));
    req.words.reverse();
    req.steps.insert(0, step(77, "x -> z / * _ *", 100, None));
    assert_eq!(rows[0].steps[0], preview(&req).unwrap()[1].steps[1]);
    req.steps[1].companion = None;
    assert_eq!(first, draws(&preview(&req).unwrap()[1]));
}

#[test]
fn c07_one_pass_even_when_output_matches_again_and_deletion_stays_empty() {
    let mut req = trial(&["a a a", "x"]);
    req.steps = vec![
        step(1, "a a -> a a a / * _ *", 100, None),
        step(2, "x -> 0 / * _ *", 100, None),
    ];
    let rows = preview(&req).unwrap();
    assert_eq!(rows[0].steps[0].output, "a a a a");
    assert_eq!(rows[1].steps[1].output, "");
}

#[test]
fn c34_reject_invalid_or_unsupported_input_and_expansion_before_reporting() {
    let mut req = trial(&["k i"]);
    for bad in [
        step(1, "k -> kʲ / * _ i", 101, None),
        step(1, "k -> kʲ / * _ i", 99, Some(("x", 101))),
        step(1, "k -> k / * _ i", 100, Some(("j", 50))),
        step(1, "k -> kʲ / * _ i", 100, Some(("kʲ", 30))),
        step(1, "0 -> t / * _ *", 100, None),
        step(1, "p,k -> b,g / * _ *", 100, None),
        step(1, "k -> p / * _ *", 100, Some(("p / V _ #", 99))),
    ] {
        req.steps = vec![bad];
        assert!(preview(&req).is_err());
    }
    req.steps = vec![step(1, "a -> a a / * _ *", 100, None); 2];
    assert!(preview(&req).is_err());
    req.steps = vec![step(2, "a -> e / * _ *", 100, Some(("a a", 100)))];
    req.words = vec!["a ".repeat(129)];
    assert!(preview(&req).is_err());
    req.words = vec!["a ".repeat(128)];
    assert_eq!(
        preview(&req).unwrap()[0].steps[0]
            .output
            .split_whitespace()
            .count(),
        256
    );
    req.words = vec!["  ".into()];
    assert!(preview(&req).is_err());
}

#[test]
fn c21_empirical_conditionals_smoke_test_over_fixed_seeds() {
    let mut req = trial(&["k i"]);
    req.steps = vec![step(1, "k -> kʲ / * _ i", 60, Some(("t͡ʃ", 25)))];
    let (mut a, mut b) = (0, 0);
    for seed in 0..4000 {
        req.seed = seed;
        let rows = preview(&req).unwrap();
        let h = &rows[0].steps[0].hits[0];
        assert_eq!(h.companion_roll.is_some(), h.primary_roll <= 60);
        if h.outcome != Outcome::Skipped {
            a += 1
        }
        if h.outcome == Outcome::Linked {
            b += 1
        }
    }
    assert!(
        (2200..2600).contains(&a) && (510..690).contains(&b),
        "{a}/{b}"
    );
}

#[test]
fn linked_v1_replay_vector_and_ipc_shape() {
    let mut req = trial(&["a n"]);
    req.steps = vec![step(1, "a n -> a / * _ #", 100, Some(("ã", 100)))];
    let trace = serde_json::to_value(preview(&req).unwrap()).unwrap();
    assert_eq!(
        trace,
        serde_json::json!([{"input":"a n","steps":[{
            "key":1,"output":"ã","hits":[{"offset":0,"primaryRoll":97,"companionRoll":57,"outcome":"linked"}]
        }]}])
    );
}

#[test]
fn c07_primary_only_agrees_with_deterministic_kernel() {
    use telysta_core::id::{EventId, RuleId};
    use telysta_core::sound_change::{SoundChangeRule, MAX_OUTPUT_SEGMENTS};
    let mut req = trial(&["a n a n", "k i k i", "a k i", "k k k k", "a n"]);
    let vowels = req.vowels.iter().cloned().collect();
    for src in [
        "k -> p / V _ V",
        "a n -> a / * _ #",
        "k -> 0 / # _ *",
        "k k -> k k k / * _ *",
    ] {
        req.steps = vec![step(2, src, 100, None)];
        let rule = SoundChangeRule::parse_minimal(
            RuleId::new("rul_check").unwrap(),
            EventId::new("evt_check").unwrap(),
            src,
            &vowels,
        )
        .unwrap();
        for row in preview(&req).unwrap() {
            let input: Vec<_> = row.input.split_whitespace().map(String::from).collect();
            let expected = rule.apply_bounded(&input, MAX_OUTPUT_SEGMENTS).unwrap();
            assert_eq!(row.steps[0].output, expected.output.join(" "));
        }
    }
}

#[test]
fn quickstart_seed_two_separates_joint_primary_and_no_match() {
    let mut req = trial(&["p a n", "d a n", "k a"]);
    req.seed = 2;
    req.scope = Scope::Site;
    req.steps = vec![step(1, "a n -> a / * _ #", 60, Some(("ã", 25)))];
    let rows = preview(&req).unwrap();
    assert_eq!(rows[0].steps[0].output, "p ã");
    assert_eq!(rows[0].steps[0].hits[0].outcome, Outcome::Linked);
    assert_eq!(rows[1].steps[0].output, "d a");
    assert_eq!(rows[1].steps[0].hits[0].outcome, Outcome::Primary);
    assert!(rows[2].steps[0].hits.is_empty());
}
