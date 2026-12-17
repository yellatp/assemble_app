import { invoke } from "@tauri-apps/api/core";

export type HintResult = {
  provider: string;
  model: string;
  text: string;
};

export type HintInput = {
  question: string;
  missionId: string;
  missionTitle: string;
  brief: string;
  step: string;
  learnerWork: string;
  tried?: string;
  attemptId?: string;
};

export type AiMessage = {
  role: string;
  content: string;
};

export type AiConfig = {
  provider: string;
  model: string;
  baseUrl: string;
  assistantName: string;
};

export function askAiHint(input: HintInput): Promise<HintResult> {
  return invoke<HintResult>("ask_ai_hint", { input });
}

export function previewAiHint(input: HintInput): Promise<AiMessage[]> {
  return invoke<AiMessage[]>("preview_ai_hint", { input });
}

export function getAiConfig(): Promise<AiConfig> {
  return invoke<AiConfig>("get_ai_config");
}

export function saveAiConfig(config: AiConfig): Promise<void> {
  return invoke<void>("save_ai_config", { input: config });
}

export function setAiApiKey(provider: string, apiKey: string): Promise<void> {
  return invoke<void>("set_ai_api_key", { input: { provider, apiKey } });
}
