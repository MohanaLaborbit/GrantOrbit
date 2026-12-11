import type { AiProvider, AppSettings } from "./types";
export const isLocalProvider = (provider: AiProvider) => provider === "ollama" || provider === "local-openai";
export const providerLabel = (provider: AiProvider) => provider === "local-openai" ? "Local model server" : provider === "ollama" ? "Ollama" : provider;
export const selectedModel = (settings: AppSettings) => settings.aiProvider === "local-openai" ? settings.localModel : settings.aiProvider === "ollama" ? settings.chatModel : settings.cloudModel;
export const localServerPresets = [
  {label:"LM Studio",endpoint:"http://127.0.0.1:1234/v1"},
  {label:"llama.cpp / llamafile",endpoint:"http://127.0.0.1:8080/v1"},
  {label:"Jan",endpoint:"http://127.0.0.1:1337/v1"},
  {label:"Other OpenAI-compatible local server",endpoint:""},
];
