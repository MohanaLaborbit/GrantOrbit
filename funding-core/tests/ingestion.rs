use chrono::NaiveDate;
use grantorbit_funding::*;
use serde_json::json;
fn db() -> rusqlite::Connection {
    open(std::path::Path::new(":memory:")).unwrap()
}
fn record() -> Opportunity {
    // Synthetic parser fixture; never shipped as catalogue data.
    let (mut gs,_)=parse_grants(&json!({"errorcode":0,"data":{"hitCount":1,"oppHits":[{"id":"123","title":"Fixture climate fellowship","agency":"Fixture agency","oppStatus":"posted","openDate":"01/01/2026","closeDate":"12/08/2026"}]}})).unwrap();
    gs.remove(0)
}
#[test]
fn registry_never_enables_unreviewed_sources() {
    let r = registry();
    assert!(r.len() >= 25);
    assert!(r.iter().any(|s| s.country == "DE"));
    for s in r {
        if s.enabled {
            assert_eq!(s.review, "verified");
            assert!(!s.terms.is_empty());
            assert!(s.endpoint.is_some());
        }
    }
}
#[test]
fn api_requires_success_and_expected_schema() {
    assert!(parse_grants(&json!({"errorcode":1})).is_err());
    assert!(parse_grants(&json!({"errorcode":0,"data":{}})).is_err());
    let g = record();
    assert_eq!(g.deadline.as_deref(), Some("2026-12-08"));
    assert_eq!(g.status, "open");
    assert!(g.eligibility.is_empty());
}
#[test]
fn canonical_url_deduplicates_tracking_but_keeps_identifier_queries() {
    assert_eq!(
        canonical_url("https://www.grants.gov/a?utm_source=x&id=2#top").unwrap(),
        "https://www.grants.gov/a?id=2"
    );
    assert!(canonical_url("http://localhost/a").is_err());
    assert!(canonical_url("https://user:pass@example.org/").is_err());
}
#[test]
fn source_batch_is_atomic_and_repeated_runs_do_not_duplicate() {
    let mut c = db();
    upsert(&mut c, vec![record(), record()]).unwrap();
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 1);
    let mut bad = record();
    bad.url = "https://evil.example/123".into();
    let mut other = record();
    other.url = "https://www.grants.gov/a".into();
    assert!(upsert(&mut c, vec![other, bad]).is_err());
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 1);
}
#[test]
fn updates_replace_known_deadlines() {
    let mut c = db();
    upsert(&mut c, vec![record()]).unwrap();
    let mut g = record();
    g.deadline = Some("2026-12-20".into());
    upsert(&mut c, vec![g]).unwrap();
    let s = catalogue(&c).unwrap();
    assert_eq!(s.opportunities.len(), 1);
    assert_eq!(s.opportunities[0].deadline.as_deref(), Some("2026-12-20"));
}
#[test]
fn expiry_is_dynamic_and_deadline_day_is_retained() {
    let g = record();
    assert_eq!(
        current_status(&g, NaiveDate::from_ymd_opt(2026, 12, 8).unwrap()),
        "open"
    );
    assert_eq!(
        current_status(&g, NaiveDate::from_ymd_opt(2026, 12, 9).unwrap()),
        "expired"
    );
    let mut g = g;
    g.deadline = None;
    assert_eq!(
        current_status(&g, NaiveDate::from_ymd_opt(2030, 1, 1).unwrap()),
        "open"
    );
    g.status = "closed".into();
    assert_eq!(
        current_status(&g, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
        "closed"
    );
}
#[test]
fn funder_country_does_not_certify_eligibility() {
    let g = normalise(record()).unwrap();
    let m = matching(
        &g,
        &Profile {
            country: "DE".into(),
            keywords: "climate".into(),
            career_stage: "".into(),
        },
    );
    assert_eq!(m.score, 1);
    assert!(m
        .uncertainties
        .iter()
        .any(|s| s.contains("does not establish applicant eligibility")));
    assert!(m.uncertainties.iter().any(|s| s.contains("not supplied")));
}
#[test]
fn rss_handles_entities_and_rejects_html_and_dtd() {
    let s = registry()
        .into_iter()
        .find(|s| s.id == "grants-gov-rss")
        .unwrap();
    let gs=parse_rss("<rss><channel><item><title>A &amp; B</title><link>https://www.grants.gov/a</link><guid>abc</guid><description><![CDATA[Original <p>text</p>]]></description></item></channel></rss>",&s).unwrap();
    assert_eq!(gs[0].title, "A & B");
    assert_eq!(gs[0].status, "unknown");
    assert!(gs[0].deadline.is_none());
    assert!(parse_rss("<html>Not a feed</html>", &s).is_err());
    assert!(parse_rss("<!DOCTYPE rss><rss/>", &s).is_err());
}
#[test]
fn multilingual_classification_preserves_source_text() {
    let mut g = record();
    g.title = "Gesundheit und Umwelt Stipendium".into();
    let g = normalise(g).unwrap();
    assert!(g.disciplines.contains(&"Health".into()));
    assert!(g.disciplines.contains(&"Environment".into()));
    assert_eq!(g.title, "Gesundheit und Umwelt Stipendium");
}
#[test]
fn snapshots_are_validated_before_import() {
    let mut c = db();
    let s = Snapshot {
        schema_version: 2,
        generated_at: "".into(),
        attribution: "".into(),
        opportunities: vec![record()],
    };
    assert!(import_snapshot(&mut c, s).is_err());
    let mut g = record();
    g.source_id = "ukri".into();
    let s = Snapshot {
        schema_version: 1,
        generated_at: "".into(),
        attribution: "".into(),
        opportunities: vec![g],
    };
    assert!(import_snapshot(&mut c, s).is_err());
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 0);
}
#[test]
fn alerts_are_idempotent_and_acknowledgements_persist() {
    let mut c = db();
    let mut g = record();
    g.deadline = None;
    upsert(&mut c, vec![g]).unwrap();
    set_pref(
        &c,
        "profile",
        r#"{"country":"DE","keywords":"climate","careerStage":""}"#,
    )
    .unwrap();
    update_alerts(&c).unwrap();
    update_alerts(&c).unwrap();
    let s = catalogue(&c).unwrap();
    assert_eq!(s.alerts.len(), 1);
    let id = s.alerts[0]["id"].as_str().unwrap();
    acknowledge(&c, id).unwrap();
    update_alerts(&c).unwrap();
    assert_eq!(catalogue(&c).unwrap().alerts[0]["read"], true);
}
#[tokio::test]
async fn scheduler_is_opt_in_and_respects_lease() {
    let p = std::env::temp_dir().join(format!("grantorbit-test-{}.db", std::process::id()));
    let c = open(&p).unwrap();
    assert!(sync(&p, false).await.unwrap().is_empty());
    c.execute(
        "INSERT INTO preferences(key,value) VALUES('sync_lease',?1)",
        [(chrono::Utc::now().timestamp() + 3600).to_string()],
    )
    .unwrap();
    assert!(sync(&p, true)
        .await
        .unwrap_err()
        .to_string()
        .contains("already running"));
    drop(c);
    std::fs::remove_file(p).unwrap();
}
#[test]
fn malformed_nonempty_dates_fail_closed() {
    assert!(parse_grants(&json!({"errorcode":0,"data":{"hitCount":1,"oppHits":[{"id":"123","title":"Fixture","closeDate":"sometime"}]}})).is_err());
}
#[test]
fn permitted_web_parser_requires_source_mapping_and_preserves_unknown_status() {
    let mut s = registry().remove(0);
    assert!(parse_web("<html></html>", &s).is_err());
    s.web = Some(WebSelectors {
        item: "article".into(),
        title: "h2".into(),
        link: "a".into(),
        deadline: Some("time".into()),
        description: None,
    });
    let gs=parse_web("<article><h2>Fixture call</h2><a href='/call/1'>Official</a><time>2026-12-20</time></article>",&s).unwrap();
    assert_eq!(gs[0].deadline.as_deref(), Some("2026-12-20"));
    assert_eq!(gs[0].status, "unknown");
    assert_eq!(gs[0].url, "https://www.grants.gov/call/1");
    assert!(!robots_permit("User-agent: *\nDisallow: /private"));
    assert!(robots_permit("User-agent: *\nDisallow: # empty\nAllow: /"));
    assert!(parse_web("<html>Changed layout</html>", &s).is_err());
}
#[test]
fn details_are_bound_to_source_identifier() {
    let mut g = record();
    assert!(enrich_grant(&mut g, &json!({"errorcode":0,"data":{"id":456}})).is_err());
    enrich_grant(&mut g,&json!({"errorcode":0,"data":{"id":123,"synopsis":{"synopsisDesc":"<p>Original <b>climate</b> research</p>","applicantTypes":[{"description":"Public institutions"}]}}})).unwrap();
    assert_eq!(g.description, "Original climate research");
    assert_eq!(g.eligibility, "Public institutions");
    assert!(g.detail_verified_at.is_some());
}
#[test]
fn absent_records_are_unlisted_only_after_complete_source_batch() {
    let mut c = db();
    ingest_source(&mut c, "grants-gov", vec![record()]).unwrap();
    let mut bad = record();
    bad.url = "https://evil.example/123".into();
    assert!(ingest_source(&mut c, "grants-gov", vec![bad]).is_err());
    assert_ne!(catalogue(&c).unwrap().opportunities[0].status, "unlisted");
    ingest_source(&mut c, "grants-gov", vec![]).unwrap();
    assert_eq!(catalogue(&c).unwrap().opportunities[0].status, "unlisted");
    ingest_source(&mut c, "grants-gov", vec![record()]).unwrap();
    assert_ne!(catalogue(&c).unwrap().opportunities[0].status, "unlisted");
}
