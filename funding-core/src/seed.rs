//! Verified public source records shipped with the app, never workspace documents.
use crate::*;

pub const BUNDLED_CATALOGUE: &str = include_str!("../seed-catalogue.json");

/// Add missing bundled records once per snapshot; never overwrite newer/local records.
/// The snapshot's original source timestamps are retained and no successful sync is invented.
pub fn ensure_bundled(c: &mut Connection) -> Result<usize> {
    merge_bundled(c, BUNDLED_CATALOGUE)
}
pub fn merge_bundled(c: &mut Connection, text: &str) -> Result<usize> {
    let snapshot: Snapshot = serde_json::from_str(text)?;
    if snapshot.schema_version != 1 || snapshot.opportunities.len() > 20000 {
        return Err("Unsupported bundled catalogue".into());
    }
    chrono::DateTime::parse_from_rfc3339(&snapshot.generated_at)?;
    if pref(c, "bundled_catalogue_at") == snapshot.generated_at {
        return Ok(0);
    }
    let sources = registry();
    if snapshot.opportunities.iter().any(|g| {
        !sources
            .iter()
            .any(|s| s.id == g.source_id && s.enabled && s.review == "verified")
    }) {
        return Err("Bundled catalogue includes an unapproved source".into());
    }
    let records = snapshot
        .opportunities
        .into_iter()
        .map(normalise)
        .collect::<Result<Vec<_>>>()?;
    let tx = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if pref(&tx, "bundled_catalogue_at") == snapshot.generated_at {
        return Ok(0);
    }
    let mut added = 0;
    for g in records {
        added += tx.execute(
            "INSERT OR IGNORE INTO opportunities(id,source_id,payload) VALUES(?1,?2,?3)",
            params![g.id, g.source_id, serde_json::to_string(&g)?],
        )?;
    }
    tx.execute("INSERT INTO preferences(key,value) VALUES('bundled_catalogue_at',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",[snapshot.generated_at])?;
    tx.commit()?;
    Ok(added)
}
