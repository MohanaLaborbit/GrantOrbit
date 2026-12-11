import {LocalModelPanel} from "../settings/LocalModelPanel";
import {providerLabel} from "../../lib/aiProvider";
import { useEffect, useMemo, useState } from "react";
import { ArrowLeft, ArrowRight, Check, CheckCircle2, Cpu, Database, FolderOpen, HardDrive, LoaderCircle, ShieldCheck, Sparkles, WifiOff } from "lucide-react";
import { Brand } from "../../components/Brand";
import { checkOllama, errorMessage, listOllamaModels, saveSettings, startOllama } from "../../lib/native";
import type { AppSettings, OllamaModel, OllamaStatus } from "../../lib/types";

const steps = ["Welcome", "Local AI", "Chat model", "Embeddings", "Storage", "Finish"];

export function SetupWizard({ initialSettings, onComplete }: { initialSettings: AppSettings; onComplete: (settings: AppSettings) => void }) {
  const [step, setStep] = useState(0);
  const [settings, setSettings] = useState(initialSettings);
  const [status, setStatus] = useState<OllamaStatus | null>(null);
  const [models, setModels] = useState<OllamaModel[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const chatModels = useMemo(() => models.filter((model) => model.local && model.capabilities.includes("completion") && !/guard|rerank/i.test(model.name)), [models]);
  const embeddingModels = useMemo(() => models.filter((model) => model.capabilities.includes("embedding") || /embed|bge|nomic/i.test(model.name)), [models]);

  async function detect() {
    setBusy(true); setError(null);
    try {
      const nextStatus = await checkOllama(settings.ollamaEndpoint);
      setStatus(nextStatus);
      if (nextStatus.connected) setModels(await listOllamaModels(settings.ollamaEndpoint));
    } catch (cause) { setError(errorMessage(cause)); }
    finally { setBusy(false); }
  }

  async function startLocalAI() {
    setBusy(true); setError(null);
    try {
      await startOllama();
      for (let attempt = 0; attempt < 12; attempt += 1) {
        await new Promise((resolve) => window.setTimeout(resolve, 500));
        const nextStatus = await checkOllama(settings.ollamaEndpoint);
        setStatus(nextStatus);
        if (nextStatus.connected) { setModels(await listOllamaModels(settings.ollamaEndpoint)); return; }
      }
      setError("Ollama opened but is still starting. Wait a moment, then check again.");
    } catch (cause) { setError(errorMessage(cause)); }
    finally { setBusy(false); }
  }

  useEffect(() => { if (step === 1 && settings.aiProvider === "ollama" && !status) void detect(); }, [step,settings.aiProvider]);

  async function finish() {
    setBusy(true); setError(null);
    try {
      const saved = await saveSettings({ ...settings, setupComplete: true, privacyMode: true });
      onComplete(saved);
    } catch (cause) { setError(errorMessage(cause)); setBusy(false); }
  }

  const canContinue = (step <= 3 || (step === 4 && settings.storagePath.trim().length > 1)) && !(step === 1 && settings.aiProvider === "local-openai" && (!settings.localModel?.trim() || !settings.localModelConfirmed));

  return (
    <main className="setup-shell">
      <header className="setup-header"><Brand /><div className="setup-privacy"><ShieldCheck size={15} /> Private by design · No account required</div></header>
      <div className="setup-layout">
        <aside className="setup-steps">
          <div><div className="eyebrow">Initial setup</div><h2>Make GrantOrbit yours</h2><p>Six small steps. Everything stays on this computer.</p></div>
          <ol>{steps.map((label, index) => <li key={label} className={index === step ? "current" : index < step ? "done" : ""}><span>{index < step ? <Check size={14} /> : index + 1}</span>{label}</li>)}</ol>
          <div className="privacy-note"><ShieldCheck size={19} /><div><strong>Ollama by default</strong><small>Your own API is optional. GrantOrbit never switches providers automatically.</small></div></div>
        </aside>
        <section className="setup-content">
          <div className="setup-panel">
            {step === 0 && <Welcome />}
            {step === 1 && <><label className="field-label">Local model provider<select value={settings.aiProvider} onChange={e=>{setStatus(null);setSettings({...settings,aiProvider:e.target.value as "ollama"|"local-openai",privacyMode:true});}}><option value="ollama">Ollama</option><option value="local-openai">Other local server · LM Studio / llama.cpp / Jan</option></select></label>{settings.aiProvider==="local-openai"?<LocalModelPanel settings={settings} onChange={values=>setSettings({...settings,...values})} onStatus={setStatus}/>:<OllamaStep settings={settings} setSettings={setSettings} status={status} busy={busy} detect={detect} start={startLocalAI} />}</>}
            {step === 2 && (settings.aiProvider === "local-openai" ? <div className="setup-step"><h1>Your local model</h1><p className="step-lead">{settings.localModel || "Return to Local AI to choose your model."}</p><p>The local server loads this model. You can change it later in Settings.</p></div> : <ModelStep type="chat" models={chatModels} selected={settings.chatModel} onSelect={(chatModel) => setSettings({ ...settings, chatModel })} offline={!status?.connected} />)}
            {step === 3 && (settings.aiProvider === "local-openai" ? <div className="setup-step"><h1>Embeddings are optional</h1><p className="step-lead">Current keyword search and the Copilots do not require an embedding model. Continue to storage.</p></div> : <ModelStep type="embedding" models={embeddingModels} selected={settings.embeddingModel} onSelect={(embeddingModel) => setSettings({ ...settings, embeddingModel })} offline={!status?.connected} />)}
            {step === 4 && <StorageStep settings={settings} setSettings={setSettings} />}
            {step === 5 && <Finish settings={settings} connected={Boolean(status?.connected)} />}
            {error && <div className="inline-error">{error}</div>}
            <footer className="setup-actions">
              <button className="secondary-button" disabled={step === 0 || busy} onClick={() => setStep((value) => value - 1)}><ArrowLeft size={17} /> Back</button>
              {step < 5 ? <button className="primary-button" disabled={!canContinue || busy} onClick={() => setStep((value) => value + 1)}>Continue <ArrowRight size={17} /></button> : <button className="primary-button" disabled={busy} onClick={finish}>{busy ? <LoaderCircle className="spin" size={17} /> : <Check size={17} />} Open GrantOrbit</button>}
            </footer>
          </div>
        </section>
      </div>
    </main>
  );
}

function Welcome() {
  return <div className="setup-step welcome-step"><div className="step-icon"><Sparkles size={25} /></div><div className="eyebrow">Welcome to GrantOrbit</div><h1>Your private AI grant advisor.</h1><p className="step-lead">Bring funding knowledge, proposal work, and evidence-led review together. Choose Ollama or another local model server for processing on your Mac.</p><div className="promise-grid"><Benefit icon={HardDrive} title="Stored locally" text="Files, settings, and saved analyses stay on this device." /><Benefit icon={Cpu} title="Powered by Ollama" text="Automatically match local language models to your task." /><Benefit icon={ShieldCheck} title="Your API is optional" text="Configure your own API in Settings and explicitly approve sending excerpts." /></div></div>;
}

function Benefit({ icon: Icon, title, text }: { icon: typeof Cpu; title: string; text: string }) {
  return <div className="promise"><Icon size={20} /><strong>{title}</strong><p>{text}</p></div>;
}

function OllamaStep({ settings, setSettings, status, busy, detect, start }: { settings: AppSettings; setSettings: (value: AppSettings) => void; status: OllamaStatus | null; busy: boolean; detect: () => void; start: () => void }) {
  return <div className="setup-step"><div className="step-icon"><Cpu size={25} /></div><div className="eyebrow">Step 1 of 5</div><h1>Connect your local AI</h1><p className="step-lead">Connect Ollama on this computer, or select another local server above.</p><label className="field-label">Ollama address<input value={settings.ollamaEndpoint} onChange={(event) => setSettings({ ...settings, ollamaEndpoint: event.target.value })} spellCheck={false} /></label><div className={`connection-result ${status?.connected ? "connected" : "offline"}`}>{status?.connected ? <CheckCircle2 size={22} /> : <WifiOff size={22} />}<div><strong>{status?.connected ? "Ollama connected" : "Ollama is not running"}</strong><p>{status?.message ?? "Checking the standard local address…"}</p></div><div className="connection-actions"><button className="secondary-button" onClick={status?.connected ? detect : start} disabled={busy}>{busy ? <LoaderCircle className="spin" size={16} /> : <Cpu size={16} />} {status?.connected ? "Test again" : "Start Ollama"}</button>{!status?.connected && <button className="text-button" onClick={detect} disabled={busy}>Check again</button>}</div></div>{!status?.connected && <p className="hint">If Ollama is installed, try Start Ollama. You can also continue without AI and connect it later in Settings.</p>}</div>;
}

function ModelStep({ type, models, selected, onSelect, offline }: { type: "chat" | "embedding"; models: OllamaModel[]; selected: string | null; onSelect: (name: string) => void; offline: boolean }) {
  const isChat = type === "chat";
  return <div className="setup-step"><div className="step-icon">{isChat ? <Sparkles size={25} /> : <Database size={25} />}</div><div className="eyebrow">Step {isChat ? "2" : "3"} of 5</div><h1>{isChat ? "Your preferred model — optional" : "Embeddings — optional"}</h1><p className="step-lead">{isChat ? "Automatic selection is on by default. Save a preferred model here if you later switch to manual mode in Settings, or simply continue." : "This setting is reserved for future semantic search. Current keyword search and the advisor work without an embedding model. You can skip this step."}</p>{models.length ? <div className="model-list">{models.map((model) => <button key={model.name} className={selected === model.name ? "selected" : ""} onClick={() => onSelect(model.name)}><span className="radio"><i /></span><div><strong>{model.name}</strong><small>{model.family ?? "Local Ollama model"} · {formatBytes(model.size)}</small></div>{selected === model.name && <Check size={17} />}</button>)}</div> : <div className="manual-model"><p>{offline ? "Ollama is offline, so its model list is unavailable." : "No matching models were found."}</p><label className="field-label">Model name<input value={selected ?? ""} onChange={(event) => onSelect(event.target.value)} placeholder={isChat ? "e.g. llama3.2:latest" : "e.g. nomic-embed-text:latest"} /></label></div>}<p className="hint">The model is not downloaded automatically. GrantOrbit uses only models already managed by Ollama.</p></div>;
}

function StorageStep({ settings, setSettings }: { settings: AppSettings; setSettings: (value: AppSettings) => void }) {
  return <div className="setup-step"><div className="step-icon"><FolderOpen size={25} /></div><div className="eyebrow">Step 4 of 5</div><h1>Choose local storage</h1><p className="step-lead">Grant documents and proposal workspaces will be organised beneath this folder.</p><label className="field-label">Workspace folder<input value={settings.storagePath} onChange={(event) => setSettings({ ...settings, storagePath: event.target.value })} spellCheck={false} /></label><div className="folder-preview"><FolderOpen size={18} /><div><strong>GrantOrbit will create</strong><code>grants/ · projects/ · exports/ · backups/ · temp/</code></div></div><p className="hint">The database stays in the app-data folder. Choose a lasting location. Use Settings → Backup &amp; restore to save a complete snapshot to a separate destination; backups are manual.</p></div>;
}

function Finish({ settings, connected }: { settings: AppSettings; connected: boolean }) {
  return <div className="setup-step finish-step"><div className="success-orbit"><Check size={29} /></div><div className="eyebrow">Setup complete</div><h1>GrantOrbit is ready.</h1><p className="step-lead">Your private workspace will open with the following local configuration.</p><div className="summary-list"><Summary label="Local AI" value={connected ? `${providerLabel(settings.aiProvider)} connected` : "Configure later"} /><Summary label="Chat model" value={(settings.aiProvider==="local-openai"?settings.localModel:settings.chatModel) ?? "Not selected"} /><Summary label="Embedding model" value={settings.embeddingModel ?? "Not selected"} /><Summary label="Workspace" value={settings.storagePath} /></div><div className="human-note"><ShieldCheck size={19} /><p><strong>You remain in control.</strong> GrantOrbit supports professional review; it never makes autonomous funding decisions.</p></div></div>;
}

function Summary({ label, value }: { label: string; value: string }) { return <div><span>{label}</span><strong>{value}</strong></div>; }
function formatBytes(bytes: number) { if (!bytes) return "size unavailable"; return `${(bytes / 1_073_741_824).toFixed(1)} GB`; }
