import { Cloud, ShieldCheck } from "lucide-react";

export function PrivacyPill({ connected, localOnly = true }: { connected?: boolean; localOnly?: boolean }) {
  return (
    <div className={`privacy-pill ${localOnly ? "" : "privacy-pill--cloud"}`}>
      <span className={`status-dot ${connected ? "status-dot--online" : ""}`} />
      {localOnly ? <ShieldCheck size={15} /> : <Cloud size={15} />}
      <span>{localOnly ? <><strong>Local AI</strong> · Data stays on this computer</> : <><strong>Cloud AI</strong> · Data may leave this computer</>}</span>
    </div>
  );
}
