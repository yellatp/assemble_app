use assemble_core::ai::{
    AiConfig, AiProvider, HintContext, build_hint_messages, compose_system_prompt, parse_provider,
};

fn config(provider: AiProvider, model: &str) -> AiConfig {
    AiConfig {
        provider,
        model: model.to_string(),
        base_url: None,
    }
}

fn context() -> HintContext {
    HintContext {
        mission_id: "m1".to_string(),
        mission_title: "Fitting a constant".to_string(),
        brief: "Pick one number for all prices.".to_string(),
        step: "build".to_string(),
        learner_work: "def fit(x): pass".to_string(),
        question: "Why does squared error pick the mean?".to_string(),
        tried: String::new(),
        role_guidance: String::new(),
        sector_guidance: String::new(),
    }
}

#[test]
fn builds_hint_messages_without_answer_key() {
    let messages = build_hint_messages(
        &config(AiProvider::OpenAi, "gpt-test"),
        &context(),
        r#"{"hits":[],"map":[]}"#,
    );
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].role, "system");
    assert!(messages[0].content.contains("Never give the answer"));
    assert!(messages[0].content.contains("reference solution"));

    let user = &messages[1].content;
    assert!(user.contains("Fitting a constant"));
    assert!(user.contains("Why does squared error pick the mean?"));
    assert!(user.contains("Relevant document structure"));
    assert!(!user.contains("SECRET-ANSWER-KEY"));
    assert!(!user.contains("reference_answer"));
}

#[test]
fn composes_role_and_sector_guidance() {
    let prompt = compose_system_prompt(
        "Coach them to think like a Backend Engineer.",
        "Ground hints in banking controls.",
    );
    assert!(prompt.contains("Never give the answer"));
    assert!(prompt.contains("Role guidance: Coach them to think like a Backend Engineer."));
    assert!(prompt.contains("Sector guidance: Ground hints in banking controls."));

    let base = compose_system_prompt("", "");
    assert!(!base.contains("Role guidance"));
    assert!(!base.contains("Sector guidance"));
}

#[test]
fn sanitizes_control_characters() {
    let mut context = context();
    context.question = "line1\nline2\u{0}".to_string();
    let messages = build_hint_messages(&config(AiProvider::OpenAi, "gpt-test"), &context, "");
    let user = &messages[1].content;
    assert!(!user.contains('\u{0}'));
    assert!(user.contains("line1"));
}

#[test]
fn parses_known_and_alias_providers() {
    assert_eq!(parse_provider("openai").unwrap(), AiProvider::OpenAi);
    assert_eq!(parse_provider("anthropic").unwrap(), AiProvider::Anthropic);
    assert_eq!(parse_provider("deepseek").unwrap(), AiProvider::DeepSeek);
    assert_eq!(parse_provider("gemini").unwrap(), AiProvider::Gemini);
    assert_eq!(parse_provider("glm").unwrap(), AiProvider::Glm);
    assert_eq!(parse_provider("zhipu").unwrap(), AiProvider::Glm);
    assert_eq!(parse_provider("qwen").unwrap(), AiProvider::Qwen);
    assert_eq!(
        parse_provider("openrouter").unwrap(),
        AiProvider::OpenRouter
    );
    assert!(parse_provider("unknown").is_err());
}

#[test]
fn providers_have_distinct_base_urls() {
    assert_eq!(
        AiProvider::Glm.default_base_url(),
        "https://open.bigmodel.cn/api/paas/v4"
    );
    assert_eq!(
        AiProvider::Anthropic.default_base_url(),
        "https://api.anthropic.com/v1"
    );
    assert_eq!(
        AiProvider::Gemini.default_base_url(),
        "https://generativelanguage.googleapis.com/v1beta"
    );
    assert_eq!(AiProvider::Glm.id(), "glm");
}
