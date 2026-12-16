import { useEffect, useState } from "react";
import { getAiConfig, saveAiConfig, setAiApiKey } from "../ai-api";
import { ChatbotMark } from "../components/ChatbotMark";

const PROVIDERS = [
  { id: "openai", label: "OpenAI" },
  { id: "anthropic", label: "Anthropic" },
  { id: "deepseek", label: "DeepSeek" },
  { id: "gemini", label: "Gemini" },
  { id: "glm", label: "GLM (Zhipu)" },
  { id: "qwen", label: "Qwen" },
  { id: "openrouter", label: "OpenRouter" },
  { id: "custom", label: "Custom (OpenAI-compatible)" },
];

export function AiSettings() {
  const [provider, setProvider] = useState("openai");
  const [model, setModel] = useState("gpt-4o-mini");
  const [baseUrl, setBaseUrl] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [status, setStatus] = useState("");

  useEffect(() => {
    void getAiConfig()
      .then((config) => {
        setProvider(config.provider);
        setModel(config.model);
        setBaseUrl(config.baseUrl);
      })
      .catch(() => undefined);
  }, []);

  const save = async () => {
    setStatus("Saving…");
    try {
      await saveAiConfig({ provider, model, baseUrl });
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
        <ChatbotMark width={72} />
        <div>
          <h1>AI assistant</h1>
          <p>
            Bring your own model. Your key is stored only in your OS keychain — it never touches the
            app's files or logs.
          </p>
        </div>
      </div>

      <div className="setup-form ai-settings">
        <label>
          Provider
          <select onChange={(event) => setProvider(event.currentTarget.value)} value={provider}>
            {PROVIDERS.map((item) => (
              <option key={item.id} value={item.id}>
                {item.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          Model
          <input
            onChange={(event) => setModel(event.currentTarget.value)}
            placeholder="gpt-4o-mini"
            value={model}
          />
        </label>
        <label>
          Base URL {provider === "custom" ? "(required)" : "(optional override)"}
          <input
            onChange={(event) => setBaseUrl(event.currentTarget.value)}
            placeholder="https://…/v1"
            value={baseUrl}
          />
        </label>
        <label>
          API key
          <input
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
      {status ? <p role="status">{status}</p> : null}
    </section>
  );
}
