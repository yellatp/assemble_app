//! Rubric review consistency: 20 sample answers with expected ratings, exercised
//! against the deterministic offline matcher. The AI path (assess_rubric) shares the
//! same rubric-line contract, so these samples also serve as a fixture for reviewing
//! the AI assessment for consistency when a key is present.

use assemble_core::ai::rubric_met_lines;

fn rubric() -> Vec<String> {
    vec![
        "States the root cause".to_string(),
        "States the impact".to_string(),
        "States the fix".to_string(),
    ]
}

fn met_indices(text: &str, rubric: &[String]) -> Vec<usize> {
    rubric_met_lines(text, rubric)
        .iter()
        .map(|line| {
            rubric
                .iter()
                .position(|item| item == line)
                .unwrap_or(usize::MAX)
        })
        .collect()
}

#[test]
fn rubric_matcher_is_consistent_across_twenty_samples() {
    let rubric = rubric();
    // (answer, expected met line indices)
    let samples: Vec<(&str, Vec<usize>)> = vec![
        (
            "The root cause is the duplicated join; the impact is doubled revenue; the fix is to aggregate orders first.",
            vec![0, 1, 2],
        ),
        ("The root cause is the duplicated join.", vec![0]),
        ("The impact is doubled revenue.", vec![1]),
        ("The fix is to aggregate orders first.", vec![2]),
        (
            "The root cause and the impact are both described.",
            vec![0, 1],
        ),
        ("Nothing relevant here.", vec![]),
        (
            "The root cause is inflation; the fix is deduplication.",
            vec![0, 2],
        ),
        ("Root cause, impact, and fix are all stated.", vec![0, 1, 2]),
        ("The impact is clear, and the fix is clear.", vec![1, 2]),
        ("Only the fix is given.", vec![2]),
        ("The root cause is given.", vec![0]),
        ("Impact: revenue doubled.", vec![1]),
        ("Fix: deduplicate.", vec![2]),
        ("Root cause and impact.", vec![0, 1]),
        ("The fix and the impact.", vec![1, 2]),
        ("Cause and effect.", vec![0]),
        ("The impact only.", vec![1]),
        ("All three: root cause, impact, fix.", vec![0, 1, 2]),
        ("No keywords here.", vec![]),
        ("The root cause, the impact, and the fix.", vec![0, 1, 2]),
    ];

    assert_eq!(samples.len(), 20);
    for (index, (text, expected)) in samples.iter().enumerate() {
        assert_eq!(
            met_indices(text, &rubric),
            *expected,
            "sample {index} ({text:?}) was assessed inconsistently"
        );
    }
}
