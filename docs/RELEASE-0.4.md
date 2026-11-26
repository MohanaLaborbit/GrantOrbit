# GrantOrbit 0.4 — Office workspace and optional API

## Use it

1. Open a grant library or proposal project.
2. Drop a DOCX, text-based PDF or XLSX file into Documents, or create a new Word document/spreadsheet.
3. Choose **Open editor**. Save or use Command-S. Changed working copies autosave every ten seconds while the editor stays open.
4. Choose **Word**, **Excel**, or **PDF** to export. Desktop exports appear under your selected workspace’s `exports` folder. Reports in AI advisor also support Word/PDF/Markdown export.
5. To use your own API, open Settings, choose a provider, enter its model, accept the privacy notice, save your key to Keychain, and save settings. Custom API addresses must use HTTPS and provide an OpenAI-compatible `/chat/completions` endpoint beneath the configured base URL.
6. The advisor asks you to approve sending the question and selected excerpts to the chosen API. Switch to Ollama to resume automatic local model selection. No fallback sends material to a different provider.

## Supported editing and interchange

| Capability | In-app behaviour | Export |
| --- | --- | --- |
| Text | Styles/headings, font family/size/colour, bold, italic, underline, strike, sub/superscript, highlight | DOCX; PDF uses bundled Roboto |
| Paragraphs | Alignment, line spacing, lists, checklists, quotations | DOCX/PDF; checklists become lists |
| Tables | Insert, resize columns, add/delete rows/columns, merge/split cells | DOCX/PDF; complex imported dimensions may change |
| Images/links | Local PNG/JPEG insertion; web links | DOCX/PDF |
| Page setup | A4/Letter, portrait/landscape, margins, page breaks, header/footer, page numbers | DOCX/PDF; final pagination may differ from editor |
| Find/replace | Case-insensitive, within text runs | Changes saved in document |
| Spreadsheet | Formula engine, sheet tabs, format painter, cells/ranges, merge, row/column controls, number formats | Core values/formulas/styles/merges/dimensions to XLSX; cached formula results included |
| Spreadsheet rules | Filters, sorting, validation, conditional formatting, find/replace | Full editor snapshot retained locally; rules are not translated into XLSX in this release |
| Spreadsheet PDF | One section per populated sheet, landscape tables | Up to 20 populated columns and 2,000 populated rows per sheet |
| History | Original uploads retained; versioned working-copy files; latest editor state | Previous file-version text can be inspected; reopening editor restores latest state |

## File fidelity and boundaries

- The editor does not implement every Microsoft Word or Excel function. VBA/macros, pivot tables, chart editing, mail merge, tracked changes, Word comments, footnotes, advanced floating objects, content controls, and exact layout round trips are not supported.
- DOCX conversion uses Mammoth and Tiptap; structure and basic formatting are editable. Import notes identify potentially unsupported content. The original upload stays available.
- PDF import uses local PDF.js text extraction. Images/layout are not converted. Scanned documents require OCR elsewhere. Extracted running headers/page numbers may need removal by the user.
- Legacy DOC/XLS and PPTX files can be stored/opened in their original applications; convert them to supported formats before in-app editing.
- Files up to 30 MB, PDFs up to 300 pages, and XLSX imports up to 10,000 rows/256 columns per sheet and 100,000 populated cells are supported.
- Save before closing the app. Autosave only runs while the editor is open and can fail if storage is unavailable; the status message reports errors. Closing an editor with unsaved changes asks for confirmation.
- Saving creates an active working copy and makes the original inactive for advisor retrieval. It never overwrites the original upload. Copies and original versions can be opened from Documents.
- Browser preview is for interface checks; durable versioning and Keychain support require the desktop app.

## API privacy

The full notice appears beside API-key entry. It explains third-party transmission, information leakage, provider policies, charges, the user’s duty to have permission to share, and the requested disclaimer of creator responsibility to the extent legally permitted. It does not purport to remove liability that cannot legally be excluded.

Consent is enforced before saving a key and enabling an API, and again before each advisor request. Requests are bound to the approved provider/base URL. Secrets are read only by the native process. API redirects are disabled. OpenAI requests set `store: false`; provider retention policies may still apply. Local document conversion and export do not use AI providers.

## Verification

- Twelve automated Rust tests passed (the optional live Ollama test was not rerun in this release).
- Final Apple Silicon `.app` bundle built successfully and launched with existing workspace records retained. Native API settings displayed the notice and rejected activation without acknowledgement. Existing Ollama settings were preserved.
- The standard DMG packager failed in its Finder automation; a clean drag-to-Applications DMG was built directly from the final app bundle. Third-party editor license notices are included in the app’s Resources folder.
- The completed installer passed macOS disk-image checksum verification.
- TypeScript and production frontend builds passed during development.
- Synthetic proposal exported as DOCX and opened by macOS textutil; text and Euro currency symbol were retained.
- Proposal PDF exported, read back by the local PDF parser, and visually inspected as a valid A4 document.
- Spreadsheet UI edited quantity 12 to 24 and recalculated totals 62,000 to 122,000. Exported XLSX was reopened with ExcelJS and verified to contain quantity 24, the original formulas and correct cached results.
- PDF file-picker import produced prepared source text and opened for editing.
- Backend tests cover original preservation, saved versions, persistence after reopening, edit conflicts, retrieval of working-copy text, safe exports, provider response formats, approved destinations, and rejection before secret access/network when consent is absent.
- API adapters follow official provider request/response formats. No real API key or confidential user document was used for remote generation testing. Authenticated provider availability must be checked with the user’s own key/model.
- Dependency audit fixes removed high-severity development-tool findings. Remaining moderate transitive advisories concern Mammoth’s unused command-line argparse/sprintf dependency and ExcelJS’s UUID package; the identified UUID functions are not used by this app’s spreadsheet workflow. No forced downgrades to obsolete document libraries were applied.

## Primary implementation references

- [OpenAI text generation / Responses](https://developers.openai.com/api/docs/guides/text)
- [Anthropic Messages](https://platform.claude.com/docs/en/api/messages/create)
- [Gemini generateContent](https://ai.google.dev/api/generate-content)
- [Tiptap React editor](https://tiptap.dev/docs/editor/getting-started/install/react)
- [Mammoth DOCX conversion](https://github.com/mwilliamson/mammoth.js)
- [Univer spreadsheet editor](https://docs.univer.ai/guides/sheets/getting-started/installation)

The release remains a Tauri/React/Rust macOS desktop app. The Apple Silicon bundle is a local build, not an Xcode/Swift project or notarized public distribution.
