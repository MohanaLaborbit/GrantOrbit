import {isLocalProvider,providerLabel,selectedModel} from "../lib/aiProvider";
import { useEffect, useState } from "react";
import { CalendarDays, CircleHelp, FileSearch, FolderKanban, LayoutDashboard, LibraryBig, Search, Settings as SettingsIcon, Sparkles } from "lucide-react";
import {emptyUserProfile,profileInitials,profileSubtitle} from "../lib/userProfile";
import { checkOllama,listLocalServerModels,getUserProfile } from "../lib/native";
import type { AppSettings, OllamaStatus, View } from "../lib/types";
import { SettingsPage } from "../features/settings/SettingsPage";
import { GrantLibraryPage, ProjectsPage, ReviewCentrePage } from "../features/workspaces/WorkspacePages";
import { DeadlinesPage, HelpPage, MissionDashboard, SearchDialog } from "../features/workspaces/WorkspaceHub";
import { FundingPage } from "../features/funding/FundingPage";
import { Brand } from "./Brand";
import { PrivacyPill } from "./PrivacyPill";

const navigation: { id: View; label: string; icon: typeof LayoutDashboard }[] = [
  { id: "overview", label: "Overview", icon: LayoutDashboard },
  { id: "funding", label: "Discover Funding", icon: Search },
  { id: "grants", label: "Grant Library", icon: LibraryBig },
  { id: "projects", label: "Proposal Projects", icon: FolderKanban },
  { id: "reviews", label: "Review Centre", icon: FileSearch },
  { id: "deadlines", label: "Deadlines", icon: CalendarDays },
];

export function AppShell({ settings, onSettingsChange }: { settings: AppSettings; onSettingsChange: (value: AppSettings) => void }) {
  const [profile,setProfile]=useState(emptyUserProfile);
  useEffect(()=>{let active=true;getUserProfile().then(p=>{if(active)setProfile(p);}).catch(()=>{});return ()=>{active=false;};},[]);
  const [view, setView] = useState<View>("overview");
  const [ollama, setOllama] = useState<OllamaStatus | null>(null);
  const [searchOpen, setSearchOpen] = useState(false);
  const [target, setTarget] = useState<{ kind: string; id: string; key: number } | null>(null);
  const [dataRevision, setDataRevision] = useState(0);
  const dataChanged = () => setDataRevision(value => value + 1);
  const navigate = (next: View) => { setTarget(null); setView(next); };
  const open = (kind: "grant" | "project", id: string) => { setTarget({ kind, id, key: Date.now() }); setView(kind === "grant" ? "grants" : "projects"); };
  useEffect(() => {
    let live = true;
    const refresh = () => {
      if (!isLocalProvider(settings.aiProvider)) {setOllama(null);return;}
      const request = settings.aiProvider === "ollama" ? checkOllama(settings.ollamaEndpoint) : listLocalServerModels(settings.localApiBaseUrl).then(result=>({...result,version:null}));
      return request.then(status => { if (live) setOllama(status); }).catch(() => { if (live) setOllama(null); });
    };
    void refresh();
    window.addEventListener("focus", refresh);
    return () => { live = false; window.removeEventListener("focus", refresh); };
  }, [settings.aiProvider,settings.ollamaEndpoint,settings.localApiBaseUrl]);
  useEffect(() => {
    const handler = (event: KeyboardEvent) => { if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") { event.preventDefault(); setSearchOpen(value => !value); } };
    window.addEventListener("keydown", handler); return () => window.removeEventListener("keydown", handler);
  }, []);
  return <div className="app-shell">
    <aside className="sidebar"><Brand /><div className="workspace-label"><span className="workspace-monogram">{profileInitials(profile.name)}</span><span className="workspace-person" title={[profile.name,profile.position,profile.organization].filter(Boolean).join(" · ")}>{profile.name||"Personal workspace"}<small>{profileSubtitle(profile)}</small></span><span className="workspace-dot" /></div>
      <nav className="main-nav" aria-label="Main navigation"><div className="nav-label">WORKSPACE</div>{navigation.map(({id,label,icon:Icon}) => <button key={id} aria-current={view===id ? "page" : undefined} className={view===id ? "active" : ""} onClick={() => navigate(id)}><Icon size={18} strokeWidth={1.7}/><span>{label}</span>{id==="reviews"&&<span className="nav-new">AI</span>}</button>)}</nav>
      <div className="sidebar-footer"><div className="sidebar-intelligence"><Sparkles size={19}/><strong>Ideas to impact.</strong><p>Private intelligence for your next great proposal.</p></div>
        <button className={view==="settings"?"active":""} onClick={() => navigate("settings")}><SettingsIcon size={18}/><span>Settings</span></button>
        <button className={view==="help"?"active":""} onClick={() => navigate("help")}><CircleHelp size={18}/><span>Features & help</span></button>
        <div className="local-card"><span className={`status-dot ${ollama?.connected ? "status-dot--online" : ""}`}/><div><strong>{isLocalProvider(settings.aiProvider)?`${providerLabel(settings.aiProvider)} ${ollama?.connected?"connected":"not detected"}`:`${providerLabel(settings.aiProvider)} API selected`}</strong><small>{settings.aiProvider==="ollama"&&settings.modelSelection==="automatic" ? "Automatic model selection" : selectedModel(settings) || "Choose a model in Settings"}</small></div></div>
      </div>
    </aside>
    <section className="app-main"><header className="topbar"><div className="breadcrumb">Workspace <span>/</span> <strong>{navigation.find(n => n.id===view)?.label || (view==="settings" ? "Settings" : "Features & help")}</strong></div><button className="search-box" onClick={() => setSearchOpen(true)}><Search size={16}/><span>Search anything…</span><kbd>⌘ K</kbd></button><PrivacyPill connected={ollama?.connected} localOnly={isLocalProvider(settings.aiProvider)}/><button className="profile-orb profile-shortcut" aria-label={profile.name?`Edit profile for ${profile.name}`:"Edit your profile"} title="Your profile" onClick={()=>navigate("settings")}>{profileInitials(profile.name)}</button></header>
      <div className="page-scroll">
        {view==="overview"&&<MissionDashboard key={dataRevision} settings={settings} connected={Boolean(ollama?.connected)} onNavigate={navigate} onOpen={open}/>}
        {view==="funding"&&<FundingPage settings={settings}/>}
        {view==="grants"&&<GrantLibraryPage key={target?.key ?? "grants"} openId={target?.kind==="grant"?target.id:undefined} onDataChange={dataChanged}/>}
        {view==="projects"&&<ProjectsPage key={target?.key ?? "projects"} openId={target?.kind==="project"?target.id:undefined} onDataChange={dataChanged}/>}
        {view==="reviews"&&<ReviewCentrePage onOpenProjects={() => navigate("projects")}/>}
        {view==="deadlines"&&<DeadlinesPage onOpen={open}/>}
        {view==="help"&&<HelpPage/>}
        {view==="settings"&&<SettingsPage onProfileChange={setProfile} settings={settings} onChange={onSettingsChange} status={ollama} onStatus={setOllama}/>}
      </div>
    </section>
    {searchOpen&&<SearchDialog onClose={() => setSearchOpen(false)} onOpen={open}/>}
  </div>;
}
