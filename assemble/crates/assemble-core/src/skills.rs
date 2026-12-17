//! Sub-skill progress derived only from recorded attempts, plus a next-mission
//! recommendation from prerequisites and the weakest skill.

use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SubSkillDocument {
    id: String,
    label: String,
    #[serde(default)]
    prerequisites: Vec<String>,
    #[serde(default)]
    follow_up: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct TopSkillDocument {
    #[allow(dead_code)]
    id: String,
    sub_skills: Vec<SubSkillDocument>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SkillMapDocument {
    specialization_id: String,
    skills: Vec<TopSkillDocument>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SkillMapsDocument {
    skill_maps: Vec<SkillMapDocument>,
}

#[derive(Debug, Clone)]
pub struct SubSkill {
    pub id: String,
    pub label: String,
    pub prerequisites: Vec<String>,
    pub follow_up: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SkillMap {
    pub specialization_id: String,
    pub sub_skills: Vec<SubSkill>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillStatus {
    NotStarted,
    Practised,
    Demonstrated,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubSkillStatusView {
    pub id: String,
    pub label: String,
    pub status: SkillStatus,
    pub follow_up: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillProgressView {
    pub specialization_id: String,
    pub skills: Vec<SubSkillStatusView>,
    pub recommended_mission_id: Option<String>,
    pub recommended_mission_title: Option<String>,
}

pub fn load_skill_maps(dir: &Path) -> Result<BTreeMap<String, SkillMap>> {
    let path = dir.join("skill-maps.yaml");
    let text = fs::read_to_string(path)?;
    let document: SkillMapsDocument = noyalib::compat::serde_yaml::from_str(&text)?;
    let mut maps = BTreeMap::new();
    for map in document.skill_maps {
        let mut sub_skills = Vec::new();
        for top in map.skills {
            for sub in top.sub_skills {
                sub_skills.push(SubSkill {
                    id: sub.id,
                    label: sub.label,
                    prerequisites: sub.prerequisites,
                    follow_up: sub.follow_up,
                });
            }
        }
        maps.insert(
            map.specialization_id.clone(),
            SkillMap {
                specialization_id: map.specialization_id,
                sub_skills,
            },
        );
    }
    Ok(maps)
}

/// One recorded attempt joined with the mission's skills.
#[derive(Clone)]
pub struct AttemptSkill {
    pub mission_id: String,
    pub mission_title: String,
    pub skills: Vec<String>,
    pub hints_used: i64,
    pub passed: bool,
}

pub fn compute_progress(skill_map: &SkillMap, attempts: &[AttemptSkill]) -> SkillProgressView {
    let mut statuses: BTreeMap<String, SkillStatus> = BTreeMap::new();
    for skill in &skill_map.sub_skills {
        let relevant: Vec<&AttemptSkill> = attempts
            .iter()
            .filter(|attempt| attempt.skills.iter().any(|id| id == &skill.id))
            .collect();
        let status = if relevant.is_empty() {
            SkillStatus::NotStarted
        } else if relevant
            .iter()
            .any(|attempt| attempt.passed && attempt.hints_used == 0)
        {
            SkillStatus::Demonstrated
        } else {
            SkillStatus::Practised
        };
        statuses.insert(skill.id.clone(), status);
    }

    // The weakest learnable skill: the first not-demonstrated skill whose
    // prerequisites are all demonstrated.
    let mut recommended: Option<&SubSkill> = None;
    for skill in &skill_map.sub_skills {
        if statuses.get(&skill.id) == Some(&SkillStatus::Demonstrated) {
            continue;
        }
        let prereqs_ready = skill
            .prerequisites
            .iter()
            .all(|id| statuses.get(id) == Some(&SkillStatus::Demonstrated));
        if prereqs_ready {
            recommended = Some(skill);
            break;
        }
    }

    let mission = recommended.and_then(|target| {
        attempts.iter().find(|attempt| {
            attempt.skills.contains(&target.id)
                && attempt.skills.iter().all(|id| {
                    id == &target.id || statuses.get(id) == Some(&SkillStatus::Demonstrated)
                })
        })
    });

    SkillProgressView {
        specialization_id: skill_map.specialization_id.clone(),
        skills: skill_map
            .sub_skills
            .iter()
            .map(|skill| SubSkillStatusView {
                id: skill.id.clone(),
                label: skill.label.clone(),
                status: statuses
                    .get(&skill.id)
                    .cloned()
                    .unwrap_or(SkillStatus::NotStarted),
                follow_up: skill.follow_up.clone(),
            })
            .collect(),
        recommended_mission_id: mission.map(|attempt| attempt.mission_id.clone()),
        recommended_mission_title: mission.map(|attempt| attempt.mission_title.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(mission_id: &str, skills: &[&str], hints_used: i64, passed: bool) -> AttemptSkill {
        AttemptSkill {
            mission_id: mission_id.to_string(),
            mission_title: mission_id.to_string(),
            skills: skills.iter().map(|id| id.to_string()).collect(),
            hints_used,
            passed,
        }
    }

    fn map() -> SkillMap {
        SkillMap {
            specialization_id: "analytics.data-analyst".to_string(),
            sub_skills: vec![
                SubSkill {
                    id: "da.sql.select".to_string(),
                    label: "Select".to_string(),
                    prerequisites: vec![],
                    follow_up: None,
                },
                SubSkill {
                    id: "da.sql.aggregate".to_string(),
                    label: "Aggregate".to_string(),
                    prerequisites: vec!["da.sql.select".to_string()],
                    follow_up: None,
                },
                SubSkill {
                    id: "da.sql.join".to_string(),
                    label: "Join".to_string(),
                    prerequisites: vec![
                        "da.sql.select".to_string(),
                        "da.sql.aggregate".to_string(),
                    ],
                    follow_up: None,
                },
            ],
        }
    }

    #[test]
    fn statuses_and_recommendation_follow_attempts() {
        let view = compute_progress(
            &map(),
            &[attempt(
                "m1",
                &["da.sql.select", "da.sql.aggregate"],
                0,
                true,
            )],
        );
        let status = |id: &str| {
            view.skills
                .iter()
                .find(|skill| skill.id == id)
                .unwrap()
                .status
                .clone()
        };
        assert_eq!(status("da.sql.select"), SkillStatus::Demonstrated);
        assert_eq!(status("da.sql.aggregate"), SkillStatus::Demonstrated);
        assert_eq!(status("da.sql.join"), SkillStatus::NotStarted);
        assert_eq!(view.recommended_mission_id.as_deref(), None); // no mission teaches join yet
    }

    #[test]
    fn hints_downgrade_demonstrated_to_practised() {
        let view = compute_progress(&map(), &[attempt("m1", &["da.sql.select"], 1, true)]);
        let select = view
            .skills
            .iter()
            .find(|skill| skill.id == "da.sql.select")
            .unwrap();
        assert_eq!(select.status, SkillStatus::Practised);
    }

    #[test]
    fn recommends_mission_teaching_the_weakest_learnable_skill() {
        let view = compute_progress(
            &map(),
            &[
                attempt("m1", &["da.sql.select"], 0, true),
                attempt("m2", &["da.sql.select", "da.sql.aggregate"], 0, true),
                attempt("m3", &["da.sql.aggregate", "da.sql.join"], 0, false),
            ],
        );
        // join is now learnable (select + aggregate demonstrated) and m3 teaches it.
        assert_eq!(view.recommended_mission_id.as_deref(), Some("m3"));
    }

    #[test]
    fn skips_a_skill_whose_prerequisite_is_taught_in_a_later_mission() {
        let view = compute_progress(
            &map(),
            &[
                attempt("m1", &["da.sql.select"], 0, true),
                // m2 teaches join but aggregate is not demonstrated yet.
                attempt("m2", &["da.sql.aggregate", "da.sql.join"], 0, false),
            ],
        );
        // aggregate is the weakest learnable skill, not join (whose prereq aggregate
        // is not yet demonstrated).
        assert_eq!(view.recommended_mission_id.as_deref(), None);
        let aggregate = view
            .skills
            .iter()
            .find(|skill| skill.id == "da.sql.aggregate")
            .unwrap();
        assert_eq!(aggregate.status, SkillStatus::Practised);
    }

    #[test]
    fn does_not_recommend_a_mission_teaching_a_skill_before_its_prerequisite() {
        let view = compute_progress(
            &map(),
            &[
                attempt("m1", &["da.sql.select"], 0, true),
                // join taught while aggregate is not demonstrated.
                attempt("m2", &["da.sql.join"], 0, false),
            ],
        );
        assert_eq!(view.recommended_mission_id.as_deref(), None);
    }

    #[test]
    fn carries_follow_up_prompt_to_the_view() {
        let mut map = map();
        map.sub_skills[0].follow_up = Some("Can you filter with two conditions?".to_string());
        let view = compute_progress(&map, &[attempt("m1", &["da.sql.select"], 0, true)]);
        let select = view
            .skills
            .iter()
            .find(|skill| skill.id == "da.sql.select")
            .unwrap();
        assert_eq!(
            select.follow_up.as_deref(),
            Some("Can you filter with two conditions?")
        );
    }
}
