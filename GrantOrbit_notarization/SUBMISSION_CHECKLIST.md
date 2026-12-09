# GrantOrbit website distribution checklist

- [ ] Use the latest profile/notarization source branch and confirm the intended release version.
- [ ] Install a valid **Developer ID Application** certificate and its private key in Keychain. Apple Development is insufficient.
- [ ] Build with `build-release.sh --identity ...`; use universal target only after installing both Rust targets.
- [ ] Confirm `build-info.json` lists the expected architecture(s), Hardened Runtime, Developer ID and secure timestamp.
- [ ] Configure the `GrantOrbit-notary` Keychain profile with an Apple app-specific password.
- [ ] Explicitly run `notarize.sh` to upload the signed application to Apple.
- [ ] Confirm Apple returned **Accepted** and review `reports/notary-log.json`.
- [ ] Confirm `verify.sh` passes the app signature, stapled ticket and Gatekeeper checks.
- [ ] Use the final ZIP in `downloads/`, created **after** stapling, with its checksum.
- [ ] Test the actual website download on supported clean Macs, including profile save/reopen and document/Copilot flows.
- [ ] Upload only the final download ZIP/checksum. Exclude private keys, credentials, user databases, local QA fixtures and development folders.

The kit intentionally contains no Apple credentials, private signing key, fabricated certificate, fabricated CSR or fabricated notarization ticket. Those cannot be supplied without the developer's own Apple account and actual acceptance by Apple.
