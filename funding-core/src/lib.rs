//! Public funding data only. This database never contains workspace documents or API keys.
pub mod discovery;
pub mod research;
pub mod seed;
use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path, time::Duration};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const ATTRIBUTION: &str = "This product uses the Grants.gov API but is not endorsed or certified by the U.S. Department of Health and Human Services.";
const MAX_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSelectors {
    pub item: String,
    pub title: String,
    pub link: String,
    pub deadline: Option<String>,
    pub description: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub name: String,
    pub country: String,
    pub homepage: String,
    pub endpoint: Option<String>,
    pub method: String,
    pub enabled: bool,
    pub review: String,
    pub terms: String,
    pub notes: String,
    #[serde(default)]
    pub web: Option<WebSelectors>,
}
pub fn registry() -> Vec<Source> {
    serde_json::from_str(include_str!("../sources.json")).expect("reviewed source registry")
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Opportunity {
    pub id: String,
    pub source_id: String,
    pub external_id: String,
    pub title: String,
    pub funder: String,
    pub country: String,
    pub url: String,
    pub description: String,
    pub eligibility: String,
    pub language: String,
    pub opens: Option<String>,
    pub deadline: Option<String>,
    pub status: String,
    pub disciplines: Vec<String>,
    pub career_stages: Vec<String>,
    pub funding_type: String,
    pub verified_at: String,
    pub fingerprint: String,
    #[serde(default)]
    pub detail_verified_at: Option<String>,
    #[serde(default)]
    pub deadlines: Vec<String>,
    #[serde(default)]
    pub research_keywords: Vec<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub country: String,
    pub keywords: String,
    pub career_stage: String,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub id: String,
    pub score: usize,
    pub reasons: Vec<String>,
    pub uncertainties: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRun {
    pub source_id: String,
    pub started_at: String,
    pub finished_at: String,
    pub status: String,
    pub count: usize,
    pub message: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalogue {
    pub sources: Vec<Source>,
    pub opportunities: Vec<Opportunity>,
    pub runs: Vec<SyncRun>,
    pub profile: Profile,
    pub alerts: Vec<Value>,
    pub matches: Vec<Match>,
    pub daily_sync: bool,
    pub bundled_catalogue_at: Option<String>,
    pub copilot_selection: Vec<String>,
}

pub fn open(path: &Path) -> Result<Connection> {
    let c = Connection::open(path)?;
    c.busy_timeout(Duration::from_secs(5))?;
    c.execute_batch("PRAGMA journal_mode=WAL;
        CREATE TABLE IF NOT EXISTS opportunities(id TEXT PRIMARY KEY, source_id TEXT NOT NULL, payload TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS sync_runs(id INTEGER PRIMARY KEY, source_id TEXT, started_at TEXT, finished_at TEXT, status TEXT, count INTEGER, message TEXT);
        CREATE TABLE IF NOT EXISTS preferences(key TEXT PRIMARY KEY,value TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS alerts(id TEXT PRIMARY KEY, payload TEXT NOT NULL, read INTEGER NOT NULL DEFAULT 0);")?;
    discovery::init(&c)?;
    Ok(c)
}
fn pref(c: &Connection, key: &str) -> String {
    c.query_row("SELECT value FROM preferences WHERE key=?1", [key], |r| {
        r.get(0)
    })
    .unwrap_or_default()
}
pub fn set_pref(c: &Connection, key: &str, value: &str) -> Result<()> {
    if !matches!(key, "daily_sync" | "profile" | "copilot_selection") {
        return Err("Unknown preference".into());
    }
    if key == "copilot_selection" {
        let ids: Vec<String> = serde_json::from_str(value)?;
        if ids.len() > 5 || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
            return Err("Select up to five distinct funding calls".into());
        }
        for id in ids {
            let exists: bool = c.query_row(
                "SELECT EXISTS(SELECT 1 FROM opportunities WHERE id=?1)",
                [id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err("Selected funding call does not exist".into());
            }
        }
    }
    if key == "profile" {
        let p: Profile = serde_json::from_str(value)?;
        if p.keywords.len() > 1000 || p.country.len() > 100 || p.career_stage.len() > 100 {
            return Err("Profile too long".into());
        }
    }
    if key == "daily_sync" && !matches!(value, "true" | "false") {
        return Err("Invalid daily sync preference".into());
    }
    c.execute("INSERT INTO preferences(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,value])?;
    Ok(())
}
fn all(c: &Connection) -> Result<Vec<Opportunity>> {
    let mut q = c.prepare("SELECT payload FROM opportunities ORDER BY id")?;
    let strings = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    strings
        .into_iter()
        .map(|s| {
            let mut g: Opportunity = serde_json::from_str(&s)?;
            g.disciplines = research::classify(&g.title, &g.description, &g.research_keywords);
            Ok(g)
        })
        .collect()
}
pub fn effective_deadline(g: &Opportunity, today: NaiveDate) -> Option<String> {
    if g.deadlines.is_empty() {
        return g.deadline.clone();
    }
    let today = today.to_string();
    g.deadlines
        .iter()
        .filter(|d| *d >= &today)
        .min()
        .or_else(|| g.deadlines.iter().max())
        .cloned()
}
pub fn current_status(g: &Opportunity, today: NaiveDate) -> String {
    if matches!(
        g.status.as_str(),
        "closed" | "archived" | "withdrawn" | "unlisted"
    ) {
        return g.status.clone();
    }
    if effective_deadline(g, today)
        .as_ref()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .is_some_and(|d| d < today)
    {
        return "expired".into();
    }
    if g.status == "upcoming"
        || g.opens
            .as_ref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .is_some_and(|d| d > today)
    {
        return "upcoming".into();
    }
    g.status.clone()
}
pub fn catalogue(c: &Connection) -> Result<Catalogue> {
    let mut opportunities = all(c)?;
    let today = Utc::now().date_naive();
    for g in &mut opportunities {
        g.deadline = effective_deadline(g, today);
        g.status = current_status(g, today);
    }
    let profile: Profile = serde_json::from_str(&pref(c, "profile")).unwrap_or_default();
    let matches = opportunities
        .iter()
        .map(|g| matching(g, &profile))
        .collect();
    let mut q=c.prepare("SELECT source_id,started_at,finished_at,status,count,message FROM sync_runs ORDER BY id DESC LIMIT 100")?;
    let runs = q
        .query_map([], |r| {
            Ok(SyncRun {
                source_id: r.get(0)?,
                started_at: r.get(1)?,
                finished_at: r.get(2)?,
                status: r.get(3)?,
                count: r.get(4)?,
                message: r.get(5)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut q = c.prepare("SELECT payload,read FROM alerts ORDER BY rowid DESC LIMIT 100")?;
    let alerts = q
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))?
        .map(|r| {
            let (s, read) = r?;
            let mut v: Value = serde_json::from_str(&s)?;
            v["read"] = json!(read);
            Ok(v)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Catalogue {
        sources: registry(),
        opportunities,
        runs,
        profile,
        alerts,
        matches,
        daily_sync: pref(c, "daily_sync") == "true",
        bundled_catalogue_at: Some(pref(c, "bundled_catalogue_at")).filter(|v| !v.is_empty()),
        copilot_selection: serde_json::from_str(&pref(c, "copilot_selection")).unwrap_or_default(),
    })
}
fn words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 2)
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
pub fn matching(g: &Opportunity, p: &Profile) -> Match {
    let text = format!(
        "{} {} {} {} {}",
        g.title,
        g.description,
        g.eligibility,
        g.disciplines.join(" "),
        g.research_keywords.join(" ")
    )
    .to_lowercase();
    let mut reasons = Vec::new();
    for w in words(&p.keywords) {
        if text.contains(&w) {
            reasons.push(format!("Research keyword: {w}"));
        }
    }
    if !p.career_stage.is_empty() && g.career_stages.iter().any(|s| s == &p.career_stage) {
        reasons.push(format!("Inferred career stage: {}", p.career_stage));
    }
    let mut uncertainties=vec!["Nationality, host institution, residency and full call rules require verification. This is a relevance match, not an eligibility decision.".into()];
    if g.eligibility.is_empty() {
        uncertainties.push("Eligibility text not supplied by this connector.".into());
    }
    if !p.country.is_empty() {
        uncertainties.push(format!(
            "Your country: {}. Funder country {} does not establish applicant eligibility.",
            p.country, g.country
        ));
    }
    Match {
        id: g.id.clone(),
        score: reasons.len(),
        reasons,
        uncertainties,
    }
}
pub fn acknowledge(c: &Connection, id: &str) -> Result<()> {
    c.execute("UPDATE alerts SET read=1 WHERE id=?1", [id])?;
    Ok(())
}
pub fn update_alerts(c: &Connection) -> Result<()> {
    let profile: Profile = serde_json::from_str(&pref(c, "profile")).unwrap_or_default();
    if profile.keywords.trim().is_empty() && profile.career_stage.is_empty() {
        return Ok(());
    }
    let today = Utc::now().date_naive();
    for mut g in all(c)? {
        g.deadline = effective_deadline(&g, today);
        if !matches!(
            current_status(&g, today).as_str(),
            "open" | "upcoming" | "unknown"
        ) || matching(&g, &profile).score == 0
        {
            continue;
        }
        let kind = if g
            .deadline
            .as_ref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .is_some_and(|d| (d - today).num_days() <= 14)
        {
            "deadline"
        } else {
            "match"
        };
        let id = hash(&format!(
            "{}:{}:{}:{}",
            g.id,
            g.fingerprint,
            kind,
            pref(c, "profile")
        ));
        let v = json!({"id":id,"opportunityId":g.id,"title":g.title,"kind":kind,"createdAt":Utc::now().to_rfc3339()});
        c.execute(
            "INSERT OR IGNORE INTO alerts(id,payload) VALUES(?1,?2)",
            params![id, v.to_string()],
        )?;
    }
    Ok(())
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
pub fn canonical_url(raw: &str) -> Result<String> {
    let mut u = url::Url::parse(raw)?;
    if u.scheme() != "https"
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("Only public HTTPS source links are allowed".into());
    }
    u.set_fragment(None);
    let pairs = u
        .query_pairs()
        .filter(|(k, _)| !k.starts_with("utm_"))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect::<BTreeSet<_>>();
    u.set_query(None);
    if !pairs.is_empty() {
        u.query_pairs_mut().extend_pairs(pairs);
    }
    Ok(u.to_string())
}
fn iso(s: &str) -> Option<String> {
    ["%m/%d/%Y", "%Y-%m-%d"]
        .iter()
        .find_map(|f| NaiveDate::parse_from_str(s, f).ok())
        .map(|d| d.to_string())
}
fn classify_career_and_type(text: &str) -> (Vec<String>, String) {
    let t = text.to_lowercase();
    let careers = [
        ("doctoral", vec!["doctoral", "phd", "promotion"]),
        ("postdoctoral", vec!["postdoctoral", "postdoc"]),
        (
            "early-career",
            vec!["early career", "early-career", "nachwuchs"],
        ),
    ]
    .into_iter()
    .filter(|(_, ws)| ws.iter().any(|w| t.contains(w)))
    .map(|(s, _)| s.into())
    .collect();
    let kind = if t.contains("fellowship") || t.contains("stipendium") {
        "Fellowship"
    } else {
        "Unspecified"
    };
    (careers, kind.into())
}
pub fn normalise(mut g: Opportunity) -> Result<Opportunity> {
    if g.title.trim().is_empty()
        || g.title.len() > 2000
        || g.external_id.is_empty()
        || g.description.len() > 200000
        || g.eligibility.len() > 100000
        || g.research_keywords.len() > 256
        || g.research_keywords.iter().any(|k| k.chars().count() > 500)
    {
        return Err("Malformed opportunity".into());
    }
    g.url = canonical_url(&g.url)?;
    let source = registry()
        .into_iter()
        .find(|s| s.id == g.source_id)
        .ok_or("Unknown source")?;
    chrono::DateTime::parse_from_rfc3339(&g.verified_at)?;
    if let Some(date) = &g.detail_verified_at {
        chrono::DateTime::parse_from_rfc3339(date)?;
    }
    let host = url::Url::parse(&g.url)?
        .host_str()
        .unwrap_or_default()
        .to_owned();
    let official_host = url::Url::parse(&source.homepage)?
        .host_str()
        .unwrap_or_default()
        .trim_start_matches("www.")
        .to_owned();
    if host != official_host
        && host != format!("www.{official_host}")
        && !host.ends_with(&format!(".{official_host}"))
    {
        return Err("Opportunity link is outside the official source domain".into());
    }
    if !matches!(
        g.status.as_str(),
        "open" | "upcoming" | "unknown" | "closed" | "archived" | "withdrawn" | "unlisted"
    ) {
        return Err("Invalid source status".into());
    }
    for value in [&g.deadline, &g.opens]
        .into_iter()
        .flatten()
        .chain(g.deadlines.iter())
    {
        if iso(value).as_ref() != Some(value) {
            return Err("Invalid ISO source date".into());
        }
    }
    g.research_keywords.sort();
    g.research_keywords.dedup();
    g.deadlines.sort();
    g.deadlines.dedup();
    g.id = hash(&g.url);
    let (c, k) = classify_career_and_type(&format!("{} {}", g.title, g.description));
    g.disciplines = research::classify(&g.title, &g.description, &g.research_keywords);
    g.career_stages = c;
    g.funding_type = k;
    g.fingerprint = hash(&format!(
        "{}|{}|{}|{:?}|{:?}|{}|{:?}|{:?}",
        g.title,
        g.description,
        g.eligibility,
        g.deadline,
        g.opens,
        g.status,
        g.deadlines,
        g.research_keywords
    ));
    Ok(g)
}
pub fn upsert(c: &mut Connection, records: Vec<Opportunity>) -> Result<usize> {
    // Validate the entire source batch before writing any record.
    let gs = records
        .into_iter()
        .map(normalise)
        .collect::<Result<Vec<_>>>()?;
    let tx = c.transaction()?;
    for g in &gs {
        tx.execute("INSERT INTO opportunities(id,source_id,payload) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET source_id=excluded.source_id,payload=excluded.payload",params![g.id,g.source_id,serde_json::to_string(g)?])?;
    }
    tx.commit()?;
    Ok(gs.len())
}
// A complete open/upcoming listing can establish absence, but cannot establish withdrawal.
pub fn ingest_source(
    c: &mut Connection,
    source_id: &str,
    records: Vec<Opportunity>,
) -> Result<usize> {
    let records = records
        .into_iter()
        .map(normalise)
        .collect::<Result<Vec<_>>>()?;
    if records.iter().any(|g| g.source_id != source_id) {
        return Err("Mixed source batch".into());
    }
    let ids = records
        .iter()
        .map(|g| g.id.clone())
        .collect::<BTreeSet<_>>();
    let missing = all(c)?
        .into_iter()
        .filter(|g| g.source_id == source_id && !ids.contains(&g.id))
        .collect::<Vec<_>>();
    let tx = c.transaction()?;
    for g in &records {
        tx.execute("INSERT INTO opportunities(id,source_id,payload) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET source_id=excluded.source_id,payload=excluded.payload",params![g.id,g.source_id,serde_json::to_string(g)?])?;
    }
    if source_id == "grants-gov" {
        for mut g in missing
            .into_iter()
            .filter(|g| matches!(g.status.as_str(), "open" | "upcoming" | "unknown"))
        {
            g.status = "unlisted".into();
            let g = normalise(g)?;
            tx.execute(
                "UPDATE opportunities SET payload=?2 WHERE id=?1",
                params![g.id, serde_json::to_string(&g)?],
            )?;
        }
    }
    tx.commit()?;
    Ok(records.len())
}
fn field(v: &Value, k: &str) -> String {
    v[k].as_str()
        .map(str::to_owned)
        .or_else(|| v[k].as_i64().map(|n| n.to_string()))
        .unwrap_or_default()
}
pub fn parse_grants(v: &Value) -> Result<(Vec<Opportunity>, usize)> {
    if v["errorcode"].as_i64() != Some(0) {
        return Err("Grants.gov returned an API error".into());
    }
    let hits = v["data"]["oppHits"]
        .as_array()
        .ok_or("Grants.gov schema changed: missing oppHits")?;
    let total = v["data"]["hitCount"].as_u64().ok_or("Missing hit count")? as usize;
    let mut out = Vec::new();
    for h in hits {
        let external_id = field(h, "id");
        if !external_id.chars().all(|c| c.is_ascii_digit()) || external_id.is_empty() {
            return Err("Invalid Grants.gov identifier".into());
        }
        if field(h, "title").to_lowercase().starts_with("test-")
            || field(h, "agency").contains("IV&V Test")
        {
            continue;
        }
        for key in ["openDate", "closeDate"] {
            let value = field(h, key);
            if !value.is_empty() && iso(&value).is_none() {
                return Err(format!("Unrecognised {key} date; source batch rejected").into());
            }
        }
        let status = match field(h, "oppStatus").as_str() {
            "posted" => "open",
            "forecasted" => "upcoming",
            "closed" => "closed",
            "archived" => "archived",
            _ => "unknown",
        }
        .into();
        out.push(Opportunity {
            id: String::new(),
            source_id: "grants-gov".into(),
            url: format!("https://www.grants.gov/search-results-detail/{external_id}"),
            external_id,
            title: field(h, "title"),
            funder: if h["agency"].is_string() {
                field(h, "agency")
            } else {
                field(h, "agencyName")
            },
            country: "US".into(),
            description: String::new(),
            eligibility: String::new(),
            language: "en".into(),
            opens: iso(&field(h, "openDate")),
            deadline: iso(&field(h, "closeDate")),
            status,
            disciplines: vec![],
            career_stages: vec![],
            funding_type: String::new(),
            verified_at: Utc::now().to_rfc3339(),
            fingerprint: String::new(),
            detail_verified_at: None,
            deadlines: vec![],
            research_keywords: vec![],
        });
    }
    Ok((out, total))
}
pub fn has_call_year(g: &Opportunity, year: i32) -> bool {
    [&g.opens, &g.deadline]
        .into_iter()
        .flatten()
        .chain(g.deadlines.iter())
        .any(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok_and(|d| d.year() == year))
}
pub fn retain_for_collection(g: &Opportunity, year: i32) -> bool {
    matches!(g.status.as_str(), "open" | "upcoming") || has_call_year(g, year)
}
pub fn eu_query(year: i32, scope: &str) -> Result<Value> {
    let mut must = vec![json!({"terms":{"type":["1"]}})];
    if scope == "active" {
        must.push(json!({"terms":{"status":["31094501","31094502"]}}));
    } else {
        must.push(json!({"terms":{"status":["31094503"]}}));
        let field = match scope {
            "opened" => "startDate",
            "deadline" => "deadlineDate",
            _ => return Err("Unknown EU query scope".into()),
        };
        must.push(json!({"range":{field:{"gte":format!("{year}-01-01T00:00:00Z"),"lte":format!("{year}-12-31T23:59:59Z")}}}));
    }
    Ok(json!({"bool":{"must":must}}))
}
pub fn eu_multipart(query: &Value) -> (String, String) {
    let boundary = "GrantOrbitFundingBoundary";
    let part = |name: &str, value: String| {
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{name}.json\"\r\nContent-Type: application/json\r\n\r\n{value}\r\n")
    };
    let body=format!("{}{}--{boundary}\r\nContent-Disposition: form-data; name=\"displayLanguage\"\r\n\r\nen\r\n--{boundary}--\r\n",part("query",query.to_string()),part("languages","[\"en\"]".into()));
    (format!("multipart/form-data; boundary={boundary}"), body)
}
pub fn parse_eu(v: &Value) -> Result<(Vec<Opportunity>, usize)> {
    let total = v["totalResults"]
        .as_u64()
        .ok_or("EU API schema changed or query rejected: missing totalResults")?
        as usize;
    let records = v["results"]
        .as_array()
        .ok_or("EU API schema changed: missing results")?;
    let mut out = Vec::new();
    for r in records {
        let m = &r["metadata"];
        let first = |k: &str| {
            m[k].as_array()
                .and_then(|a| a.first())
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        if first("type") != "1" {
            return Err("EU API returned a non-grant topic".into());
        }
        if field(r, "language") != "en" {
            return Err("EU API did not respect the requested language".into());
        }
        let external_id = first("identifier");
        if external_id.is_empty() {
            return Err("EU topic identifier missing".into());
        }
        let date = |s: &str| -> Result<Option<String>> {
            if s.is_empty() {
                return Ok(None);
            }
            let prefix = s.get(..10).ok_or("Malformed EU date")?;
            Ok(Some(iso(prefix).ok_or("Malformed EU date")?))
        };
        let mut deadlines = Vec::new();
        if let Some(ds) = m["deadlineDate"].as_array() {
            for d in ds {
                let d = d.as_str().ok_or("Malformed EU deadline array")?;
                if let Some(d) = date(d)? {
                    deadlines.push(d);
                }
            }
        }
        deadlines.sort();
        deadlines.dedup();
        let today = Utc::now().date_naive().to_string();
        let deadline = deadlines
            .iter()
            .find(|d| *d >= &today)
            .or_else(|| deadlines.last())
            .cloned();
        let status = match first("status").as_str() {
            "31094501" => "upcoming",
            "31094502" => "open",
            "31094503" => "closed",
            _ => return Err("Unknown EU source status".into()),
        }
        .to_owned();
        // Metadata only: do not copy third-party call documents or infer eligible countries.
        out.push(Opportunity {
            id: String::new(),
            source_id: "eu-sedia".into(),
            external_id,
            title: first("title"),
            funder: "European Commission".into(),
            country: "EU".into(),
            url: field(r, "url"),
            description: format!(
                "EU funding topic. Call: {}. See the official topic for the complete conditions.",
                first("callIdentifier")
            ),
            eligibility: String::new(),
            language: "en".into(),
            opens: date(&first("startDate"))?,
            deadline,
            status,
            disciplines: vec![],
            career_stages: vec![],
            funding_type: String::new(),
            verified_at: Utc::now().to_rfc3339(),
            fingerprint: String::new(),
            detail_verified_at: None,
            deadlines,
            research_keywords: m["keywords"]
                .as_array()
                .map(|ks| {
                    ks.iter()
                        .filter_map(Value::as_str)
                        .take(256)
                        .map(|k| k.chars().take(500).collect())
                        .collect()
                })
                .unwrap_or_default(),
        });
    }
    Ok((out, total))
}

pub fn parse_rss(xml: &str, source: &Source) -> Result<Vec<Opportunity>> {
    use quick_xml::{events::Event, Reader};
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut item = false;
    let mut tag = String::new();
    let mut fields = std::collections::BTreeMap::<String, String>::new();
    let mut rss = false;
    loop {
        match reader.read_event()? {
            Event::DocType(_) => return Err("RSS document type declarations are forbidden".into()),
            Event::Start(e) => {
                tag = e.name().as_ref().to_string();
                if tag == "rss" {
                    rss = true;
                }
                if tag == "item" {
                    item = true;
                    fields.clear();
                }
            }
            Event::Text(e) if item => {
                fields
                    .entry(tag.clone())
                    .or_default()
                    .push_str(&e.xml10_content());
            }
            Event::GeneralRef(e) if item => {
                fields
                    .entry(tag.clone())
                    .or_default()
                    .push_str(&quick_xml::escape::unescape(&format!("&{};", e.as_ref()))?);
            }
            Event::CData(e) if item => {
                fields
                    .entry(tag.clone())
                    .or_default()
                    .push_str(&e.xml10_content());
            }
            Event::End(e) if e.name().as_ref() == "item" => {
                item = false;
                let get = |k: &str| fields.get(k).cloned().unwrap_or_default();
                let url = get("link");
                out.push(Opportunity {
                    id: String::new(),
                    source_id: source.id.clone(),
                    external_id: if get("guid").is_empty() {
                        url.clone()
                    } else {
                        get("guid")
                    },
                    title: get("title"),
                    funder: source.name.clone(),
                    country: source.country.clone(),
                    url,
                    description: get("description"),
                    eligibility: String::new(),
                    language: "und".into(),
                    opens: None,
                    deadline: None,
                    status: "unknown".into(),
                    disciplines: vec![],
                    career_stages: vec![],
                    funding_type: String::new(),
                    verified_at: Utc::now().to_rfc3339(),
                    fingerprint: String::new(),
                    detail_verified_at: None,
                    deadlines: vec![],
                    research_keywords: vec![],
                });
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !rss {
        return Err("Endpoint did not return RSS (HTML/error pages are rejected)".into());
    }
    Ok(out)
}

/// Conservative robots policy: any non-empty Disallow blocks web collection.
/// This deliberately declines some permitted paths rather than risking a prohibited fetch.
pub fn robots_permit(rules: &str) -> bool {
    rules.lines().all(|l| {
        let line = l.split('#').next().unwrap_or("").trim();
        match line.split_once(':') {
            Some((key, value)) if key.trim().eq_ignore_ascii_case("disallow") => {
                value.trim().is_empty()
            }
            _ => true,
        }
    })
}
pub fn parse_web(html: &str, source: &Source) -> Result<Vec<Opportunity>> {
    let selectors = source
        .web
        .as_ref()
        .ok_or("Missing reviewed web selectors")?;
    let doc = dom_query::Document::from(html);
    let selection = doc
        .try_select(&selectors.item)
        .ok_or("Web selector invalid or source page schema changed")?;
    let mut out = Vec::new();
    for item in selection.iter() {
        let title = item
            .try_select(&selectors.title)
            .ok_or("Missing web title")?
            .text()
            .to_string();
        let href = item
            .try_select(&selectors.link)
            .and_then(|s| s.attr("href"))
            .ok_or("Missing web opportunity link")?
            .to_string();
        let url = url::Url::parse(&source.homepage)?.join(&href)?.to_string();
        let deadline = match &selectors.deadline {
            Some(sel) => {
                let value = item
                    .try_select(sel)
                    .ok_or("Missing web deadline")?
                    .text()
                    .to_string();
                Some(iso(value.trim()).ok_or("Unrecognised web deadline; source batch rejected")?)
            }
            None => None,
        };
        let description = selectors
            .description
            .as_ref()
            .and_then(|sel| item.try_select(sel))
            .map(|s| s.text().to_string())
            .unwrap_or_default();
        out.push(Opportunity {
            id: String::new(),
            source_id: source.id.clone(),
            external_id: url.clone(),
            title,
            funder: source.name.clone(),
            country: source.country.clone(),
            url,
            description,
            eligibility: String::new(),
            language: "und".into(),
            opens: None,
            deadline,
            status: "unknown".into(),
            disciplines: vec![],
            career_stages: vec![],
            funding_type: String::new(),
            verified_at: Utc::now().to_rfc3339(),
            fingerprint: String::new(),
            detail_verified_at: None,
            deadlines: vec![],
            research_keywords: vec![],
        });
    }
    if out.is_empty() {
        return Err("No web records found; check source schema".into());
    }
    Ok(out)
}
pub fn enrich_grant(g: &mut Opportunity, v: &Value) -> Result<()> {
    if v["errorcode"].as_i64() != Some(0) || field(&v["data"], "id") != g.external_id {
        return Err("Detail response identifier or status mismatch".into());
    }
    let s = &v["data"]["synopsis"];
    if !s.is_object() {
        g.detail_verified_at = Some(Utc::now().to_rfc3339());
        return Ok(());
    }
    let description = field(s, "synopsisDesc");
    g.description = dom_query::Document::from(description.as_str())
        .text()
        .to_string();
    g.eligibility = s["applicantTypes"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|t| field(t, "description"))
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default();
    g.research_keywords = s["fundingActivityCategories"]
        .as_array()
        .map(|categories| {
            categories
                .iter()
                .map(|category| field(category, "description"))
                .filter(|v| !v.is_empty())
                .take(256)
                .collect()
        })
        .unwrap_or_default();
    g.detail_verified_at = Some(Utc::now().to_rfc3339());
    Ok(())
}

pub fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent("GrantOrbit/0.5 public-funding-catalogue")
        .timeout(Duration::from_secs(45))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}
async fn body(mut r: reqwest::Response) -> Result<String> {
    r.error_for_status_ref()?;
    if r.content_length().is_some_and(|n| n > MAX_BYTES as u64) {
        return Err("Source response exceeds limit".into());
    }
    let mut b = Vec::new();
    while let Some(chunk) = r.chunk().await? {
        if b.len() + chunk.len() > MAX_BYTES {
            return Err("Source response exceeds limit".into());
        }
        b.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8(b)?)
}
async fn collect(source: &Source) -> Result<Vec<Opportunity>> {
    if !source.enabled || source.review != "verified" {
        return Err("Source not approved for collection".into());
    }
    let http = client()?;
    let endpoint = source.endpoint.as_ref().ok_or("Missing endpoint")?;
    match source.method.as_str() {
        "api" if source.id == "grants-gov" => {
            let mut out = Vec::new();
            let mut seen = BTreeSet::new();
            // The public API ignores unsupported calendar date fields. Walk all statuses
            // in larger pages, retaining live calls and current-calendar-year history.
            for page in 0..150 {
                let text=body(http.post(endpoint).json(&json!({"rows":1000,"startRecordNum":page*1000,"oppStatuses":"forecasted|posted|closed|archived"})).send().await?).await?;
                let v: Value = serde_json::from_str(&text)?;
                let (gs, total) = parse_grants(&v)?;
                if total > 150000 {
                    return Err(
                        "API result exceeds safe pagination limit; catalogue unchanged".into(),
                    );
                }
                let raw_count = v["data"]["oppHits"].as_array().unwrap().len();
                for g in gs {
                    if !seen.insert(g.external_id.clone()) {
                        return Err(
                            "API pagination repeated an identifier; catalogue unchanged".into()
                        );
                    }
                    if retain_for_collection(&g, Utc::now().year()) {
                        out.push(g);
                    }
                }
                if page * 1000 + raw_count >= total {
                    return Ok(out);
                }
                if raw_count == 0 {
                    return Err("API pagination ended before hit count".into());
                }
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
            Err("Incomplete pagination".into())
        }
        "api" if source.id == "eu-sedia" => {
            let mut out = std::collections::BTreeMap::new();
            for scope in ["active", "opened", "deadline"] {
                let mut page_signatures = BTreeSet::new();
                for page in 1..=100 {
                    let query = eu_query(Utc::now().year(), scope)?;
                    let (content_type, payload) = eu_multipart(&query);
                    let text = body(
                        http.post(endpoint)
                            .query(&[
                                ("text", "*"),
                                ("pageSize", "100"),
                                ("pageNumber", &page.to_string()),
                            ])
                            .header(reqwest::header::CONTENT_TYPE, content_type)
                            .body(payload)
                            .send()
                            .await?,
                    )
                    .await?;
                    let v: Value = serde_json::from_str(&text)?;
                    let (records, total) = parse_eu(&v)?;
                    if total > 10000 {
                        return Err("EU query exceeds safe pagination limit".into());
                    }
                    let raw_count = v["results"].as_array().unwrap().len();
                    let signature = hash(&serde_json::to_string(
                        &v["results"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|r| (&r["reference"], &r["url"]))
                            .collect::<Vec<_>>(),
                    )?);
                    if raw_count > 0 && !page_signatures.insert(signature) {
                        return Err(
                            "EU API repeated an entire result page; catalogue unchanged".into()
                        );
                    }
                    // The EU index can contain multiple documents for one topic. Count raw
                    // hits for pagination and merge by the publisher's topic identifier.
                    for g in records {
                        out.insert(g.external_id.clone(), g);
                    }
                    if (page - 1) * 100 + raw_count >= total {
                        break;
                    }
                    if raw_count == 0 || page == 100 {
                        return Err("Incomplete EU pagination".into());
                    }
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
            }
            Ok(out.into_values().collect())
        }
        "rss" => parse_rss(&body(http.get(endpoint).send().await?).await?, source),
        "web" => {
            if source.terms.is_empty() || source.web.is_none() {
                return Err("Web collection requires reviewed terms and source selectors".into());
            }
            let endpoint_url = url::Url::parse(endpoint)?;
            if endpoint_url.scheme() != "https" {
                return Err("Web source must use HTTPS".into());
            }
            let mut robots = endpoint_url.clone();
            robots.set_path("/robots.txt");
            robots.set_query(None);
            let rules = body(http.get(robots).send().await?).await?;
            if !robots_permit(&rules) {
                return Err("Conservative robots policy blocks this web connector".into());
            }
            parse_web(&body(http.get(endpoint).send().await?).await?, source)
        }
        _ => Err("Connector requires implementation and permission review".into()),
    }
}
// SQLite lease protects the desktop scheduler, manual sync and CLI from concurrent runs.
pub async fn sync(path: &Path, force: bool) -> Result<Vec<SyncRun>> {
    sync_selected(path, force, None).await
}
pub async fn sync_one(path: &Path, source_id: &str) -> Result<Vec<SyncRun>> {
    if !registry()
        .iter()
        .any(|s| s.id == source_id && s.enabled && s.review == "verified")
    {
        return Err("Source is not approved for collection".into());
    }
    sync_selected(path, true, Some(source_id)).await
}
async fn sync_selected(path: &Path, force: bool, selected: Option<&str>) -> Result<Vec<SyncRun>> {
    let mut c = open(path)?;
    let now = Utc::now().timestamp();
    {
        let tx = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let until = pref(&tx, "sync_lease").parse::<i64>().unwrap_or(0);
        let last = pref(&tx, "last_attempt").parse::<i64>().unwrap_or(0);
        if until > now {
            return Err("A funding sync is already running".into());
        }
        if !force && (pref(&tx, "daily_sync") != "true" || now - last < 86400) {
            return Ok(vec![]);
        }
        for (key, value) in [
            ("sync_lease", (now + 7200).to_string()),
            ("last_attempt", now.to_string()),
        ] {
            tx.execute("INSERT INTO preferences(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,value])?;
        }
        tx.commit()?;
    }
    let result = match tokio::time::timeout(Duration::from_secs(900), sync_sources(&mut c,selected)).await {
        Ok(result)=>result,
        Err(_)=>Err("Funding sync exceeded the 15-minute limit. Previous published data is retained; inspect source history and retry.".into()),
    };
    c.execute("DELETE FROM preferences WHERE key='sync_lease'", [])?;
    result
}
async fn sync_sources(c: &mut Connection, selected: Option<&str>) -> Result<Vec<SyncRun>> {
    let mut runs = Vec::new();
    for source in registry()
        .into_iter()
        .filter(|s| s.enabled && s.review == "verified" && selected.is_none_or(|id| s.id == id))
    {
        let started_at = Utc::now().to_rfc3339();
        let result = collect(&source).await;
        let mut detail_warning = String::new();
        let result = match result {
            Ok(mut records) => {
                if source.id == "grants-gov" {
                    // Rotate a bounded detail budget; listing metadata refreshes for every record.
                    let old = all(c)?
                        .into_iter()
                        .map(|g| (g.id.clone(), g))
                        .collect::<std::collections::BTreeMap<_, _>>();
                    for g in &mut records {
                        if let Some(previous) = old.get(&hash(&canonical_url(&g.url)?)) {
                            g.description = previous.description.clone();
                            g.eligibility = previous.eligibility.clone();
                            g.detail_verified_at = previous.detail_verified_at.clone();
                            g.research_keywords = previous.research_keywords.clone();
                        }
                    }
                    records.sort_by_key(|g| g.detail_verified_at.clone());
                    let http = client()?;
                    for g in records.iter_mut().take(25) {
                        let detail = async {
                            let text = body(
                                http.post("https://api.grants.gov/v1/api/fetchOpportunity")
                                    .json(&json!({"opportunityId":g.external_id.parse::<i64>()?}))
                                    .send()
                                    .await?,
                            )
                            .await?;
                            let v: Value = serde_json::from_str(&text)?;
                            enrich_grant(g, &v)
                        }
                        .await;
                        if let Err(e) = detail {
                            detail_warning = format!(" Detail enrichment stopped: {e}");
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(500)).await;
                    }
                }
                ingest_source(c, &source.id, records)
            }
            Err(e) => Err(e),
        };
        let (status, count, message) = match result {
            Ok(n) => (
                "success",
                n,
                format!("Official listing fetched and validated.{detail_warning}"),
            ),
            Err(e) => ("error", 0, e.to_string()),
        };
        let run = SyncRun {
            source_id: source.id,
            started_at,
            finished_at: Utc::now().to_rfc3339(),
            status: status.into(),
            count,
            message,
        };
        c.execute("INSERT INTO sync_runs(source_id,started_at,finished_at,status,count,message) VALUES(?1,?2,?3,?4,?5,?6)",params![run.source_id,run.started_at,run.finished_at,run.status,run.count,run.message])?;
        runs.push(run);
    }
    runs.extend(discovery::refresh_learned(c, selected).await?);
    c.execute("DELETE FROM sync_runs WHERE id NOT IN (SELECT id FROM sync_runs ORDER BY id DESC LIMIT 500)",[])?;
    update_alerts(c)?;
    Ok(runs)
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub schema_version: u8,
    pub generated_at: String,
    pub attribution: String,
    pub opportunities: Vec<Opportunity>,
}
pub fn snapshot(c: &Connection) -> Result<Snapshot> {
    Ok(Snapshot {
        schema_version: 1,
        generated_at: Utc::now().to_rfc3339(),
        attribution: ATTRIBUTION.into(),
        opportunities: all(c)?,
    })
}
pub fn import_snapshot(c: &mut Connection, s: Snapshot) -> Result<usize> {
    if s.schema_version != 1 || s.opportunities.len() > 20000 {
        return Err("Unsupported catalogue snapshot".into());
    }
    for g in &s.opportunities {
        if !registry()
            .iter()
            .any(|r| r.id == g.source_id && r.enabled && r.review == "verified")
        {
            return Err("Snapshot includes an unapproved source".into());
        }
    }
    let n = upsert(c, s.opportunities)?;
    update_alerts(c)?;
    Ok(n)
}
pub async fn fetch_snapshot() -> Result<Snapshot> {
    let text = body(client()?.get("https://raw.githubusercontent.com/MohanaLaborbit/GrantOrbit/funding-data/catalogue.json").send().await?).await?;
    Ok(serde_json::from_str(&text)?)
}
