//! Document-assisted discovery: only reviewed public APIs provide catalogue facts.
use crate::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub candidates: Vec<Opportunity>,
    pub total: usize,
    pub message: String,
}
pub fn init(c: &Connection) -> Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS import_candidates(id TEXT PRIMARY KEY,payload TEXT NOT NULL,fetched_at INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS learned_calls(id TEXT PRIMARY KEY,source_id TEXT NOT NULL,external_id TEXT NOT NULL,checked_at INTEGER NOT NULL DEFAULT 0);")?;
    Ok(())
}
fn approved(source_id: &str) -> Result<Source> {
    registry()
        .into_iter()
        .find(|s| {
            s.id == source_id
                && s.enabled
                && s.review == "verified"
                && matches!(s.id.as_str(), "grants-gov" | "eu-sedia")
        })
        .ok_or_else(|| "Choose an enabled official API: Grants.gov or EU Funding & Tenders".into())
}
pub fn validate_query(query: &str) -> Result<&str> {
    let query = query.trim();
    if !(3..=200).contains(&query.chars().count())
        || query.chars().any(char::is_control)
        || query.contains("://")
    {
        return Err("Use a public call identifier or title (3–200 characters), not a URL or document content".into());
    }
    Ok(query)
}
pub fn eu_discovery_query(query: &str) -> Result<Value> {
    let query = validate_query(query)?;
    Ok(
        json!({"bool":{"must":[{"terms":{"type":["1"]}},{"bool":{"should":[{"terms":{"identifier":[query,query.to_uppercase()]}},{"terms":{"title":[query]}}]}}]}}),
    )
}
async fn lookup(source_id: &str, query: &str) -> Result<(Vec<Opportunity>, usize)> {
    let source = approved(source_id)?;
    let query = validate_query(query)?;
    let http = client()?;
    let endpoint = source
        .endpoint
        .as_ref()
        .ok_or("Missing official endpoint")?;
    let text = if source_id == "grants-gov" {
        // A public detail URL contains an internal numeric ID, whereas search2 indexes
        // the opportunity number. Resolve that number through the fixed official API.
        let mut payload = json!({"rows":20,"startRecordNum":0,"keyword":query,"oppStatuses":"forecasted|posted|closed|archived"});
        if query.chars().all(|c| c.is_ascii_digit()) {
            let detail = body(
                http.post("https://api.grants.gov/v1/api/fetchOpportunity")
                    .json(&json!({"opportunityId":query.parse::<i64>()?}))
                    .send()
                    .await?,
            )
            .await?;
            let detail: Value = serde_json::from_str(&detail)?;
            if detail["errorcode"].as_i64() != Some(0) || field(&detail["data"], "id") != query {
                return Err("Official call identifier was not found".into());
            }
            let number = field(&detail["data"], "opportunityNumber");
            if number.is_empty() {
                return Err("Official call number is missing".into());
            }
            payload["keyword"] = json!("");
            payload["oppNum"] = json!(number);
        }
        body(http.post(endpoint).json(&payload).send().await?).await?
    } else {
        // The text parameter ranks broad EU listings without guaranteeing a match.
        // Use the supported structured exact-title/identifier filter instead.
        let (content_type, payload) = eu_multipart(&eu_discovery_query(query)?);
        body(
            http.post(endpoint)
                .query(&[("text", "*"), ("pageSize", "20"), ("pageNumber", "1")])
                .header(reqwest::header::CONTENT_TYPE, content_type)
                .body(payload)
                .send()
                .await?,
        )
        .await?
    };
    let v: Value = serde_json::from_str(&text)?;
    let (records, total) = if source_id == "grants-gov" {
        parse_grants(&v)?
    } else {
        parse_eu(&v)?
    };
    Ok((
        records
            .into_iter()
            .take(20)
            .map(normalise)
            .collect::<Result<Vec<_>>>()?,
        total,
    ))
}
/// Only this network-backed path populates candidates; the frontend cannot submit records.
pub async fn search(path: &Path, source_id: &str, query: &str) -> Result<SearchResult> {
    let (records, total) = lookup(source_id, query).await?;
    let mut c = open(path)?;
    let tx = c.transaction()?;
    tx.execute(
        "DELETE FROM import_candidates WHERE fetched_at < ?1",
        [Utc::now().timestamp() - 86400],
    )?;
    for g in &records {
        tx.execute("INSERT INTO import_candidates(id,payload,fetched_at) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload,fetched_at=excluded.fetched_at",params![g.id,serde_json::to_string(g)?,Utc::now().timestamp()])?;
    }
    tx.commit()?;
    Ok(SearchResult {candidates:records,total,message:"Showing up to 20 official API results. Review the title, identifier, source link and dates before remembering a call. No document text was sent.".into()})
}
pub fn candidate(c: &Connection, id: &str) -> Result<Opportunity> {
    let payload: String = c
        .query_row(
            "SELECT payload FROM import_candidates WHERE id=?1 AND fetched_at>=?2",
            params![id, Utc::now().timestamp() - 86400],
            |r| r.get(0),
        )
        .map_err(|_| "Online result expired or was not verified. Search the official API again.")?;
    normalise(serde_json::from_str(&payload)?)
}
pub fn remember(c: &mut Connection, id: &str) -> Result<Opportunity> {
    let g = candidate(c, id)?;
    approved(&g.source_id)?;
    let tx = c.transaction()?;
    let count: usize = tx.query_row("SELECT count(*) FROM learned_calls", [], |r| r.get(0))?;
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM learned_calls WHERE id=?1)",
        [&g.id],
        |r| r.get(0),
    )?;
    if !exists && count >= 200 {
        return Err("This local catalogue already remembers 200 imported calls".into());
    }
    // Preserve richer previously verified source details if this is only a listing match.
    let previous: Option<String> = tx
        .query_row(
            "SELECT payload FROM opportunities WHERE id=?1",
            [&g.id],
            |r| r.get(0),
        )
        .ok();
    let mut g = g;
    if let Some(previous) = previous {
        let old: Opportunity = serde_json::from_str(&previous)?;
        if g.description.is_empty() {
            g.description = old.description;
            g.eligibility = old.eligibility;
            g.research_keywords = old.research_keywords;
            g.detail_verified_at = old.detail_verified_at;
        }
    }
    let g = normalise(g)?;
    tx.execute("INSERT INTO opportunities(id,source_id,payload) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",params![g.id,g.source_id,serde_json::to_string(&g)?])?;
    tx.execute("INSERT INTO learned_calls(id,source_id,external_id,checked_at) VALUES(?1,?2,?3,0) ON CONFLICT(id) DO NOTHING",params![g.id,g.source_id,g.external_id])?;
    tx.commit()?;
    update_alerts(c)?;
    Ok(g)
}
pub fn remembered_count(c: &Connection) -> Result<usize> {
    Ok(c.query_row("SELECT count(*) FROM learned_calls", [], |r| r.get(0))?)
}
pub async fn refresh_learned(c: &mut Connection, selected: Option<&str>) -> Result<Vec<SyncRun>> {
    let records = {
        let mut q=c.prepare("SELECT id,source_id,external_id FROM learned_calls WHERE (?1 IS NULL OR source_id=?1) ORDER BY checked_at,id LIMIT 20")?;
        let rows = q
            .query_map([selected], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows
    };
    let mut runs = Vec::new();
    for (id, source_id, external_id) in records {
        let started_at = Utc::now().to_rfc3339();
        let result = async {
            let (records, _) = lookup(&source_id, &external_id).await?;
            let mut g = records
                .into_iter()
                .find(|g| g.external_id == external_id)
                .ok_or("Remembered identifier absent from API results; previous record retained")?;
            if source_id == "grants-gov" {
                let payload = body(
                    client()?
                        .post("https://api.grants.gov/v1/api/fetchOpportunity")
                        .json(&json!({"opportunityId":external_id.parse::<i64>()?}))
                        .send()
                        .await?,
                )
                .await?;
                enrich_grant(&mut g, &serde_json::from_str(&payload)?)?;
            }
            upsert(c, vec![g])?;
            Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
        }
        .await;
        // Rotate both successful and failed checks, so a failed source cannot starve the rest.
        c.execute(
            "UPDATE learned_calls SET checked_at=?2 WHERE id=?1",
            params![id, Utc::now().timestamp()],
        )?;
        let run = SyncRun {
            source_id: format!("remembered:{source_id}:{external_id}"),
            started_at,
            finished_at: Utc::now().to_rfc3339(),
            status: if result.is_ok() { "success" } else { "error" }.into(),
            count: usize::from(result.is_ok()),
            message: result
                .err()
                .map(|e| e.to_string())
                .unwrap_or_else(|| "Remembered call refreshed from official API".into()),
        };
        c.execute("INSERT INTO sync_runs(source_id,started_at,finished_at,status,count,message) VALUES(?1,?2,?3,?4,?5,?6)",params![run.source_id,run.started_at,run.finished_at,run.status,run.count,run.message])?;
        runs.push(run);
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(runs)
}
