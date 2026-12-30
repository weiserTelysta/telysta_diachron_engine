//! Docs-as-Code verification: parses runnable `telysta-rule` and `telysta-cases`
//! fenced blocks from BOTH `docs/guide/zh/01-quickstart.md` and `docs/guide/en/01-quickstart.md`
//! and proves they match `telysta_core::sound_change::SoundChangeRule`.

use std::collections::BTreeSet;
use telysta_core::id::{EventId, RuleId};
use telysta_core::sound_change::SoundChangeRule;

fn extract_block(markdown: &str, lang: &str) -> String {
    let opener = format!("```{lang}");
    let start = markdown
        .find(&opener)
        .unwrap_or_else(|| panic!("missing fenced block ```{lang}"));
    let after_open = &markdown[start + opener.len()..];
    let after_newline = after_open
        .find('\n')
        .map(|i| &after_open[i + 1..])
        .expect("newline after fence opener");
    let end = after_newline.find("```").expect("closing fence for block");
    after_newline[..end].trim().to_string()
}

fn verify_guide(rel_path: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel_path);
    let md = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {rel_path}: {e}"));

    let rule_src = extract_block(&md, "telysta-rule");
    let cases_src = extract_block(&md, "telysta-cases");

    let mut vowels = BTreeSet::new();
    let mut cases: Vec<(Vec<String>, Vec<String>)> = Vec::new();

    for line in cases_src.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("vowels:") {
            for v in rest.split_whitespace() {
                vowels.insert(v.to_string());
            }
        } else if let Some((lhs, rhs)) = line.split_once("=>") {
            let input: Vec<String> = lhs.split_whitespace().map(str::to_string).collect();
            let expected: Vec<String> = rhs.split_whitespace().map(str::to_string).collect();
            cases.push((input, expected));
        } else {
            panic!("unexpected line in {rel_path} telysta-cases: {line}");
        }
    }

    assert!(!vowels.is_empty(), "{rel_path} must declare vowels");
    assert!(
        cases.len() >= 4,
        "{rel_path} must include Apa + counterexample cases"
    );

    let rule = SoundChangeRule::parse_minimal(
        RuleId::new("rul_doc_example").unwrap(),
        EventId::new("evt_doc_example").unwrap(),
        &rule_src,
        &vowels,
    )
    .unwrap_or_else(|e| panic!("failed to parse rule in {rel_path}: {e:?}"));

    for (input, expected) in cases {
        let res = rule.apply(&input);
        assert_eq!(
            res.output, expected,
            "doc example mismatch in {rel_path} for input {input:?}"
        );
    }
}

#[test]
fn bilingual_quickstart_guides_match_rust_core_behavior() {
    verify_guide("../../docs/guide/zh/01-quickstart.md");
    verify_guide("../../docs/guide/en/01-quickstart.md");
}
