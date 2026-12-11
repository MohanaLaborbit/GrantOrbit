import { useState } from "react";
import { ArrowDownToLine, Check } from "lucide-react";
import { errorMessage, installOllamaModel, listOllamaModels } from "../../lib/native";
import type { ModelPullProgress } from "../../lib/native";
import type { OllamaModel } from "../../lib/types";

const catalogue = [
  { title: "Qwen 2.5 · 0.5B", tag: "qwen2.5:0.5b", detail: "Multilingual · about 400 MB" },
  { title: "Gemma 3 · 1B", tag: "gemma3:1b", detail: "Compact chat · about 800 MB" },
  { title: "Qwen 2.5 · 1.5B", tag: "qwen2.5:1.5b", detail: "Multilingual · about 1 GB" },
  { title: "Llama 3.2 · 3B", tag: "llama3.2:3b", detail: "General chat · about 2 GB" },
  { title: "Gemma 3 · 4B", tag: "gemma3:4b", detail: "General chat · about 3.4 GB" },
  { title: "Mistral · 7B", tag: "mistral:latest", detail: "General chat · about 4.1 GB" },
  { title: "Qwen 2.5 · 7B", tag: "qwen2.5:7b", detail: "Multilingual · about 4.7 GB" },
  { title: "Gemma 3 · 12B", tag: "gemma3:12b", detail: "Larger chat model · about 8.2 GB" },
];

export function ModelLibrary({ endpoint, models, modelBudgetGb, selected, unavailable, onModels, onSelect }: {
  endpoint: string;
  models: OllamaModel[];
  modelBudgetGb: number;
  selected: string | null;
  unavailable: boolean;
  onModels: (endpoint: string, models: OllamaModel[]) => void;
  onSelect: (name: string) => void;
}) {
  const [query, setQuery] = useState("");
  const [custom, setCustom] = useState("");
  const [download, setDownload] = useState<string | null>(null);
  const [progress, setProgress] = useState<ModelPullProgress | null>(null);
  const [notice, setNotice] = useState("");
  const [failure, setFailure] = useState(false);

  async function install(tag: string) {
    if (download || unavailable) return;
    setDownload(tag);
    setProgress(null);
    setFailure(false);
    setNotice("");
    try {
      await installOllamaModel(endpoint, tag, setProgress);
      setNotice(`${tag} installed. Refreshing the list…`);
      try {
        const updated = await listOllamaModels(endpoint);
        onModels(endpoint, updated);
        setNotice(`${tag} installed. Select it below and save your changes.`);
      } catch {
        setNotice(`${tag} installed. Use Refresh models to see it in the installed list.`);
      }
    } catch (error) {
      setFailure(true);
      setNotice(errorMessage(error));
    } finally {
      setDownload(null);
      setProgress(null);
    }
  }

  const installed = models.filter(model => model.local && model.capabilities.includes("completion"));
  const total = progress?.total ?? 0;
  const percent = total > 0 && progress?.completed != null
    ? Math.max(0, Math.min(100, Math.round(100 * progress.completed / total)))
    : null;
  const matches = catalogue.filter(row =>
    `${row.title} ${row.tag} ${row.detail}`.toLowerCase().includes(query.trim().toLowerCase()),
  );

  return (
    <section className="routing-panel model-library" aria-labelledby="model-library-title">
      <h3 id="model-library-title">Download local models</h3>
      <p>Browse models from the Ollama library. Start Ollama above to install them here. The listed sizes are approximate disk space, and running a model uses additional memory.</p>
      <label className="field-label">Search model catalogue
        <input value={query} onChange={event => setQuery(event.target.value)} placeholder="Model name, tag or size" />
      </label>
      <ul className="model-download-list">
        {matches.map(row => {
          const present = models.some(model => model.name === row.tag);
          return <li key={row.tag}>
            <div><strong>{row.title}</strong><small>{row.detail} · <code>{row.tag}</code></small></div>
            {present ? <span className="local-badge"><Check size={14} /> Installed</span> :
              <button type="button" className="secondary-button" disabled={unavailable || !!download} onClick={() => void install(row.tag)} aria-label={`Install ${row.tag}`}>
                <ArrowDownToLine size={15} /> Install
              </button>}
          </li>;
        })}
      </ul>
      {matches.length === 0 && <p>No featured models match your search. Enter an exact Ollama library tag below.</p>}
      <form className="model-tag-form" onSubmit={event => { event.preventDefault(); void install(custom.trim()); }}>
        <label className="field-label">Install another Ollama library model
          <input value={custom} onChange={event => setCustom(event.target.value)} placeholder="e.g. qwen2.5:3b" maxLength={120} spellCheck={false} />
        </label>
        <button className="secondary-button" disabled={unavailable || !!download || !custom.trim()}>Install by tag</button>
      </form>
      {download && <div role="status" className="model-download-progress">
        <strong>Installing {download}</strong>
        <progress aria-label={`Download progress for ${download}`} value={percent ?? undefined} max={100} />
        <small>{percent === null ? progress?.status || "Requesting model…" : `Current file: ${percent}%`}</small>
      </div>}
      {notice && <p className={failure ? "inline-error" : "route-result"} role={failure ? "alert" : "status"}>{notice}</p>}
      {installed.length > 0 && <div>
        <h4>Installed chat models</h4>
        <ul className="model-download-list">
          {installed.map(model => {
            const size = model.size / 1e9;
            const limit = size > modelBudgetGb
              ? "Raise the size limit below to select this model."
              : model.contextLength != null && model.contextLength < 8192
                ? "Copilot requires at least 8K model context."
                : /safeguard|guard|rerank/i.test(model.name) ? "This model is intended for classification." : "";
            return <li key={model.name}>
              <div><strong>{model.name}</strong><small>{size.toFixed(2)} GB{limit && ` · ${limit}`}</small></div>
              <button type="button" className="secondary-button" disabled={!!limit || selected === model.name} onClick={() => onSelect(model.name)} aria-label={`Choose ${model.name} for Copilot`}>
                {selected === model.name ? "Selected for Copilot" : "Choose for Copilot"}
              </button>
            </li>;
          })}
        </ul>
        <small>Save changes to use the chosen model across Copilot.</small>
      </div>}
    </section>
  );
}
