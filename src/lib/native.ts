import { Channel, invoke } from "@tauri-apps/api/core";
import type { AiProvider, ApiKeyStatus, AppSettings, DocumentSummary, GrantInput, GrantSummary, OllamaModel, OllamaStatus, ProjectInput, ProjectSummary, WorkspaceStats } from "./types";

const isTauri = () => "__TAURI_INTERNALS__" in window;
const previewFiles = new Map<string,Uint8Array>();
const previewDrafts = new Map<string,import("./types").EditorDraft>();

export async function readDocumentFile(id:string):Promise<Uint8Array>{
  if(!isTauri()){const bytes=previewFiles.get(id);if(!bytes)throw new Error("This preview file is no longer available. Import it again.");return bytes;}
  return new Uint8Array(await invoke<number[]>("read_document_file",{id}));
}
export async function getEditorDraft(id:string):Promise<import("./types").EditorDraft|null>{
  return isTauri()?invoke("get_editor_draft",{id}):previewDrafts.get(id)??null;
}
export async function saveEditorDraft(id:string,kind:"word"|"sheet",expectedRevision:number,content:unknown,text:string,bytes:Uint8Array):Promise<import("./types").EditorDraft>{
  const input={documentId:id,kind,expectedRevision,contentJson:JSON.stringify(content),text,bytes:Array.from(bytes)};
  if(isTauri())return invoke("save_editor_draft",{input});
  const draft={documentId:id,kind,revision:expectedRevision+1,contentJson:input.contentJson};previewFiles.set(id,bytes);previewDrafts.set(id,draft);return draft;
}
export async function exportOfficeFile(name:string,bytes:Uint8Array){
  if(isTauri())return invoke<string>("export_office_file",{name,bytes:Array.from(bytes)});
  const blob=new Blob([bytes.slice().buffer as ArrayBuffer]);const url=URL.createObjectURL(blob);const a=document.createElement("a");a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),3000);return "your Downloads folder";
}

const previewSettings: AppSettings = {
  setupComplete: false,
  ollamaEndpoint: "http://localhost:11434",
  chatModel: null,
  embeddingModel: null,
  storagePath: "/Users/you/Library/Application Support/GrantOrbit/workspace",
  databasePath: "/Users/you/Library/Application Support/GrantOrbit/grantorbit.db",
  vectorDatabasePath: "/Users/you/Library/Application Support/GrantOrbit/vectors",
  privacyMode: true,
  theme: "system",
  aiProvider: "ollama",
  cloudModel: null,
  cloudApiBaseUrl: null,
  localApiBaseUrl: "http://127.0.0.1:1234/v1",
  localModel: null,
  localModelConfirmed: false,
  modelSelection: "automatic",
  modelBudgetGb: 12,
  cloudRiskAccepted: false,
};

export const desktopAvailable = isTauri;

export interface LocalServerModels { connected: boolean; endpoint: string; message: string; models: string[] }
export async function listLocalServerModels(endpoint: string): Promise<LocalServerModels> {
  if (!isTauri()) throw new Error("Open the desktop app to connect to a local model server.");
  return invoke("local_server_models", {endpoint});
}
export async function testLocalServerModel(endpoint: string, model: string, confirmed: boolean): Promise<string> {
  if (!isTauri()) throw new Error("Open the desktop app to test a local model.");
  return invoke("local_server_test", {endpoint, model, confirmed});
}
export async function localServerKeyStatus(endpoint: string): Promise<boolean> {
  if (!isTauri()) return false;
  return invoke("local_server_key_status", {endpoint});
}
export async function saveLocalServerKey(endpoint: string, key: string): Promise<void> {
  if (!isTauri()) throw new Error("Local server tokens can only be saved in the desktop app's Keychain.");
  return invoke("store_local_server_key", {endpoint, key});
}
export async function removeLocalServerKey(endpoint: string): Promise<void> {
  if (!isTauri()) throw new Error("Open the desktop app to manage local server tokens.");
  return invoke("remove_local_server_key", {endpoint});
}

export interface BackupPreview {
  path: string; createdAt: string; appVersion: string; token: string; fileCount: number; totalBytes: number;
  counts: { projects: number; grants: number; documents: number; versions: number; analyses: number; fundingCalls: number };
}
export interface BackupRestoreResult { recoveryBackupPath: string; workspacePath: string }
function requireDesktopBackup() { if (!isTauri()) throw new Error("Backup and restore are available in the GrantOrbit desktop app."); }
export async function chooseBackupFolder(): Promise<string | null> { requireDesktopBackup(); return invoke("choose_backup_folder"); }
export async function createBackup(destination: string, kind: "local" | "cloud" | "network"): Promise<BackupPreview> { requireDesktopBackup(); return invoke("create_backup", { destination, kind }); }
export async function inspectBackup(path: string): Promise<BackupPreview> { requireDesktopBackup(); return invoke("inspect_backup", { path }); }
export async function restoreBackup(path: string, token: string): Promise<BackupRestoreResult> { requireDesktopBackup(); return invoke("restore_backup", { path, token, confirmed: true }); }

export async function exportSavedAnalysis(ownerType: string, ownerId: string, id: string) {
  if (!isTauri()) throw new Error("Open the desktop app to export a saved analysis.");
  return invoke<string>("export_analysis", { ownerType, ownerId, id });
}

export async function previewModelRoute(task: import("./types").AdvisorTask) {
  if (!isTauri()) throw new Error("Open the desktop app to detect installed Ollama models.");
  return invoke<import("./types").ModelRoute>("preview_model_route", { task });
}
export async function listAnalyses(ownerType: string, ownerId: string) {
  if (!isTauri()) return [];
  return invoke<import("./types").Analysis[]>("list_analyses", { ownerType, ownerId });
}
export async function runAdvisor(ownerType: string, ownerId: string, task: string, question: string, cloudConfirmed = false, approvedProvider="ollama",approvedApiBaseUrl:string|null=null) {
  if (!isTauri()) throw new Error("AI analysis is available in the desktop app with Ollama running.");
  return invoke<import("./types").Analysis>("run_advisor", { ownerType, ownerId, task, question, cloudConfirmed,approvedProvider,approvedApiBaseUrl });
}
export async function searchWorkspace(query: string) {
  if (!isTauri()) return [];
  return invoke<import("./types").SearchResult[]>("search_workspace", { query });
}
export async function documentVersions(id: string) {
  if (!isTauri()) return [];
  return invoke<import("./types").DocumentVersion[]>("document_versions", { id });
}
export async function setProjectStatus(id: string, status: string) {
  if (!isTauri()) { const item = previewProjects.find(p => p.id === id); if (item) item.status = status; return; }
  return invoke<void>("set_project_status", { id, status });
}

export async function getUserProfile():Promise<import("./types").UserProfile>{
 if(isTauri())return invoke("get_user_profile");
 try{return {...{name:"",position:"",organization:""},...JSON.parse(localStorage.getItem("grantorbit-user-profile")??"{}")};}catch{return {name:"",position:"",organization:""};}
}
export async function saveUserProfile(profile:import("./types").UserProfile):Promise<import("./types").UserProfile>{
 if(isTauri())return invoke("save_user_profile",{profile});
 const value={name:profile.name.trim(),position:profile.position.trim(),organization:profile.organization.trim()};localStorage.setItem("grantorbit-user-profile",JSON.stringify(value));return value;
}

export async function getSettings(): Promise<AppSettings> {
  if (!isTauri()) return previewSettings;
  return invoke<AppSettings>("get_settings");
}

export async function saveSettings(settings: AppSettings): Promise<AppSettings> {
  if (!isTauri()) return settings;
  return invoke<AppSettings>("save_settings", { settings });
}

export async function checkOllama(endpoint: string): Promise<OllamaStatus> {
  if (!isTauri()) {
    return {
      connected: false,
      endpoint,
      version: null,
      message: "Desktop preview mode — run GrantOrbit through Tauri to detect Ollama.",
    };
  }
  return invoke<OllamaStatus>("check_ollama", { endpoint });
}

export async function listOllamaModels(endpoint: string): Promise<OllamaModel[]> {
  if (!isTauri()) return [];
  return invoke<OllamaModel[]>("list_ollama_models", { endpoint });
}

export async function startOllama(): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("start_ollama");
}

export interface ModelPullProgress {
  status: string;
  completed?: number | null;
  total?: number | null;
}

export async function installOllamaModel(endpoint: string, model: string, onProgress?: (progress: ModelPullProgress) => void): Promise<void> {
  if (!isTauri()) throw new Error("Open the GrantOrbit desktop app to install a local model.");
  const progress = new Channel<ModelPullProgress>(onProgress);
  return invoke<void>("pull_ollama_model", { endpoint, model, progress });
}

export async function getApiKeyStatus(provider: AiProvider): Promise<ApiKeyStatus> {
  if (provider === "ollama") return { provider, configured: false };
  if (!isTauri()) return { provider, configured: false };
  return invoke<ApiKeyStatus>("get_api_key_status", { provider });
}

export async function storeApiKey(provider: AiProvider, apiKey: string, riskAccepted: boolean): Promise<ApiKeyStatus> {
  if (!isTauri()) return { provider, configured: apiKey.trim().length >= 8 };
  return invoke<ApiKeyStatus>("store_api_key", { provider, apiKey, riskAccepted });
}

export async function removeApiKey(provider: AiProvider): Promise<ApiKeyStatus> {
  if (!isTauri()) return { provider, configured: false };
  return invoke<ApiKeyStatus>("remove_api_key", { provider });
}

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) return String(error.message);
  return "Something went wrong. Please try again.";
}

const previewGrants: GrantSummary[] = [];
const previewProjects: ProjectSummary[] = [];
const previewDocuments: Record<string, DocumentSummary[]> = {};

export async function getWorkspaceStats(): Promise<WorkspaceStats> {
  if (!isTauri()) return { grantCount: previewGrants.length, projectCount: previewProjects.length, documentCount: Object.values(previewDocuments).flat().length, upcomingDeadlineCount: 0 };
  return invoke<WorkspaceStats>("get_workspace_stats");
}

export async function listGrants(): Promise<GrantSummary[]> {
  if (!isTauri()) return [...previewGrants];
  return invoke<GrantSummary[]>("list_grants");
}

export async function createGrant(input: GrantInput): Promise<GrantSummary> {
  if (!isTauri()) {
    const item: GrantSummary = { ...input, id: crypto.randomUUID(), status: "draft", documentCount: 0, processedCount: 0, updatedAt: new Date().toISOString() };
    previewGrants.unshift(item); return item;
  }
  return invoke<GrantSummary>("create_grant", { input });
}

export async function deleteGrant(id: string): Promise<void> {
  if (!isTauri()) { previewGrants.splice(previewGrants.findIndex((item) => item.id === id), 1); return; }
  return invoke<void>("delete_grant", { id });
}

export async function listProjects(): Promise<ProjectSummary[]> {
  if (!isTauri()) return [...previewProjects];
  return invoke<ProjectSummary[]>("list_projects");
}

export async function createProject(input: ProjectInput): Promise<ProjectSummary> {
  if (!isTauri()) {
    const item: ProjectSummary = { ...input, id: crypto.randomUUID(), status: "active", documentCount: 0, selectedGrantCount: 0, updatedAt: new Date().toISOString() };
    previewProjects.unshift(item); return item;
  }
  return invoke<ProjectSummary>("create_project", { input });
}

export async function deleteProject(id: string): Promise<void> {
  if (!isTauri()) { previewProjects.splice(previewProjects.findIndex((item) => item.id === id), 1); return; }
  return invoke<void>("delete_project", { id });
}

export async function getSelectedGrants(projectId: string): Promise<string[]> {
  if (!isTauri()) return JSON.parse(localStorage.getItem(`grantorbit-links-${projectId}`) ?? "[]");
  return invoke<string[]>("get_selected_grants", { projectId });
}

export async function setSelectedGrants(projectId: string, grantIds: string[]): Promise<void> {
  if (!isTauri()) { localStorage.setItem(`grantorbit-links-${projectId}`, JSON.stringify(grantIds)); const project = previewProjects.find((item) => item.id === projectId); if (project) project.selectedGrantCount = grantIds.length; return; }
  return invoke<void>("set_selected_grants", { projectId, grantIds });
}

export async function getProjectFundingCalls(projectId:string):Promise<string[]>{
  if(!isTauri())return [];
  return invoke("get_project_funding_calls",{projectId});
}
export async function setProjectFundingCalls(projectId:string,ids:string[]):Promise<void>{
  if(!isTauri())throw new Error("Open the desktop app to link funding calls to this project.");
  return invoke("set_project_funding_calls",{projectId,ids});
}

export async function listDocuments(ownerType: "grant" | "project", ownerId: string): Promise<DocumentSummary[]> {
  if (!isTauri()) return [...(previewDocuments[`${ownerType}:${ownerId}`] ?? [])];
  return invoke<DocumentSummary[]>("list_documents", { ownerType, ownerId });
}

export async function importLocalFile(ownerType: "grant" | "project", ownerId: string, category: string, file: File): Promise<DocumentSummary> {
  if (file.size > 30 * 1024 * 1024) throw new Error("Import files up to 30 MB at a time.");
  const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
  let preparedText:string|null=null;
  try { preparedText=await (await import("./officeImport")).prepareOfficeText(file); } catch { /* Keep the original even when encrypted/scanned/malformed; the editor explains the conversion error. */ }
  if (!isTauri()) {
    const key = `${ownerType}:${ownerId}`;
    const existing = (previewDocuments[key] ?? []).find((item) => item.title === file.name);
    const item: DocumentSummary = { id: existing?.id ?? crypto.randomUUID(), title: file.name, documentType: file.name.split(".").pop() ?? "file", sourceKind: "file", category, isActive: true, versionNumber: (existing?.versionNumber ?? 0) + 1, originalFileName: file.name, byteSize: file.size, extractionStatus: /\.(txt|md|csv|html?|json|xml)$/i.test(file.name) ? "ready" : "pending", indexingStatus: /\.(txt|md|csv|html?|json|xml)$/i.test(file.name) ? "indexed" : "not_indexed", chunkCount: 1, createdAt: new Date().toISOString() };
    previewDocuments[key] = [item, ...(previewDocuments[key] ?? []).filter((value) => value.id !== item.id)];
    previewFiles.set(item.id,new Uint8Array(bytes));
    if(preparedText)item.extractionStatus="ready";
    if (ownerType === "grant") { const grant = previewGrants.find((value) => value.id === ownerId); if (grant) { grant.documentCount = previewDocuments[key].length; grant.processedCount = previewDocuments[key].filter((value) => value.extractionStatus === "ready").length; } }
    else { const project = previewProjects.find((value) => value.id === ownerId); if (project) project.documentCount = previewDocuments[key].length; }
    return item;
  }
  return invoke<DocumentSummary>("import_document", { upload: { ownerType, ownerId, category, name: file.name, mediaType: file.type || null, bytes, preparedText } });
}

export async function addPastedText(ownerType: "grant" | "project", ownerId: string, category: string, title: string, content: string): Promise<DocumentSummary> {
  if (!isTauri()) {
    const blob = new File([content], `${title}.txt`, { type: "text/plain" });
    return importLocalFile(ownerType, ownerId, category, blob);
  }
  return invoke<DocumentSummary>("add_pasted_text", { input: { ownerType, ownerId, category, title, content } });
}

export async function deleteDocument(id: string): Promise<void> {
  if (!isTauri()) { Object.keys(previewDocuments).forEach((key) => { previewDocuments[key] = previewDocuments[key].filter((item) => item.id !== id); }); return; }
  return invoke<void>("delete_document", { id });
}

export async function toggleDocument(id: string, active: boolean): Promise<void> {
  if (!isTauri()) { Object.values(previewDocuments).flat().forEach((item) => { if (item.id === id) item.isActive = active; }); return; }
  return invoke<void>("toggle_document", { id, active });
}

export async function openDocument(id: string): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("open_document", { id });
}
