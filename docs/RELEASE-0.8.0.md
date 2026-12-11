# GrantOrbit 0.8.0 — Choose another local model server

## Choose your model

Ollama remains available with its existing automatic/manual routing. You can now select **Other local server** during setup or under **Settings → AI provider**. This option connects to a user-managed OpenAI-compatible local API rather than loading raw model weights inside GrantOrbit.

1. In your chosen local-model application, load or import a chat-capable model and start its local API server. Keep that application running. Model architecture, file format, licence, context size, memory requirements and loading are managed by that application.
2. In GrantOrbit, select **Other local server**, then choose the **LM Studio**, **llama.cpp / llamafile**, or **Jan** preset, or enter another local server's base address. Presets are editable starting addresses; they do not install or launch those applications.
3. Click **Check server & refresh models**. Pick a model advertised by the server or enter its exact identifier manually. Manual entry also supports servers whose model-list endpoint is unavailable. The advertised list is not proof that each entry is a locally installed chat model; avoid embedding-only, remote/provider and tool-only models.
4. If the server requires authentication, open **Optional local-server token**, save its token to Keychain and check again. Authentication is optional; no placeholder or cloud API key is sent to an unauthenticated server. Tokens are scoped to the canonical server base address, including port/path. Changing that address does not reuse an unrelated endpoint's credential.
5. Confirm the selected model runs locally with cloud forwarding and server-side tools disabled. A localhost gateway can still forward requests elsewhere; GrantOrbit cannot inspect every server's internal routing.
6. Click **Test selected model** to send a synthetic greeting with no documents. Then **Save changes**. During onboarding, finish setup to save the provider/model. Connection tests use draft settings; they do not silently save them.
7. Use the existing grant-library advisor, Proposal Project Copilot or Discover Funding Copilot. All use the selected server/model and retain the existing grounding/source selection rules. Saved project/library analyses include the selected model, routing explanation and supplied source excerpts. There is no fallback to another local or cloud provider on failure.

Changing the model or server clears the local-processing confirmation. Restoring a backup returns to Ollama and clears local-server/cloud consent for review, while retaining the saved server/model fields. Local-server tokens remain in native Keychain, are never returned to the frontend, and are excluded from backups along with cloud credentials and downloaded models.

## Compatible servers and limits

The adapter uses standard **GET `<base>/models`** and **POST `<base>/chat/completions`**, non-streaming text chat, separate system/user messages, temperature 0.2 and a 2,400-token output limit. The editable base includes the API prefix (usually `/v1`), not the final `/models` or `/chat/completions` path. Default preset addresses:

| Server preset | Local API base |
| --- | --- |
| LM Studio | `http://127.0.0.1:1234/v1` |
| llama.cpp / llamafile | `http://127.0.0.1:8080/v1` |
| Jan | `http://127.0.0.1:1337/v1` |
| Other (for example MLX-LM, vLLM or LocalAI) | Enter the actual local address/API prefix |

A model works when the selected server supports that model and this chat protocol. This does not promise support for every model architecture, file or server build. GrantOrbit does not import/run arbitrary GGUF/MLX files itself, download models automatically, install another runtime, invoke server tools, add semantic embeddings, or benchmark models. Automatic size/capability routing remains specific to Ollama; other local servers use an explicit manual model choice. Configure enough context in the server for source excerpts; large proposal reviews may need 16K context or more. Hardware/model context errors remain visible, with no silent model substitution. Truncated, tool-only and reasoning-only responses are not saved as completed answers.

Only HTTP(S) loopback addresses are accepted. `localhost` is canonicalised to `127.0.0.1`; IPv4 loopback and explicit IPv6 `[::1]` are supported. LAN/cloud hosts, embedded credentials, query strings, fragments and redirects are rejected. The adapter bypasses configured HTTP proxies. TLS verification remains enabled for local HTTPS. Model discovery has a 10-second timeout, generation a 10-minute timeout and responses a 4 MiB limit. It does not expose your local server to the network. The selected server's own logging, tools and forwarding configuration remains under the user's control.

Cloud BYOK providers remain separate and continue to require their privacy notice and per-request approval. Optional local-server tokens use a separate Keychain service and are never substituted for cloud keys. Setup, provider status, dashboard labels and both Copilot interfaces distinguish local servers from cloud recipients.

## Official setup references

- [LM Studio OpenAI-compatible endpoints and base address](https://lmstudio.ai/docs/developer/openai-compat)
- [llama.cpp server API and model-loading options](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md)
- [Jan local API setup, local/remote routing, authentication and tools](https://docs.jan.ai/desktop/api-server)

These references describe server-side setup; configure an installed local chat model rather than a cloud-forwarding provider.

## Verification

Native tests cover canonical loopback validation; safe defaults for pre-0.8 settings; persisted server/model selection; manual task routing; exact OpenAI-compatible model/chat requests; optional authentication and absent auth headers when unused; source text preserved as message data; redirects, auth failures, server errors and invalid JSON; empty, tool-only, reasoning-only, truncated and oversized responses; plus existing cloud-recipient approval and backup/restore regression checks. Tests use synthetic text and temporary loopback HTTP servers.

Frontend tests cover consistent local/cloud UI rules, selected-model labels, loopback-only presets, native command arguments and browser-preview refusal to fabricate local discovery/generation/token storage. Existing frontend/funding/profile/backup tests remain enabled. Live adapter verification uses the already-installed `mistral:latest` through Ollama's OpenAI-compatible `/v1` API, with synthetic text only; this checks real inference through the new adapter without installing or downloading anything. Vendor-specific LM Studio/Jan/llama.cpp applications are not independently installed/tested in this environment, so their compatibility is based on the documented protocol and the adapter tests rather than a claim of certification.

Verified for this delivery: TypeScript, 20 frontend tests, 35 native regression tests, an explicit live local-API model-discovery/generation test, 34 offline funding tests, two notarization-kit tests, native Clippy with warnings denied, optimized release build, Xcode Debug build and local signature verification. The existing live Ollama automatic-routing test and optional external funding-network test were not run. Native UI verification selected Other local server, discovered models, tested and saved `mistral:latest` at the local OpenAI-compatible API, then ran a proposal/guideline compliance comparison using synthetic sources. The saved answer cited both excerpts and retained the selected model and routing explanation. No real user documents were used or moved.

The delivery app is rebuilt into `GrantOrbit_notarization/GrantOrbit.app`; the Xcode verification project remains `xcode/GrantOrbit.xcodeproj`. Website distribution still requires Developer ID signing and Apple notarization using the existing kit.
