export function Brand({ compact = false }: { compact?: boolean }) {
  return (
    <div className={`brand ${compact ? "brand--compact" : ""}`}>
      <div className="brand-symbol" aria-hidden="true"><span /><i /></div>
      {!compact && <span className="brand-name">GrantOrbit</span>}
    </div>
  );
}

