import { ModelLibrary } from "./ModelLibrary";
import {isLocalProvider} from "../../lib/aiProvider";
import {LocalModelPanel} from "./LocalModelPanel";
import {UserProfilePanel} from "./UserProfilePanel";
import {BackupPanel} from "./BackupPanel";
import { useEffect, useRef, useState } from "react";
import {
  Check, Cloud, Cpu, Database, HardDrive, KeyRound, LoaderCircle, Monitor,
  Moon, Palette, RefreshCw, ShieldCheck, Sun, Trash2, Sparkles,
} from "lucide-react";
import {
  checkOllama, errorMessage, getApiKeyStatus, installOllamaModel, listOllamaModels,
  removeApiKey, saveSettings, startOllama, storeApiKey, previewModelRoute,
} from "../../lib/native";
import type {
  AiProvider, ApiKeyStatus, AppSettings, OllamaModel, OllamaStatus, ThemePreference,
} from "../../lib/types";
import { API_PRIVACY_NOTICE } from "../../lib/privacy";

const providerOptions: { value: AiProvider; name: string; note: string; local: boolean }[] = [
  { value: "ollama", name: "Ollama", note: "Runs on this Mac", local: true },
  { value: "local-openai", name: "Other local server", note: "LM Studio · llama.cpp · Jan", local: true },
  { value: "openai", name: "OpenAI", note: "Cloud API", local: false },
  { value: "anthropic", name: "Anthropic", note: "Cloud API", local: false },
  { value: "google", name: "Google Gemini", note: "Cloud API", local: false },
  { value: "openai-compatible", name: "Custom API", note: "OpenAI-compatible", local: false },
];

export function SettingsPage({ settings, onChange, status, onStatus, onProfileChange }: {
  onProfileChange?:(profile:import("../../lib/types").UserProfile)=>void;
  settings: AppSettings;
  onChange: (value: AppSettings) => void;
  status: OllamaStatus | null;
  onStatus: (value: OllamaStatus) => void;
}) {
  const [draft, setDraft] = useState(settings);
  const endpointRef = useRef(draft.ollamaEndpoint);
  endpointRef.current = draft.ollamaEndpoint;
  const [models, setModels] = useState<OllamaModel[]>([]);
  const [apiKey, setApiKey] = useState("");
  const [keyStatus, setKeyStatus] = useState<ApiKeyStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [modelBusy, setModelBusy] = useState(false);
  const [keyBusy, setKeyBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [routeBusy, setRouteBusy] = useState(false);
  const [routes, setRoutes] = useState<string[]>([]);
  const embeddingModels = models.filter((model) => model.capabilities.includes("embedding") || /embed|bge|nomic/i.test(model.name));

  useEffect(() => {
    if (isLocalProvider(draft.aiProvider)) {
      setKeyStatus(null);
      return;
    }
    getApiKeyStatus(draft.aiProvider).then(setKeyStatus).catch(() => setKeyStatus(null));
  }, [draft.aiProvider]);

  useEffect(() => {
    if (draft.aiProvider === "ollama") void refreshModels();
  }, [draft.aiProvider]);

  function patch(values: Partial<AppSettings>, applyImmediately = false) {
    setDraft(current => ({ ...current, ...values }));
    if (applyImmediately && values.theme) onChange({...settings,theme:values.theme});
  }

  async function refreshModels() {
    setModelBusy(true);
    setNotice(null);
    try {
      const nextStatus = await checkOllama(draft.ollamaEndpoint);
      onStatus(nextStatus);
      setModels(nextStatus.connected ? await listOllamaModels(draft.ollamaEndpoint) : []);
      if (!nextStatus.connected) setNotice(nextStatus.message);
    } catch (cause) {
      setNotice(errorMessage(cause));
    } finally {
      setModelBusy(false);
    }
  }

  async function startLocalAI() {
    setModelBusy(true);
    setNotice("Opening Ollama…");
    try {
      await startOllama();
      for (let attempt = 0; attempt < 12; attempt += 1) {
        await new Promise((resolve) => window.setTimeout(resolve, 500));
        const nextStatus = await checkOllama(draft.ollamaEndpoint);
        onStatus(nextStatus);
        if (nextStatus.connected) {
          const installed = await listOllamaModels(draft.ollamaEndpoint);
          setModels(installed);
          setNotice(installed.length ? "Ollama is ready. Choose your models below." : "Ollama is running, but no models are installed yet.");
          return;
        }
      }
      setNotice("Ollama opened but is still starting. Wait a moment, then refresh models.");
    } catch (cause) {
      setNotice(errorMessage(cause));
    } finally {
      setModelBusy(false);
    }
  }

  async function installRecommendedEmbedding() {
    setModelBusy(true);
    setNotice("Installing the recommended embedding model. This may take a few minutes…");
    try {
      await installOllamaModel(draft.ollamaEndpoint, "nomic-embed-text:latest");
      const installed = await listOllamaModels(draft.ollamaEndpoint);
      setModels(installed);
      patch({ embeddingModel: "nomic-embed-text:latest" });
      setNotice("nomic-embed-text is installed and selected. Save changes to keep it.");
    } catch (cause) {
      setNotice(errorMessage(cause));
    } finally {
      setModelBusy(false);
    }
  }

  async function save() {
    if (draft.aiProvider === "local-openai" && (!draft.localModel?.trim() || !draft.localModelConfirmed)) { setNotice("Choose your local model and confirm local processing first."); return; }
    if (!isLocalProvider(draft.aiProvider)) {
      if (!draft.cloudRiskAccepted) { setNotice("Read and accept the API privacy notice first."); return; }
      if (!draft.cloudModel?.trim()) { setNotice("Enter the model name for your selected provider."); return; }
      if (!keyStatus?.configured) { setNotice("Save an API key to the macOS Keychain before enabling this provider."); return; }
      if (draft.aiProvider === "openai-compatible" && !draft.cloudApiBaseUrl?.trim()) { setNotice("Enter the API base URL for your custom provider."); return; }
    }
    setBusy(true);
    setNotice(null);
    try {
      const saved = await saveSettings(draft);
      onChange(saved);
      setDraft(saved);
      setNotice("Settings saved locally.");
    } catch (cause) {
      setNotice(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function saveApiKey() {
    if(!draft.cloudRiskAccepted){setNotice("Read and accept the API privacy notice before saving your key.");return;}
    setKeyBusy(true);
    setNotice(null);
    try {
      const next = await storeApiKey(draft.aiProvider, apiKey, draft.cloudRiskAccepted);
      setKeyStatus(next);
      setApiKey("");
      setNotice("API key saved securely in the macOS Keychain.");
    } catch (cause) {
      setNotice(errorMessage(cause));
    } finally {
      setKeyBusy(false);
    }
  }

  async function deleteApiKey() {
    setKeyBusy(true);
    setNotice(null);
    try {
      setKeyStatus(await removeApiKey(draft.aiProvider));
      setApiKey("");
      setNotice("API key removed from the macOS Keychain.");
    } catch (cause) {
      setNotice(errorMessage(cause));
    } finally {
      setKeyBusy(false);
    }
  }

  function chooseProvider(aiProvider: AiProvider) {
    patch({ aiProvider, privacyMode: isLocalProvider(aiProvider), cloudRiskAccepted: false });
    setApiKey("");
    setNotice(null);
  }

  return (
    <main className="page settings-page">
      <div className="eyebrow">Preferences</div>
      <div className="page-title-row">
        <div><h1>Settings</h1><p className="page-lead">Choose your AI models and control exactly where GrantOrbit stores and processes data.</p></div>
        <button className="primary-button" onClick={save} disabled={busy}>
          {busy ? <LoaderCircle className="spin" size={17} /> : <Check size={17} />} Save changes
        </button>
      </div>

      <UserProfilePanel onSaved={onProfileChange}/>
      <BackupPanel />
      <SettingsSection icon={Palette} title="Appearance" subtitle="Choose how GrantOrbit looks">
        <div className="theme-options" role="radiogroup" aria-label="Application theme">
          <ThemeOption value="light" selected={draft.theme} icon={Sun} title="Light" note="Bright and focused" onSelect={(theme) => patch({ theme }, true)} />
          <ThemeOption value="dark" selected={draft.theme} icon={Moon} title="Dark" note="Comfortable at night" onSelect={(theme) => patch({ theme }, true)} />
          <ThemeOption value="system" selected={draft.theme} icon={Monitor} title="System" note="Match your Mac" onSelect={(theme) => patch({ theme }, true)} />
        </div>
        <p className="theme-hint">Theme changes are shown immediately. Save to keep your choice for the next launch.</p>
      </SettingsSection>

      <SettingsSection icon={isLocalProvider(draft.aiProvider) ? Cpu : Cloud} title="AI provider" subtitle="Change models whenever you need">
        <div className="provider-options" role="radiogroup" aria-label="AI provider">
          {providerOptions.map((provider) => (
            <button key={provider.value} type="button" role="radio" aria-checked={draft.aiProvider === provider.value} className={`provider-option ${draft.aiProvider === provider.value ? "selected" : ""}`} onClick={() => chooseProvider(provider.value)}>
              {provider.local ? <Cpu size={17} /> : <Cloud size={17} />}
              <span><strong>{provider.name}</strong><small>{provider.note}</small></span>
              {draft.aiProvider === provider.value && <Check size={15} />}
            </button>
          ))}
        </div>

        {draft.aiProvider === "ollama" ? (
          <div className="provider-config">
            <div className="config-title"><div><strong>Local Ollama configuration</strong><p>Models and data remain on this Mac.</p></div><span className="local-badge"><ShieldCheck size={13} /> Local</span></div>
            <label className="field-label">Ollama address<input value={draft.ollamaEndpoint} onChange={(event) => { setModels([]); patch({ ollamaEndpoint: event.target.value }); }} /></label>
            <div className="setting-row">
              <div><span className={`status-dot ${status?.connected ? "status-dot--online" : ""}`} /><strong>{status?.connected ? "Connected" : "Not connected"}</strong><p>{status?.message ?? "Refresh to detect Ollama and its installed models."}</p></div>
              <button className="secondary-button" onClick={status?.connected ? refreshModels : startLocalAI} disabled={modelBusy}>{modelBusy ? <LoaderCircle className="spin" size={15} /> : status?.connected ? <RefreshCw size={15} /> : <Cpu size={15} />} {status?.connected ? "Refresh models" : "Start Ollama"}</button>
            </div>
            <div className="two-fields">
              <ModelField label="Manual chat model" value={draft.chatModel ?? ""} models={models.filter(m => m.local && m.capabilities.includes("completion"))} onChange={(chatModel) => patch({ chatModel: chatModel || null })} placeholder="e.g. llama3.2:latest" />
              <ModelField label="Embedding model" value={draft.embeddingModel ?? ""} models={embeddingModels} onChange={(embeddingModel) => patch({ embeddingModel: embeddingModel || null })} placeholder="e.g. nomic-embed-text:latest" />
            </div>
            <ModelLibrary key={draft.ollamaEndpoint} endpoint={draft.ollamaEndpoint} models={models}
              modelBudgetGb={draft.modelBudgetGb}
              selected={draft.modelSelection === "manual" ? draft.chatModel : null}
              unavailable={modelBusy || !status?.connected || status.endpoint !== draft.ollamaEndpoint.trim().replace(/\/+$/, "")}
              onModels={(endpoint, installed) => { if (endpointRef.current === endpoint) setModels(installed); }}
              onSelect={chatModel => patch({ chatModel, modelSelection: "manual" })}
            />
            <div className="routing-panel">
              <div className="routing-heading"><Sparkles size={21} /><div><strong>Intelligent model selection</strong><p>Match each request to a model already installed on your Mac.</p></div></div>
              <div className="two-fields">
                <label className="field-label">Selection mode<select value={draft.modelSelection} onChange={e => patch({ modelSelection: e.target.value as AppSettings["modelSelection"] })}><option value="automatic">Automatic · match the task</option><option value="manual">Manual · use my chosen model</option></select></label>
                <label className="field-label">Maximum installed model size (GB)<input type="number" min="1" max="128" value={draft.modelBudgetGb} onChange={e => patch({ modelBudgetGb: Number(e.target.value) })} /></label>
              </div>
              <p className="theme-hint">Quick questions and summaries use the smallest eligible model. Reviews, compliance checks and gap analyses prefer reasoning capability, then model size. The size limit is a disk-size filter; runtime memory use is higher and depends on context. Auto mode never downloads models or selects Ollama cloud models.</p>
              <button className="secondary-button" disabled={routeBusy} onClick={async () => {
                setRouteBusy(true); setRoutes([]);
                try { const a = await previewModelRoute("question"); const b = await previewModelRoute("review"); setRoutes([`Quick tasks → ${a.model} (${a.sizeGb.toFixed(1)} GB)`, `Deep reviews → ${b.model} (${b.sizeGb.toFixed(1)} GB)`]); }
                catch (e) { setNotice(errorMessage(e)); } finally { setRouteBusy(false); }
              }}>{routeBusy ? "Checking…" : "Preview saved routing settings"}</button>
              {routes.map(text => <p className="route-result" key={text}>{text}</p>)}
            </div>
            {status?.connected && embeddingModels.length === 0 && <div className="model-warning"><span>Embedding models are optional and reserved for future semantic search. Current search and the advisor do not require one.</span><button className="secondary-button" onClick={installRecommendedEmbedding} disabled={modelBusy}>{modelBusy ? <LoaderCircle className="spin" size={14} /> : null} Install nomic-embed-text</button></div>}
            {draft.embeddingModel && !/embed|bge|nomic/i.test(draft.embeddingModel) && <div className="model-warning">The saved embedding model <code>{draft.embeddingModel}</code> looks like a chat model. This optional setting is reserved for future semantic search.</div>}
          </div>
        ) : draft.aiProvider === "local-openai" ? <LocalModelPanel settings={draft} onChange={patch} onStatus={value=>{if(settings.aiProvider==="local-openai"&&settings.localApiBaseUrl===draft.localApiBaseUrl)onStatus(value);}} /> : (
          <div className="provider-config">
            <div className="cloud-warning"><Cloud size={19} /><div><strong>Your API · your privacy decision</strong><p>{API_PRIVACY_NOTICE}</p><label className="api-consent"><input type="checkbox" checked={draft.cloudRiskAccepted} onChange={e=>patch({cloudRiskAccepted:e.target.checked})} /> I have read this notice, accept these risks, and am authorised to share the material with this provider.</label></div></div>
            <div className="two-fields">
              <label className="field-label">Model name<input value={draft.cloudModel ?? ""} onChange={(event) => patch({ cloudModel: event.target.value || null })} placeholder={modelPlaceholder(draft.aiProvider)} /></label>
              {draft.aiProvider === "openai-compatible" && <label className="field-label">API base URL<input value={draft.cloudApiBaseUrl ?? ""} onChange={(event) => patch({ cloudApiBaseUrl: event.target.value || null,cloudRiskAccepted:false })} placeholder="https://your-provider.example/v1" /></label>}
            </div>
            <div className="key-panel">
              <div className="key-heading"><KeyRound size={17} /><div><strong>API key</strong><small>{keyStatus?.configured ? "Stored securely in macOS Keychain" : "No key stored for this provider"}</small></div><span className={keyStatus?.configured ? "key-status configured" : "key-status"}>{keyStatus?.configured ? "Configured" : "Not configured"}</span></div>
              <div className="key-input-row"><input type="password" autoComplete="new-password" value={apiKey} onChange={(event) => setApiKey(event.target.value)} placeholder={keyStatus?.configured ? "Enter a replacement key" : "Paste API key"} /><button className="secondary-button" onClick={saveApiKey} disabled={keyBusy || apiKey.trim().length < 8}>{keyBusy ? <LoaderCircle className="spin" size={15} /> : <KeyRound size={15} />} Save to Keychain</button>{keyStatus?.configured && <button className="icon-button danger" aria-label="Remove API key" title="Remove API key" onClick={deleteApiKey} disabled={keyBusy}><Trash2 size={16} /></button>}</div>
              <p className="key-note">The key is passed directly to the native Keychain service and is never saved in GrantOrbit's database or logs.</p>
            </div>
          </div>
        )}
      </SettingsSection>

      <SettingsSection icon={HardDrive} title="Local storage" subtitle="All paths remain on this computer">
        <div className="path-list">
          <Path icon={HardDrive} label="Document workspace" value={draft.storagePath} editable onChange={(storagePath) => patch({ storagePath })} />
          <Path icon={Database} label="SQLite database" value={draft.databasePath} />
          <Path icon={Database} label="Vector database" value={draft.vectorDatabasePath} />
        </div>
      </SettingsSection>

      <SettingsSection icon={ShieldCheck} title="Privacy status" subtitle={isLocalProvider(draft.aiProvider) ? "Local model processing selected" : "Cloud provider explicitly selected"} extraClass="privacy-section">
        <PrivacyCheck title="No telemetry or analytics" text="GrantOrbit does not transmit usage information." />
        <PrivacyCheck title="Keys stay in Keychain" text="Cloud credentials are never stored alongside documents or settings." />
        <PrivacyCheck title="No automatic cloud fallback" text="GrantOrbit uses only the provider you explicitly select." />
      </SettingsSection>

      {notice && <div className="save-notice">{notice}</div>}
    </main>
  );
}

function SettingsSection({ icon: Icon, title, subtitle, children, extraClass = "" }: { icon: typeof Database; title: string; subtitle: string; children: React.ReactNode; extraClass?: string }) {
  return <section className={`settings-section ${extraClass}`}><div className="settings-heading"><div className="setting-icon"><Icon size={19} /></div><div><h2>{title}</h2><p>{subtitle}</p></div></div><div className="settings-body">{children}</div></section>;
}

function ModelField({ label, value, models, onChange, placeholder }: { label: string; value: string; models: OllamaModel[]; onChange: (value: string) => void; placeholder: string }) {
  return <label className="field-label">{label}{models.length ? <select value={value} onChange={(event) => onChange(event.target.value)}><option value="">Choose an installed model</option>{value && !models.some((model) => model.name === value) && <option value={value}>{value} (not detected)</option>}{models.map((model) => <option key={model.name} value={model.name}>{model.name}</option>)}</select> : <input value={value} onChange={(event) => onChange(event.target.value)} placeholder={placeholder} />}</label>;
}

function ThemeOption({ value, selected, icon: Icon, title, note, onSelect }: { value: ThemePreference; selected: ThemePreference; icon: typeof Sun; title: string; note: string; onSelect: (value: ThemePreference) => void }) {
  return <button type="button" role="radio" aria-checked={selected === value} className={`theme-option ${selected === value ? "selected" : ""}`} onClick={() => onSelect(value)}><span className={`theme-swatch theme-swatch--${value}`}><Icon size={18} /></span><span><strong>{title}</strong><small>{note}</small></span>{selected === value && <Check className="theme-check" size={15} />}</button>;
}

function Path({ icon: Icon, label, value, editable, onChange }: { icon: typeof Database; label: string; value: string; editable?: boolean; onChange?: (value: string) => void }) {
  return <label className="path-row"><Icon size={17} /><span>{label}</span>{editable ? <input value={value} onChange={(event) => onChange?.(event.target.value)} /> : <code>{value}</code>}</label>;
}

function PrivacyCheck({ title, text }: { title: string; text: string }) {
  return <div className="privacy-check"><Check size={17} /><div><strong>{title}</strong><p>{text}</p></div></div>;
}

function modelPlaceholder(provider: AiProvider) {
  return ({ ollama: "", "local-openai": "", openai: "e.g. gpt-5", anthropic: "e.g. claude-sonnet", google: "e.g. gemini-pro", "openai-compatible": "Provider model identifier" })[provider];
}
