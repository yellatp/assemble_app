//! Remote AI provider support — hints and critique only.
//!
//! Assemble ships no local model. AI runs through remote LLM APIs, receives only a compact
//! document map plus the learner's current work, and returns one short hint or critique. It
//! never receives an answer key or reference answer and never changes a score.

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};

const SYSTEM_PROMPT: &str = "You are the Assemble mentor. Give one short hint or critique \
that helps the learner think for themselves. Never give the answer, a score, reference text, \
hidden data, or completed work. Never mention the answer key or the reference solution.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    OpenAi,
    Anthropic,
    DeepSeek,
    Gemini,
    Glm,
    Qwen,
    OpenRouter,
    Custom,
}

pub fn parse_provider(value: &str) -> Result<AiProvider> {
    match value.trim().to_lowercase().as_str() {
        "openai" => Ok(AiProvider::OpenAi),
        "anthropic" => Ok(AiProvider::Anthropic),
        "deepseek" => Ok(AiProvider::DeepSeek),
        "gemini" => Ok(AiProvider::Gemini),
        "glm" | "zhipu" | "zhipuai" => Ok(AiProvider::Glm),
        "qwen" => Ok(AiProvider::Qwen),
        "openrouter" => Ok(AiProvider::OpenRouter),
        "custom" | "other" | "openai-compatible" => Ok(AiProvider::Custom),
        other => Err(Error::User(format!("unknown AI provider: {other}"))),
    }
}

impl AiProvider {
    pub fn id(self) -> &'static str {
        match self {
            AiProvider::OpenAi => "openai",
            AiProvider::Anthropic => "anthropic",
            AiProvider::DeepSeek => "deepseek",
            AiProvider::Gemini => "gemini",
            AiProvider::Glm => "glm",
            AiProvider::Qwen => "qwen",
            AiProvider::OpenRouter => "openrouter",
            AiProvider::Custom => "custom",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            AiProvider::OpenAi => "https://api.openai.com/v1",
            AiProvider::Anthropic => "https://api.anthropic.com/v1",
            AiProvider::DeepSeek => "https://api.deepseek.com/v1",
            AiProvider::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            AiProvider::Glm => "https://open.bigmodel.cn/api/paas/v4",
            AiProvider::Qwen => "https://dashscope.aliyuncs.com/compatible-mode/v1",
            AiProvider::OpenRouter => "https://openrouter.ai/api/v1",
            AiProvider::Custom => "",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConfig {
    pub provider: AiProvider,
    pub model: String,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HintContext {
    pub mission_id: String,
    pub mission_title: String,
    pub brief: String,
    pub step: String,
    pub learner_work: String,
    pub question: String,
    #[serde(default)]
    pub role_guidance: String,
    #[serde(default)]
    pub sector_guidance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HintResult {
    pub provider: AiProvider,
    pub model: String,
    pub text: String,
}

/// Build the two-message request. The system prompt forbids answers/scores/reference, and
/// the user message carries only whitelisted context plus a structural document map.
pub fn build_hint_messages(
    config: &AiConfig,
    context: &HintContext,
    document_map: &str,
) -> Vec<AiMessage> {
    let _ = config;
    let user = [
        format!("Mission: {}", sanitize(&context.mission_id, 200)),
        format!("Title: {}", sanitize(&context.mission_title, 300)),
        format!("Step: {}", sanitize(&context.step, 100)),
        format!("Brief: {}", sanitize(&context.brief, 2000)),
        format!("Learner work:\n{}", sanitize(&context.learner_work, 4000)),
        format!(
            "Relevant document structure (headings and relationships only):\n{}",
            sanitize(document_map, 6000)
        ),
        format!("Question: {}", sanitize(&context.question, 1000)),
    ]
    .join("\n\n");
    vec![
        AiMessage {
            role: "system".to_string(),
            content: compose_system_prompt(&context.role_guidance, &context.sector_guidance),
        },
        AiMessage {
            role: "user".to_string(),
            content: user,
        },
    ]
}

/// Call the provider and return its hint text. OpenAI-compatible providers (OpenAI, DeepSeek,
/// Qwen, OpenRouter, GLM) use `/chat/completions`; Anthropic uses `/messages`; Gemini uses
/// `:generateContent`. Every provider receives the same hints-only system prompt and only
/// whitelisted context plus the structural document map.
/// Compose the hints-only system prompt from the base guardrails plus role and sector
/// guidance, so every role and sector gets its own designated instruction.
pub fn compose_system_prompt(role_guidance: &str, sector_guidance: &str) -> String {
    let mut prompt = SYSTEM_PROMPT.to_string();
    if !role_guidance.trim().is_empty() {
        prompt.push_str("\n\nRole guidance: ");
        prompt.push_str(role_guidance.trim());
    }
    if !sector_guidance.trim().is_empty() {
        prompt.push_str("\n\nSector guidance: ");
        prompt.push_str(sector_guidance.trim());
    }
    prompt
}

/// A rubric assessment of a learner's free-text answer. `met` and `missed` hold the
/// rubric line texts (or numbers) that the answer satisfied or failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RubricAssessment {
    pub met: Vec<String>,
    pub missed: Vec<String>,
    pub feedback: String,
}

/// Deterministic fallback used by tests (and offline rubric review). A rubric line is
/// "met" when at least one of its significant words appears in the learner's answer.
pub fn rubric_met_lines(text: &str, rubric_lines: &[String]) -> Vec<String> {
    const STOPWORDS: &[&str] = &[
        "the", "and", "are", "for", "not", "was", "has", "its", "off", "you", "your", "his", "her",
        "our", "their", "that", "this", "with", "from", "into", "can",
    ];
    let lower = text.to_lowercase();
    rubric_lines
        .iter()
        .filter(|line| {
            line.split_whitespace()
                .map(|word| {
                    word.trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase()
                })
                .filter(|word| word.len() >= 3 && !STOPWORDS.contains(&word.as_str()))
                .any(|word| lower.contains(&word))
        })
        .cloned()
        .collect()
}

/// Ask the remote provider to assess a free-text answer against a rubric. Returns which
/// rubric lines were met/missed plus one short sentence of feedback.
pub fn assess_rubric(
    config: &AiConfig,
    rubric_lines: &[String],
    learner_text: &str,
    api_key: &str,
) -> Result<RubricAssessment> {
    let rubric = rubric_lines
        .iter()
        .enumerate()
        .map(|(index, line)| format!("{}. {}", index + 1, line))
        .collect::<Vec<_>>()
        .join("\n");
    let system = "You assess one short learner answer against a rubric. Return a JSON object \
with keys \"met\" (array of rubric line numbers the answer satisfies) and \"missed\" (array of \
line numbers it does not), plus \"feedback\" (one short, kind sentence). Return JSON only.";
    let user = format!(
        "Rubric:\n{rubric}\n\nLearner answer:\n{}",
        sanitize(learner_text, 4000)
    );
    let raw = match config.provider {
        AiProvider::Anthropic => request_anthropic(config, system, &user, api_key)?,
        AiProvider::Gemini => request_gemini(config, system, &user, api_key)?,
        _ => request_openai_compatible(
            config,
            &[
                AiMessage {
                    role: "system".to_string(),
                    content: system.to_string(),
                },
                AiMessage {
                    role: "user".to_string(),
                    content: user,
                },
            ],
            api_key,
        )?,
    };
    parse_rubric_assessment(&raw, rubric_lines)
}

fn parse_rubric_assessment(raw: &str, rubric_lines: &[String]) -> Result<RubricAssessment> {
    let start = raw.find('{').unwrap_or(0);
    let end = raw.rfind('}').map(|index| index + 1).unwrap_or(raw.len());
    let json = &raw[start..end];
    #[derive(Deserialize)]
    struct Raw {
        met: Option<Vec<serde_json::Value>>,
        missed: Option<Vec<serde_json::Value>>,
        feedback: Option<String>,
    }
    let parsed: Raw = serde_json::from_str(json)
        .map_err(|error| Error::User(format!("AI rubric response was not JSON: {error}")))?;
    let to_lines = |values: &[serde_json::Value]| -> Vec<String> {
        values
            .iter()
            .filter_map(|value| {
                if let Some(number) = value.as_u64() {
                    rubric_lines.get(number.saturating_sub(1) as usize).cloned()
                } else {
                    value.as_str().map(str::to_string)
                }
            })
            .collect()
    };
    Ok(RubricAssessment {
        met: parsed.met.as_deref().map(to_lines).unwrap_or_default(),
        missed: parsed.missed.as_deref().map(to_lines).unwrap_or_default(),
        feedback: parsed.feedback.unwrap_or_default(),
    })
}

pub fn request_hint(
    config: &AiConfig,
    context: &HintContext,
    document_map: &str,
    api_key: &str,
) -> Result<HintResult> {
    let messages = build_hint_messages(config, context, document_map);
    let system = messages
        .iter()
        .find(|message| message.role == "system")
        .map(|message| message.content.as_str())
        .unwrap_or(SYSTEM_PROMPT);
    let user = messages
        .iter()
        .find(|message| message.role == "user")
        .map(|message| message.content.as_str())
        .unwrap_or_default();

    if config.provider == AiProvider::Custom
        && config.base_url.as_deref().unwrap_or("").trim().is_empty()
    {
        return Err(Error::User(
            "base URL is required for the custom provider".to_string(),
        ));
    }

    let text = match config.provider {
        AiProvider::Anthropic => request_anthropic(config, system, user, api_key)?,
        AiProvider::Gemini => request_gemini(config, system, user, api_key)?,
        _ => request_openai_compatible(config, &messages, api_key)?,
    };
    if text.is_empty() {
        return Err(Error::User("AI provider returned no text".to_string()));
    }
    Ok(HintResult {
        provider: config.provider,
        model: config.model.clone(),
        text,
    })
}

fn base_url(config: &AiConfig) -> String {
    config
        .base_url
        .as_deref()
        .unwrap_or(config.provider.default_base_url())
        .trim_end_matches('/')
        .to_string()
}

fn request_openai_compatible(
    config: &AiConfig,
    messages: &[AiMessage],
    api_key: &str,
) -> Result<String> {
    let endpoint = format!("{}/chat/completions", base_url(config));
    let body = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "stream": false,
        "temperature": 0.2,
    });
    let auth = format!("Bearer {api_key}");
    let raw = post_json(&endpoint, &[("Authorization", auth.as_str())], &body)?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|error| Error::User(format!("AI response was not JSON: {error}")))?;
    Ok(parsed["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string())
}

fn request_anthropic(config: &AiConfig, system: &str, user: &str, api_key: &str) -> Result<String> {
    let endpoint = format!("{}/messages", base_url(config));
    let body = serde_json::json!({
        "model": config.model,
        "max_tokens": 512,
        "system": system,
        "messages": [{"role": "user", "content": user}],
    });
    let raw = post_json(
        &endpoint,
        &[("x-api-key", api_key), ("anthropic-version", "2023-06-01")],
        &body,
    )?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|error| Error::User(format!("AI response was not JSON: {error}")))?;
    Ok(parsed["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string())
}

fn request_gemini(config: &AiConfig, system: &str, user: &str, api_key: &str) -> Result<String> {
    let endpoint = format!(
        "{}/models/{}:generateContent?key={}",
        base_url(config),
        config.model,
        api_key
    );
    let body = serde_json::json!({
        "systemInstruction": {"parts": [{"text": system}]},
        "contents": [{"role": "user", "parts": [{"text": user}]}],
    });
    let raw = post_json(&endpoint, &[], &body)?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|error| Error::User(format!("AI response was not JSON: {error}")))?;
    Ok(parsed["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string())
}

fn post_json(endpoint: &str, headers: &[(&str, &str)], body: &serde_json::Value) -> Result<String> {
    let body_string =
        serde_json::to_string(body).map_err(|error| Error::User(format!("AI body: {error}")))?;
    let mut request = ureq::post(endpoint).header("Content-Type", "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut response = request
        .send(body_string)
        .map_err(|error| Error::User(format!("AI request failed: {error}")))?;
    let status = response.status();
    let raw = response
        .body_mut()
        .read_to_string()
        .map_err(|error| Error::User(format!("AI response unreadable: {error}")))?;
    if status != 200 {
        return Err(Error::User(format!("AI provider returned HTTP {status}")));
    }
    Ok(raw)
}

fn sanitize(value: &str, maximum: usize) -> String {
    let cleaned: String = value
        .chars()
        .map(|character| {
            let code = character as u32;
            if code < 32 || code == 127 {
                ' '
            } else {
                character
            }
        })
        .collect();
    let mut truncated: String = cleaned.chars().take(maximum).collect();
    if cleaned.chars().count() > maximum {
        truncated.push('…');
    }
    truncated
}
