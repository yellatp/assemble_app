use crate::error::{Error, Result};
use crate::scoring::{CheckResult, MissionScores};
use crate::storage::{
    Attempt, InstalledPack, PathSelectionRecord, ScoreRecord, Storage, SubmissionRecord,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassportAttempt {
    pub attempt: Attempt,
    pub submissions: Vec<SubmissionRecord>,
    pub scores: Vec<ScoreRecord>,
    pub summary: Option<MissionScores>,
    pub checks: Vec<CheckResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassportView {
    pub profile: String,
    pub selected_path: Option<PathSelectionRecord>,
    pub installed_packs: Vec<InstalledPack>,
    pub attempts: Vec<PassportAttempt>,
    pub total_hints_used: i64,
    pub self_reviewed_checkpoints: usize,
}

pub fn build(storage: &Storage) -> Result<PassportView> {
    let profile_id = storage.ensure_profile("Local Learner")?;
    let profile = storage
        .profile_name(&profile_id)?
        .unwrap_or_else(|| "Local Learner".to_owned());
    let attempts = storage.attempts_for_profile(&profile_id)?;
    let mut passport_attempts = Vec::with_capacity(attempts.len());
    let mut total_hints_used = 0;
    let mut self_reviewed_checkpoints = 0;
    for attempt in attempts {
        let attempt_id = attempt.id.clone();
        total_hints_used += attempt.hints_used;
        let scores = storage.score_records(&attempt_id)?;
        self_reviewed_checkpoints += scores.iter().filter(|score| score.self_reviewed).count();
        passport_attempts.push(PassportAttempt {
            attempt,
            submissions: storage.submission_records(&attempt_id)?,
            scores,
            summary: storage.scores(&attempt_id)?,
            checks: storage.checks(&attempt_id)?,
        });
    }
    Ok(PassportView {
        profile,
        selected_path: storage.path_selection(&profile_id)?,
        installed_packs: storage.list_installed_packs()?,
        attempts: passport_attempts,
        total_hints_used,
        self_reviewed_checkpoints,
    })
}

pub fn render_html(view: &PassportView) -> Result<String> {
    let json = serde_json::to_string_pretty(view)?;
    let mut attempts = String::new();
    for item in &view.attempts {
        let attempt = &item.attempt;
        attempts.push_str(&format!(
            "<section><h2>{mission} <small>{version}</small></h2><dl><dt>Step</dt><dd>{step}</dd><dt>Status</dt><dd>{status}</dd><dt>Hints used</dt><dd>{hints}</dd></dl>",
            mission = escape_html(&attempt.mission_id),
            version = escape_html(&attempt.mission_version),
            step = escape_html(&attempt.step),
            status = if attempt.completed { "complete" } else { "in progress" },
            hints = attempt.hints_used,
        ));
        attempts.push_str("<h3>Scores</h3><table><thead><tr><th>Dimension</th><th>Value</th><th>Source</th></tr></thead><tbody>");
        for score in &item.scores {
            attempts.push_str(&format!(
                "<tr><td>{dimension}</td><td>{value}</td><td>{source}</td></tr>",
                dimension = escape_html(&score.dimension),
                value = score.value,
                source = if score.self_reviewed {
                    "self-reviewed"
                } else {
                    "check"
                },
            ));
        }
        attempts.push_str("</tbody></table><h3>Submitted evidence</h3><ul>");
        for submission in &item.submissions {
            let payload = serde_json::to_string(&submission.payload)?;
            attempts.push_str(&format!(
                "<li><strong>{step}</strong><br><code>{payload}</code></li>",
                step = escape_html(&submission.step),
                payload = escape_html(&payload),
            ));
        }
        attempts.push_str("</ul><h3>Checks</h3><table><thead><tr><th>Test</th><th>Result</th></tr></thead><tbody>");
        for check in &item.checks {
            attempts.push_str(&format!(
                "<tr><td>{test}</td><td>{result}</td></tr>",
                test = escape_html(&check.test_id),
                result = if check.passed { "pass" } else { "fail" },
            ));
        }
        attempts.push_str("</tbody></table></section>");
    }
    let identity = format!(
        "<p><strong>Learner:</strong> {profile}<br><strong>Hints used:</strong> {hints}<br><strong>Self-reviewed checkpoints:</strong> {self_reviewed}</p>",
        profile = escape_html(&view.profile),
        hints = view.total_hints_used,
        self_reviewed = view.self_reviewed_checkpoints,
    );
    Ok(format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Assemble evidence passport</title>
<style>
@page {{ size: A4; margin: 18mm; }}
body {{ font-family: system-ui, sans-serif; color: #18212d; line-height: 1.4; }}
header {{ border-bottom: 3px solid #1f5fbf; margin-bottom: 1.5rem; }}
h1 {{ margin-bottom: 0.25rem; }}
section {{ page-break-inside: avoid; margin-bottom: 2rem; }}
table {{ border-collapse: collapse; width: 100%; }}
th, td {{ border: 1px solid #c7d0dc; padding: 0.4rem; text-align: left; }}
code {{ white-space: pre-wrap; word-break: break-word; font-size: 0.8rem; }}
small {{ color: #5a6776; }}
@media print {{ body {{ font-size: 10pt; }} }}
</style>
</head>
<body>
<header><h1>Assemble evidence passport</h1>{identity}</header>
<main>{attempts}</main>
<script type="application/json" id="passport-data">{json}</script>
</body>
</html>
"#,
        identity = identity,
        attempts = attempts,
        json = escape_html(&json),
    ))
}

pub fn render_html_from_storage(storage: &Storage) -> Result<String> {
    render_html(&build(storage)?)
}

fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

pub fn export_json(view: &PassportView) -> Result<String> {
    serde_json::to_string_pretty(view).map_err(Error::from)
}
