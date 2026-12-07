use grantorbit_funding::{open, snapshot, sync, sync_one};
use std::path::PathBuf;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = std::env::args().skip(1);
    let db = PathBuf::from(args.next().unwrap_or_else(|| "funding.db".into()));
    let output = PathBuf::from(args.next().unwrap_or_else(|| "catalogue.json".into()));
    let runs = match args.next() {
        Some(source_id) => sync_one(&db, &source_id).await?,
        None => sync(&db, true).await?,
    };
    for r in &runs {
        eprintln!(
            "{}: {} ({} records) {}",
            r.source_id, r.status, r.count, r.message
        );
    }
    if runs.is_empty() || runs.iter().any(|r| r.status != "success") {
        return Err("Sync failed; existing published snapshot must be retained".into());
    }
    let c = open(&db)?;
    let tmp = output.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(&snapshot(&c)?)?)?;
    std::fs::rename(tmp, output)?;
    Ok(())
}
