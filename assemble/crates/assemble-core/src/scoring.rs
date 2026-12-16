use crate::packs::load::MissionDocument;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
    pub test_id: String,
    pub passed: bool,
    pub output: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InvestigatePayload {
    pub citations: Vec<String>,
    pub root_cause: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DecidePayload {
    pub option_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DefendPayload {
    pub answers: Vec<String>,
    pub checklist: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReflectPayload {
    pub report: String,
    pub checklist: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MissionScores {
    pub thinking: f64,
    pub judgment: f64,
    pub practical: f64,
    pub critical_passed: bool,
    pub passed: bool,
}

pub fn thinking_score(mission: &MissionDocument, payload: &InvestigatePayload) -> f64 {
    let accepted: BTreeSet<&str> = mission
        .investigate
        .accepted_citations
        .iter()
        .map(String::as_str)
        .collect();
    let matched = payload
        .citations
        .iter()
        .filter(|citation| accepted.contains(citation.as_str()))
        .collect::<BTreeSet<_>>()
        .len();
    let citation_fraction = if mission.investigate.required_citations == 0 {
        0.0
    } else {
        (matched as f64 / mission.investigate.required_citations as f64).min(1.0)
    };
    let root_fraction = mission
        .investigate
        .root_causes
        .iter()
        .any(|cause| cause.id == payload.root_cause && cause.correct) as u8
        as f64;
    let weights = &mission.scoring.thinking;
    round2(
        f64::from(weights.citations) * citation_fraction
            + f64::from(weights.root_cause) * root_fraction,
    )
}

pub fn decision_points(mission: &MissionDocument, payload: &DecidePayload) -> u8 {
    if mission.decide.reason_required && payload.reason.trim().is_empty() {
        return 0;
    }
    mission
        .decide
        .options
        .iter()
        .find(|option| option.id == payload.option_id)
        .map(|option| option.points)
        .unwrap_or(0)
}

pub fn judgment_score(
    mission: &MissionDocument,
    points: u8,
    defense_checklist: &[bool],
    report_checklist: &[bool],
) -> f64 {
    let weights = &mission.scoring.judgment;
    let decision_fraction = f64::from(points) / 100.0;
    let defense_fraction = checklist_fraction(defense_checklist);
    let report_fraction = checklist_fraction(report_checklist);
    round2(
        f64::from(weights.decision) * decision_fraction
            + f64::from(weights.defense_checklist) * defense_fraction
            + f64::from(weights.report_checklist) * report_fraction,
    )
}

pub fn practical_score(mission: &MissionDocument, checks: &[CheckResult]) -> f64 {
    let passed = checks
        .iter()
        .filter(|check| check.passed)
        .map(|check| check.test_id.as_str())
        .filter(|test_id| mission.build.tests.iter().any(|test| test.id == *test_id))
        .collect::<BTreeSet<_>>()
        .len();
    let fraction = if mission.build.tests.is_empty() {
        0.0
    } else {
        passed as f64 / mission.build.tests.len() as f64
    };
    round2(f64::from(mission.scoring.practical.tests) * fraction)
}

pub fn critical_tests_passed(mission: &MissionDocument, checks: &[CheckResult]) -> bool {
    mission
        .build
        .tests
        .iter()
        .filter(|test| test.critical)
        .all(|test| {
            checks
                .iter()
                .any(|check| check.test_id == test.id && check.passed)
        })
}

pub fn mission_scores(
    mission: &MissionDocument,
    investigate: &InvestigatePayload,
    decide: &DecidePayload,
    defend: &DefendPayload,
    reflect: &ReflectPayload,
    checks: &[CheckResult],
) -> MissionScores {
    let thinking = thinking_score(mission, investigate);
    let judgment = judgment_score(
        mission,
        decision_points(mission, decide),
        &defend.checklist,
        &reflect.checklist,
    );
    let practical = practical_score(mission, checks);
    let critical_passed = critical_tests_passed(mission, checks);
    let passed = thinking >= 60.0 && judgment >= 60.0 && practical >= 60.0 && critical_passed;
    MissionScores {
        thinking,
        judgment,
        practical,
        critical_passed,
        passed,
    }
}

fn checklist_fraction(values: &[bool]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().filter(|checked| **checked).count() as f64 / values.len() as f64
}

fn round2(value: f64) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    (value.clamp(0.0, 100.0) * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::load::load_starter_pack;

    fn bundle() -> crate::packs::load::MissionBundle {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack");
        load_starter_pack(root).expect("starter pack must load")
    }

    fn passing_checks(mission: &MissionDocument) -> Vec<CheckResult> {
        mission
            .build
            .tests
            .iter()
            .map(|test| CheckResult {
                test_id: test.id.clone(),
                passed: true,
                output: "passed".to_string(),
            })
            .collect()
    }

    fn investigate(root_cause: &str, citations: &[&str]) -> InvestigatePayload {
        InvestigatePayload {
            citations: citations.iter().map(|value| (*value).to_string()).collect(),
            root_cause: root_cause.to_string(),
        }
    }

    fn decide(option_id: &str) -> DecidePayload {
        DecidePayload {
            option_id: option_id.to_string(),
            reason: "Stable keys prevent duplicate writes under retries".to_string(),
        }
    }

    fn defend() -> DefendPayload {
        DefendPayload {
            answers: vec!["A changed payload is rejected with a conflict".to_string()],
            checklist: vec![true, true],
        }
    }

    fn reflect() -> ReflectPayload {
        ReflectPayload {
            report: "Two transfers were created after a retry.".to_string(),
            checklist: vec![true, true],
        }
    }

    #[test]
    fn full_solution_passes() {
        let bundle = bundle();
        let scores = mission_scores(
            &bundle.mission,
            &investigate("retry-as-new", &["logs/api.log:3", "logs/api.log:5"]),
            &decide("idempotency-key"),
            &defend(),
            &reflect(),
            &passing_checks(&bundle.mission),
        );
        assert_eq!(scores.thinking, 100.0);
        assert_eq!(scores.judgment, 100.0);
        assert_eq!(scores.practical, 100.0);
        assert!(scores.critical_passed);
        assert!(scores.passed);
    }

    #[test]
    fn thinking_can_fail() {
        let bundle = bundle();
        let scores = mission_scores(
            &bundle.mission,
            &investigate("slow-db", &["logs/api.log:6"]),
            &decide("idempotency-key"),
            &defend(),
            &reflect(),
            &passing_checks(&bundle.mission),
        );
        assert_eq!(scores.thinking, 0.0);
        assert!(!scores.passed);
    }

    #[test]
    fn time_window_scores_fifty_one_in_judgment() {
        let bundle = bundle();
        let scores = mission_scores(
            &bundle.mission,
            &investigate("retry-as-new", &["logs/api.log:3", "logs/api.log:5"]),
            &decide("time-window"),
            &defend(),
            &reflect(),
            &passing_checks(&bundle.mission),
        );
        assert_eq!(scores.judgment, 51.0);
        assert!(!scores.passed);
    }

    #[test]
    fn practical_can_fail() {
        let bundle = bundle();
        let mut mission = bundle.mission.clone();
        mission.build.tests[1].critical = false;
        let mut checks = passing_checks(&mission);
        checks[1].passed = false;
        checks[2].passed = false;
        let scores = mission_scores(
            &mission,
            &investigate("retry-as-new", &["logs/api.log:3", "logs/api.log:5"]),
            &decide("idempotency-key"),
            &defend(),
            &reflect(),
            &checks,
        );
        assert_eq!(scores.thinking, 100.0);
        assert_eq!(scores.judgment, 100.0);
        assert_eq!(scores.practical, 33.33);
        assert!(scores.critical_passed);
        assert!(!scores.passed);
    }

    #[test]
    fn critical_failure_blocks_pass() {
        let bundle = bundle();
        let mut checks = passing_checks(&bundle.mission);
        checks[0].passed = false;
        let scores = mission_scores(
            &bundle.mission,
            &investigate("retry-as-new", &["logs/api.log:3", "logs/api.log:5"]),
            &decide("idempotency-key"),
            &defend(),
            &reflect(),
            &checks,
        );
        assert!(scores.thinking >= 60.0);
        assert!(scores.judgment >= 60.0);
        assert!(scores.practical >= 60.0);
        assert!(!scores.critical_passed);
        assert!(!scores.passed);
    }

    #[test]
    fn exact_sixty_boundaries_pass() {
        let bundle = bundle();
        let mut mission = bundle.mission.clone();
        mission.scoring.thinking.citations = 60;
        mission.scoring.thinking.root_cause = 40;
        mission.scoring.judgment.decision = 100;
        mission.scoring.judgment.defense_checklist = 0;
        mission.scoring.judgment.report_checklist = 0;
        mission.decide.options[0].points = 60;
        for (index, test) in mission.build.tests.iter_mut().enumerate() {
            test.critical = index < 2;
        }
        for index in 0..2 {
            let mut test = mission.build.tests[2].clone();
            test.id = format!("extra-noncritical-{index}");
            mission.build.tests.push(test);
        }
        let checks = mission
            .build
            .tests
            .iter()
            .take(3)
            .map(|test| CheckResult {
                test_id: test.id.clone(),
                passed: true,
                output: "passed".to_string(),
            })
            .collect::<Vec<_>>();
        let scores = mission_scores(
            &mission,
            &investigate("slow-db", &["logs/api.log:3", "logs/api.log:5"]),
            &decide("idempotency-key"),
            &DefendPayload {
                answers: Vec::new(),
                checklist: Vec::new(),
            },
            &ReflectPayload {
                report: "Boundary report".to_string(),
                checklist: Vec::new(),
            },
            &checks,
        );
        assert_eq!(scores.thinking, 60.0);
        assert_eq!(scores.judgment, 60.0);
        assert_eq!(scores.practical, 60.0);
        assert!(scores.critical_passed);
        assert!(scores.passed);
    }

    #[test]
    fn checklists_are_not_an_extra_pass_gate() {
        let bundle = bundle();
        let scores = mission_scores(
            &bundle.mission,
            &investigate("retry-as-new", &["logs/api.log:3", "logs/api.log:5"]),
            &decide("idempotency-key"),
            &DefendPayload {
                answers: vec!["Defense".to_string()],
                checklist: vec![false, false],
            },
            &ReflectPayload {
                report: "Report".to_string(),
                checklist: vec![false, false],
            },
            &passing_checks(&bundle.mission),
        );
        assert_eq!(scores.judgment, 70.0);
        assert!(scores.passed);
    }

    #[test]
    fn missing_and_unknown_checks_cannot_inflate_practical() {
        let bundle = bundle();
        let checks = vec![
            CheckResult {
                test_id: bundle.mission.build.tests[0].id.clone(),
                passed: true,
                output: "passed".to_string(),
            },
            CheckResult {
                test_id: "unauthored-test".to_string(),
                passed: true,
                output: "passed".to_string(),
            },
        ];
        assert_eq!(practical_score(&bundle.mission, &checks), 33.33);
    }

    #[test]
    fn malformed_in_memory_values_stay_bounded() {
        let bundle = bundle();
        let mut mission = bundle.mission.clone();
        mission.investigate.required_citations = 0;
        let thinking = thinking_score(&mission, &investigate("slow-db", &[]));
        assert_eq!(thinking, 0.0);
        assert!(thinking.is_finite());

        let judgment = judgment_score(&mission, 200, &[true, true], &[true, true]);
        assert_eq!(judgment, 100.0);
    }
}
