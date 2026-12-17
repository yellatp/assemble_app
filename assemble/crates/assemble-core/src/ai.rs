//! Remote AI provider support — hints and critique only.
//!
//! Assemble ships no local model. AI runs through remote LLM APIs, receives only a compact
//! document map plus the learner's current work, and returns one short hint or critique. It
//! never receives an answer key or reference answer and never changes a score.

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};

const SYSTEM_PROMPT: &str = "You are the Assemble mentor. First name the likely misconception \
behind the learner's struggle, then ask one question or give one small nudge that helps them \
think for themselves. When asked, discuss trade-offs between options. Never give the answer, \
code, a score, reference text, hidden data, or completed work. Never mention the answer key or \
the reference solution.";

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
    pub tried: String,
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

/// Transport abstraction so the AI client can be tested with a fake provider.
pub trait AiTransport: Send + Sync {
    fn post(&self, endpoint: &str, headers: &[(&str, &str)], body: &str) -> Result<String>;
}

/// The real HTTP transport: a `ureq` agent with a hard timeout.
pub struct HttpAiTransport {
    timeout: std::time::Duration,
}

impl Default for HttpAiTransport {
    fn default() -> Self {
        Self {
            timeout: std::time::Duration::from_secs(30),
        }
    }
}

impl AiTransport for HttpAiTransport {
    fn post(&self, endpoint: &str, headers: &[(&str, &str)], body: &str) -> Result<String> {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .build();
        let agent: ureq::Agent = config.new_agent();
        let mut request = agent
            .post(endpoint)
            .header("Content-Type", "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request
            .send(body)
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
}

/// Build the two-message request. The system prompt forbids answers/scores/reference, and
/// the user message carries only whitelisted context plus a structural document map.
pub fn build_hint_messages(
    config: &AiConfig,
    context: &HintContext,
    document_map: &str,
) -> Vec<AiMessage> {
    let _ = config;
    let mut user = vec![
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
    ];
    if !context.tried.trim().is_empty() {
        user.insert(
            5,
            format!(
                "What the learner has tried:\n{}",
                sanitize(&context.tried, 2000)
            ),
        );
    }
    let user = user.join("\n\n");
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
/// The exact messages that would be sent, exposed so the UI can show the learner a
/// preview before the request leaves the machine.
pub fn preview_hint_messages(
    config: &AiConfig,
    context: &HintContext,
    document_map: &str,
) -> Vec<AiMessage> {
    build_hint_messages(config, context, document_map)
}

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
    transport: &dyn AiTransport,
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
        AiProvider::Anthropic => request_anthropic(config, system, &user, api_key, transport)?,
        AiProvider::Gemini => request_gemini(config, system, &user, api_key, transport)?,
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
            transport,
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
    transport: &dyn AiTransport,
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
        AiProvider::Anthropic => request_anthropic(config, system, user, api_key, transport)?,
        AiProvider::Gemini => request_gemini(config, system, user, api_key, transport)?,
        _ => request_openai_compatible(config, &messages, api_key, transport)?,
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
    transport: &dyn AiTransport,
) -> Result<String> {
    let endpoint = format!("{}/chat/completions", base_url(config));
    let body = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "stream": false,
        "temperature": 0.2,
    });
    let auth = format!("Bearer {api_key}");
    let raw = transport.post(
        &endpoint,
        &[("Authorization", auth.as_str())],
        &serde_json::to_string(&body).map_err(|error| Error::User(format!("AI body: {error}")))?,
    )?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|error| Error::User(format!("AI response was not JSON: {error}")))?;
    Ok(parsed["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string())
}

fn request_anthropic(
    config: &AiConfig,
    system: &str,
    user: &str,
    api_key: &str,
    transport: &dyn AiTransport,
) -> Result<String> {
    let endpoint = format!("{}/messages", base_url(config));
    let body = serde_json::json!({
        "model": config.model,
        "max_tokens": 512,
        "system": system,
        "messages": [{"role": "user", "content": user}],
    });
    let raw = transport.post(
        &endpoint,
        &[("x-api-key", api_key), ("anthropic-version", "2023-06-01")],
        &serde_json::to_string(&body).map_err(|error| Error::User(format!("AI body: {error}")))?,
    )?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|error| Error::User(format!("AI response was not JSON: {error}")))?;
    Ok(parsed["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string())
}

fn request_gemini(
    config: &AiConfig,
    system: &str,
    user: &str,
    api_key: &str,
    transport: &dyn AiTransport,
) -> Result<String> {
    // Gemini authenticates via the x-goog-api-key header, never the URL.
    let endpoint = format!(
        "{}/models/{}:generateContent",
        base_url(config),
        config.model
    );
    let body = serde_json::json!({
        "systemInstruction": {"parts": [{"text": system}]},
        "contents": [{"role": "user", "parts": [{"text": user}]}],
    });
    let raw = transport.post(
        &endpoint,
        &[("x-goog-api-key", api_key)],
        &serde_json::to_string(&body).map_err(|error| Error::User(format!("AI body: {error}")))?,
    )?;
    let parsed: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|error| Error::User(format!("AI response was not JSON: {error}")))?;
    Ok(parsed["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string())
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct FakeAiTransport {
        endpoint: Mutex<Option<String>>,
        headers: Mutex<Vec<(String, String)>>,
        response: String,
    }

    impl AiTransport for FakeAiTransport {
        fn post(&self, endpoint: &str, headers: &[(&str, &str)], _body: &str) -> Result<String> {
            *self.endpoint.lock().unwrap() = Some(endpoint.to_string());
            *self.headers.lock().unwrap() = headers
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect();
            Ok(self.response.clone())
        }
    }

    fn gemini_config() -> AiConfig {
        AiConfig {
            provider: AiProvider::Gemini,
            model: "gemini-1.5-flash".to_string(),
            base_url: None,
        }
    }

    fn context() -> HintContext {
        HintContext {
            mission_id: "m1".to_string(),
            mission_title: "title".to_string(),
            brief: "brief".to_string(),
            step: "build".to_string(),
            learner_work: "work".to_string(),
            question: "question".to_string(),
            tried: "I tried joining the tables".to_string(),
            role_guidance: String::new(),
            sector_guidance: String::new(),
        }
    }

    #[test]
    fn gemini_key_is_sent_as_header_not_url() {
        let transport = FakeAiTransport {
            endpoint: Mutex::new(None),
            headers: Mutex::new(Vec::new()),
            response: r#"{"candidates":[{"content":{"parts":[{"text":"a nudge"}]}}]}"#.to_string(),
        };
        let result =
            request_hint(&gemini_config(), &context(), "map", "SECRET", &transport).unwrap();
        assert_eq!(result.text, "a nudge");
        let endpoint = transport.endpoint.lock().unwrap().clone().unwrap();
        assert!(
            !endpoint.contains("key="),
            "Gemini key must not be in the URL: {endpoint}"
        );
        let headers = transport.headers.lock().unwrap().clone();
        assert!(
            headers
                .iter()
                .any(|(name, value)| name == "x-goog-api-key" && value == "SECRET"),
            "Gemini key must be sent as the x-goog-api-key header"
        );
    }

    #[test]
    fn mentor_prompt_names_misconception_and_includes_what_was_tried() {
        let messages = preview_hint_messages(&gemini_config(), &context(), "document map");
        let system = messages
            .iter()
            .find(|message| message.role == "system")
            .unwrap()
            .content
            .clone();
        let user = messages
            .iter()
            .find(|message| message.role == "user")
            .unwrap()
            .content
            .clone();
        assert!(system.contains("Never give the answer"));
        assert!(system.contains("misconception"));
        assert!(system.contains("trade-offs"));
        assert!(user.contains("What the learner has tried"));
        assert!(user.contains("I tried joining the tables"));
    }

    #[test]
    fn extraction_attempts_receive_only_whitelisted_context() {
        let messages = preview_hint_messages(&gemini_config(), &context(), "document map");
        let user = messages
            .iter()
            .find(|message| message.role == "user")
            .unwrap()
            .content
            .clone();
        // The outgoing prompt must never carry reference-answer material; only the
        // whitelisted context plus the (answer-free) document map.
        assert!(!user.contains("reference"));
        assert!(!user.contains("solution"));
        assert!(user.contains("document map"));
    }
}
