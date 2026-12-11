# GrantOrbit website distribution checklist

- [ ] Confirm `build-info.json` identifies GrantOrbit 0.9.0 and your intended CPU architecture.
- [ ] Install a valid **Developer ID Application** certificate and its private key in Keychain. Apple Development is insufficient.
- [ ] Run `./build-release.sh --developer-id` in this folder. For multiple Developer ID identities, pass the selected name via `--identity`.
- [ ] Run `./notarize.sh --preflight` and check Hardened Runtime, Developer ID and secure timestamp in `build-info.json`.
- [ ] Run `./configure-credentials.command GrantOrbit-notary` to store the Apple app-specific password in Keychain.
- [ ] Run `./notarize.sh GrantOrbit-notary` to upload the signed application to Apple.
- [ ] Confirm Apple returned **Accepted** and review `reports/notary-log.json`.
- [ ] Confirm `verify.sh` passes the app signature, stapled ticket and Gatekeeper checks.
- [ ] Use the final ZIP in `downloads/`, created **after** stapling, with its checksum.
- [ ] Test the actual website download on supported clean Macs, including profile save/reopen and document/Copilot flows.
- [ ] Upload only the final download ZIP/checksum. Exclude private keys, credentials, user databases, local QA fixtures and development folders.

The kit intentionally contains no Apple credentials, private signing key, fabricated certificate, fabricated CSR or fabricated notarization ticket. Those cannot be supplied without the developer's own Apple account and actual acceptance by Apple.
