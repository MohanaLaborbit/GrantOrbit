import { useEffect, useRef, useState } from "react";
import { Cpu, LoaderCircle, RefreshCw } from "lucide-react";
import type { AppSettings, OllamaStatus } from "../../lib/types";
import { localServerPresets } from "../../lib/aiProvider";
import { errorMessage, listLocalServerModels, localServerKeyStatus, removeLocalServerKey, saveLocalServerKey, testLocalServerModel } from "../../lib/native";

export function LocalModelPanel({settings,onChange,onStatus}: {settings:AppSettings;onChange:(values:Partial<AppSettings>)=>void;onStatus:(status:OllamaStatus)=>void}) {
  const [models,setModels]=useState<string[]>([]);
  const [busy,setBusy]=useState(false);
  const [notice,setNotice]=useState("");
  const [key,setKey]=useState("");
  const [hasKey,setHasKey]=useState(false);
  const generation=useRef(0);
  useEffect(()=>{
    const request=++generation.current;
    setModels([]);setNotice("");setKey("");setHasKey(false);
    localServerKeyStatus(settings.localApiBaseUrl).then(value=>{if(request===generation.current)setHasKey(value);}).catch(()=>{});
    return ()=>{++generation.current;};
  },[settings.localApiBaseUrl]);
  async function perform(action:"models"|"test"|"save-key"|"remove-key") {
    const request=generation.current;
    setBusy(true);setNotice("");
    try {
      if(action==="models") {
        const result=await listLocalServerModels(settings.localApiBaseUrl);
        if(request!==generation.current)return;
        setModels(result.models);setNotice(result.message);
        onStatus({connected:true,endpoint:result.endpoint,message:result.message,version:null});
      } else if(action==="test") {
        const answer=await testLocalServerModel(settings.localApiBaseUrl,settings.localModel??"",settings.localModelConfirmed);
        if(request===generation.current)setNotice(`Model test succeeded (synthetic greeting only): ${answer}`);
      } else if(action==="save-key") {
        await saveLocalServerKey(settings.localApiBaseUrl,key);
        if(request===generation.current){setKey("");setHasKey(true);setNotice("Token saved in Keychain for this exact server address.");}
      } else {
        await removeLocalServerKey(settings.localApiBaseUrl);
        if(request===generation.current){setHasKey(false);setNotice("Local-server token removed.");}
      }
    }catch(e){if(request===generation.current){setNotice(errorMessage(e));if(action==="models")onStatus({connected:false,endpoint:settings.localApiBaseUrl,version:null,message:errorMessage(e)});}}
    finally{setBusy(false);}
  }
  return <div className="local-model-panel">
    <div className="provider-detail"><Cpu size={24}/><div><h3>Your choice of local chat model</h3><p>Load a model in your preferred local server, start its OpenAI-compatible API, then select it here. GGUF/MLX and other model files are loaded by that server; GrantOrbit does not run raw model files itself.</p></div></div>
    <div className="two-fields">
      <label className="field-label">Server preset<select disabled={busy} value={localServerPresets.find(p=>p.endpoint===settings.localApiBaseUrl)?.endpoint??""} onChange={e=>{if(e.target.value)onChange({localApiBaseUrl:e.target.value,localModel:null,localModelConfirmed:false});}}>{localServerPresets.map(p=><option key={p.label} value={p.endpoint}>{p.label}</option>)}</select></label>
      <label className="field-label">Local API base address<input disabled={busy} value={settings.localApiBaseUrl} onChange={e=>onChange({localApiBaseUrl:e.target.value,localModelConfirmed:false})} spellCheck={false} placeholder="http://127.0.0.1:1234/v1" /></label>
    </div>
    <p className="feature-note">Only localhost / loopback addresses are accepted. For another compatible server such as MLX-LM, vLLM or LocalAI, enter its actual local address and API prefix. Do not enter a cloud or network address.</p>
    <button className="secondary-button" disabled={busy||!settings.localApiBaseUrl.trim()} onClick={()=>void perform("models")}>{busy?<LoaderCircle className="spin" size={15}/>:<RefreshCw size={15}/>} Check server &amp; refresh models</button>
    <label className="field-label local-model-choice">Chat model identifier<input disabled={busy} list="local-server-models" value={settings.localModel??""} maxLength={300} onChange={e=>onChange({localModel:e.target.value||null,localModelConfirmed:false})} placeholder="Choose a listed model or type its exact identifier" /><datalist id="local-server-models">{models.map(id=><option value={id} key={id}/>)}</datalist></label>
    {models.length>0&&<label className="field-label">Models advertised by this server<select value={models.includes(settings.localModel??"")?settings.localModel??"":""} disabled={busy} onChange={e=>onChange({localModel:e.target.value||null,localModelConfirmed:false})}><option value="">Select a chat model…</option>{models.map(id=><option key={id} value={id}>{id}</option>)}</select></label>}
    <p className="feature-note">This is a manual choice. The server controls which models are loaded, memory use and context limits. Use a chat-capable model and enough context for source excerpts; larger reviews may require 16K context or more.</p>
    <label className="api-consent"><input type="checkbox" checked={settings.localModelConfirmed} disabled={busy} onChange={e=>onChange({localModelConfirmed:e.target.checked})}/> I confirm this server uses my locally installed model, with cloud forwarding and server-side tools disabled. A local address alone does not establish where a server runs its models.</label>
    <button className="secondary-button" disabled={busy||!settings.localModel?.trim()||!settings.localModelConfirmed} onClick={()=>void perform("test")}>Test selected model</button>
    <details className="local-model-token"><summary>Optional local-server token {hasKey?"· saved in Keychain":"· not configured"}</summary><p>Only needed if you enabled authentication in the local server. The token stays in Keychain, is scoped to this server address and is excluded from backups.</p><div className="key-input-row"><input type="password" autoComplete="new-password" value={key} disabled={busy} onChange={e=>setKey(e.target.value)} placeholder="Local server token" aria-label="Local server token"/><button className="secondary-button" disabled={busy||!key.trim()} onClick={()=>void perform("save-key")}>Save token to Keychain</button>{hasKey&&<button className="secondary-button" disabled={busy} onClick={()=>void perform("remove-key")}>Remove token</button>}</div></details>
    {notice&&<p className="save-notice" role="status">{notice}</p>}
    <p className="feature-note">Save your settings (or finish setup) to apply this provider and model to every Copilot. Connection/model tests use these draft settings; they do not send your documents.</p>
  </div>;
}
