import { useEffect, useState } from "react";
import { getAiConfig, saveAiConfig, setAiApiKey } from "../ai-api";
import { ChatbotMark } from "../components/ChatbotMark";

type ProviderSpec = {
  id: string;
  label: string;
  baseUrl: string;
  models: string[];
};

const PROVIDERS: ProviderSpec[] = [
  {
    id: "openai",
    label: "OpenAI",
    baseUrl: "https://api.openai.com/v1",
    models: ["gpt-4o-mini", "gpt-4o", "gpt-4.1-mini", "gpt-4.1", "o3-mini"],
  },
  {
    id: "anthropic",
    label: "Anthropic",
    baseUrl: "https://api.anthropic.com/v1",
    models: ["claude-3-5-haiku-latest", "claude-3-5-sonnet-latest", "claude-3-7-sonnet-latest"],
  },
  {
    id: "deepseek",
    label: "DeepSeek",
    baseUrl: "https://api.deepseek.com/v1",
    models: ["deepseek-chat", "deepseek-reasoner"],
  },
  {
    id: "gemini",
    label: "Gemini",
    baseUrl: "https://generativelanguage.googleapis.com/v1beta",
    models: ["gemini-2.0-flash", "gemini-2.5-pro", "gemini-1.5-pro"],
  },
  {
    id: "glm",
    label: "GLM (Zhipu)",
    baseUrl: "https://open.bigmodel.cn/api/paas/v4",
    models: ["glm-4-flash", "glm-4", "glm-4-plus"],
  },
  {
    id: "qwen",
    label: "Qwen",
    baseUrl: "https://dashscope.aliyuncs.com/compatible-mode/v1",
    models: ["qwen-plus", "qwen-max", "qwen-turbo"],
  },
  {
    id: "openrouter",
    label: "OpenRouter",
    baseUrl: "https://openrouter.ai/api/v1",
    models: [
      "openai/gpt-4o-mini",
      "anthropic/claude-3.5-sonnet",
      "meta-llama/llama-3.3-70b-instruct",
    ],
  },
  { id: "custom", label: "Custom (OpenAI-compatible)", baseUrl: "", models: [] },
];

function providerSpec(id: string): ProviderSpec {
  return PROVIDERS.find((item) => item.id === id) ?? PROVIDERS[0];
}

export function AiSettings() {
  const [provider, setProvider] = useState("openai");
  const [model, setModel] = useState("gpt-4o-mini");
  const [baseUrl, setBaseUrl] = useState("https://api.openai.com/v1");
  const [apiKey, setApiKey] = useState("");
  const [assistantName, setAssistantName] = useState("Dobby");
  const [status, setStatus] = useState("");

  const spec = providerSpec(provider);
  const isCustom = provider === "custom";
  const modelOptions = spec.models.includes(model) ? spec.models : [model, ...spec.models];

  useEffect(() => {
    void getAiConfig()
      .then((config) => {
        const saved = providerSpec(config.provider);
        setProvider(saved.id);
        setModel(config.model || saved.models[0] || "");
        setBaseUrl(config.baseUrl || saved.baseUrl);
        setAssistantName(config.assistantName || "Dobby");
      })
      .catch(() => undefined);
  }, []);

  const selectProvider = (id: string) => {
    const next = providerSpec(id);
    setProvider(id);
    setModel(next.models[0] ?? "");
    setBaseUrl(next.baseUrl);
  };

  const save = async () => {
    setStatus("Saving…");
    try {
      await saveAiConfig({ provider, model, baseUrl, assistantName });
      if (apiKey.trim()) {
        await setAiApiKey(provider, apiKey.trim());
        setApiKey("");
      }
      setStatus("Saved. The API key stays in your OS keychain.");
    } catch (reason) {
      setStatus(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <section className="screen settings-panel">
      <div className="ai-settings-head">
        <ChatbotMark width={64} />
        <div>
          <h1>AI Assistant</h1>
          <p>
            Pick a provider and model, then paste your API key. The key stays in your OS keychain —
            it never touches the app's files or logs.
          </p>
        </div>
      </div>

      <div className="setup-form ai-settings">
        <label htmlFor="ai-assistant-name">
          Assistant name
          <input
            id="ai-assistant-name"
            onChange={(event) => setAssistantName(event.currentTarget.value)}
            placeholder="Dobby"
            value={assistantName}
          />
          <span className="field-note">Leave blank to use the default name “Dobby”.</span>
        </label>
        <label htmlFor="ai-provider">
          Provider
          <select
            id="ai-provider"
            onChange={(event) => selectProvider(event.currentTarget.value)}
            value={provider}
          >
            {PROVIDERS.map((item) => (
              <option key={item.id} value={item.id}>
                {item.label}
              </option>
            ))}
          </select>
        </label>
        <label htmlFor="ai-model">
          Model
          {isCustom ? (
            <input
              id="ai-model"
              onChange={(event) => setModel(event.currentTarget.value)}
              placeholder="model name"
              value={model}
            />
          ) : (
            <select
              id="ai-model"
              onChange={(event) => setModel(event.currentTarget.value)}
              value={model}
            >
              {modelOptions.map((item) => (
                <option key={item} value={item}>
                  {item}
                </option>
              ))}
            </select>
          )}
        </label>
        <label htmlFor="ai-base-url">
          Base URL {isCustom ? "(required)" : "(pre-defined)"}
          {isCustom ? (
            <input
              id="ai-base-url"
              onChange={(event) => setBaseUrl(event.currentTarget.value)}
              placeholder="https://…/v1"
              value={baseUrl}
            />
          ) : (
            <input id="ai-base-url" readOnly value={baseUrl} />
          )}
        </label>
        <label htmlFor="ai-api-key">
          API key
          <input
            id="ai-api-key"
            onChange={(event) => setApiKey(event.currentTarget.value)}
            placeholder="Paste once; stored in keychain"
            type="password"
            value={apiKey}
          />
        </label>
      </div>

      <div className="screen-actions">
        <button onClick={() => void save()} type="button">
          Save AI settings
        </button>
      </div>
      {status ? (
        <p className="ai-settings-status" role="status">
          {status}
        </p>
      ) : null}
    </section>
  );
}
