export interface UserProfile {name:string;position:string;organization:string}
export type View = "funding" | "overview" | "grants" | "projects" | "reviews" | "deadlines" | "settings" | "help";
export type ThemePreference = "light" | "dark" | "system";
export type AiProvider = "ollama" | "local-openai" | "openai" | "anthropic" | "google" | "openai-compatible";

export interface AppSettings {
  setupComplete: boolean;
  ollamaEndpoint: string;
  chatModel: string | null;
  embeddingModel: string | null;
  storagePath: string;
  databasePath: string;
  vectorDatabasePath: string;
  privacyMode: boolean;
  theme: ThemePreference;
  aiProvider: AiProvider;
  cloudModel: string | null;
  cloudApiBaseUrl: string | null;
  localApiBaseUrl: string;
  localModel: string | null;
  localModelConfirmed: boolean;
  modelSelection: "automatic" | "manual";
  modelBudgetGb: number;
  cloudRiskAccepted: boolean;
}

export interface EditorDraft { documentId:string; kind:"word"|"sheet"; revision:number; contentJson:string }

export interface ApiKeyStatus {
  provider: AiProvider;
  configured: boolean;
}

export interface OllamaStatus {
  connected: boolean;
  endpoint: string;
  version: string | null;
  message: string;
}

export interface OllamaModel {
  name: string;
  size: number;
  modifiedAt: string;
  family: string | null;
  capabilities: string[];
  contextLength?: number;
  local: boolean;
}

export type AdvisorTask = "question" | "summary" | "review" | "compliance" | "gap";
export interface ModelRoute { model: string; task: AdvisorTask; reason: string; sizeGb: number }
export interface Evidence { documentId: string; title: string; version: number; ordinal: number; kind: string; content: string }
export interface Analysis { id: string; task: AdvisorTask; question: string; answer: string; model: string; routingReason: string; evidence: Evidence[]; createdAt: string }
export interface SearchResult { id: string; title: string; kind: string; ownerId: string; ownerType: "grant" | "project"; excerpt: string }
export interface DocumentVersion { id: string; version: number; createdAt: string; text: string; byteSize: number }

export interface CommandError {
  code?: string;
  message: string;
}

export interface GrantInput {
  name: string;
  description?: string;
  funder?: string;
  programme?: string;
  callIdentifier?: string;
  deadline?: string;
}

export interface GrantSummary extends GrantInput {
  id: string;
  status: string;
  documentCount: number;
  processedCount: number;
  updatedAt: string;
}

export interface ProjectInput {
  applicantName: string;
  title: string;
  acronym?: string;
  fundingScheme?: string;
  grantCall?: string;
  deadline?: string;
  internalDeadline?: string;
  reviewer?: string;
  notes?: string;
}

export interface ProjectSummary extends ProjectInput {
  id: string;
  status: string;
  documentCount: number;
  selectedGrantCount: number;
  updatedAt: string;
}

export interface DocumentSummary {
  id: string;
  title: string;
  documentType: string;
  sourceKind: string;
  category?: string;
  isActive: boolean;
  versionNumber: number;
  originalFileName?: string;
  byteSize: number;
  extractionStatus: "pending" | "processing" | "ready" | "error";
  indexingStatus: string;
  chunkCount: number;
  errorMessage?: string;
  createdAt: string;
}

export interface WorkspaceStats {
  grantCount: number;
  projectCount: number;
  documentCount: number;
  upcomingDeadlineCount: number;
}
