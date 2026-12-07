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
    assert!(g.disciplines.contains(&"Medicine & health sciences".into()));
    assert!(g
        .disciplines
        .contains(&"Earth & environmental sciences".into()));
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
#[test]
fn history_retention_uses_dates_and_keeps_closed_current_year_calls() {
    let mut g = record();
    g.status = "archived".into();
    assert!(retain_for_collection(&g, 2026));
    g.opens = Some("2020-01-01".into());
    g.deadline = None;
    g.title = "2026 fixture mentioned in title".into();
    assert!(!retain_for_collection(&g, 2026));
    g.deadlines = vec!["2026-02-01".into(), "2027-02-01".into()];
    assert!(has_call_year(&g, 2026));
    g.deadlines.clear();
    g.status = "open".into();
    assert!(retain_for_collection(&g, 2026));
}
#[test]
fn eu_parser_preserves_multi_stage_dates_and_does_not_infer_member_countries() {
    let v = json!({"totalResults":1,"results":[{"language":"en","url":"https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/opportunities/topic-details/FIXTURE","metadata":{"type":["1"],"identifier":["FIXTURE"],"title":["Fixture EU topic"],"callIdentifier":["FIXTURE-CALL"],"status":["31094503"],"startDate":["2025-10-01T00:00:00.000+0000"],"deadlineDate":["2026-01-01T00:00:00.000+0000","2027-01-01T00:00:00.000+0000"]}}]});
    let (gs, total) = parse_eu(&v).unwrap();
    assert_eq!(total, 1);
    assert_eq!(gs[0].status, "closed");
    assert_eq!(gs[0].country, "EU");
    assert_eq!(gs[0].deadlines.len(), 2);
    assert!(has_call_year(&gs[0], 2026));
    assert!(gs[0].eligibility.is_empty());
    assert!(normalise(gs[0].clone()).is_ok());
    let mut bad = v.clone();
    bad["results"][0]["metadata"]["type"] = json!(["0"]);
    assert!(parse_eu(&bad).is_err());
    let mut bad = v.clone();
    bad["results"][0]["metadata"]["deadlineDate"] = json!(["unknown date"]);
    assert!(parse_eu(&bad).is_err());
    assert!(parse_eu(&json!({"message":"API error"})).is_err());
}
#[test]
fn eu_requests_use_json_parts_and_closed_calendar_year_ranges() {
    let q = eu_query(2026, "opened").unwrap();
    let text = q.to_string();
    assert!(text.contains("31094503"));
    assert!(text.contains("2026-01-01T00:00:00Z"));
    assert!(text.contains("2026-12-31T23:59:59Z"));
    let (header, body) = eu_multipart(&q);
    assert!(header.contains("multipart/form-data"));
    assert!(body.contains("filename=\"query.json\""));
    assert!(body.contains("Content-Type: application/json"));
    assert!(body.contains("name=\"displayLanguage\""));
    assert!(eu_query(2026, "invalid").is_err());
}
#[test]
fn absent_historical_records_keep_their_closed_status() {
    let mut c = db();
    let mut g = record();
    g.status = "closed".into();
    ingest_source(&mut c, "grants-gov", vec![g]).unwrap();
    ingest_source(&mut c, "grants-gov", vec![]).unwrap();
    assert_eq!(catalogue(&c).unwrap().opportunities[0].status, "closed");
}
#[test]
fn multi_stage_expiry_advances_to_the_next_cutoff() {
    let mut g = record();
    g.deadline = Some("2026-02-01".into());
    g.deadlines = vec!["2026-02-01".into(), "2026-12-20".into()];
    let today = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
    assert_eq!(effective_deadline(&g, today).as_deref(), Some("2026-12-20"));
    assert_eq!(current_status(&g, today), "open");
    assert_eq!(
        current_status(&g, NaiveDate::from_ymd_opt(2026, 12, 21).unwrap()),
        "expired"
    );
}
#[test]
fn research_classification_covers_specialties_and_ai_ancestors() {
    let labels = research::classify(
        "Deep learning for cancer immunotherapy and quantum physics",
        "",
        &[],
    );
    for label in [
        "Life sciences",
        "Immunology",
        "Medicine & health sciences",
        "Cancer & oncology",
        "Computing & AI",
        "Artificial intelligence (AI)",
        "Machine learning",
        "Deep learning & neural networks",
        "Physics & astronomy",
        "Quantum physics",
    ] {
        assert!(labels.iter().any(|s| s == label), "Missing {label}");
    }
}
#[test]
fn research_classification_respects_word_and_source_field_boundaries() {
    assert!(research::classify("Retail training trails and aims", "", &[]).is_empty());
    assert!(!research::classify("machine", "learning", &[]).contains(&"Machine learning".into()));
    assert!(
        !research::classify("", "", &["machine".into(), "learning".into()])
            .contains(&"Machine learning".into())
    );
    assert!(research::classify("AI", "", &[]).contains(&"Artificial intelligence (AI)".into()));
    assert!(research::classify("", "", &["machine learning".into()])
        .contains(&"Artificial intelligence (AI)".into()));
}
#[test]
fn legacy_catalogue_records_are_reclassified_without_a_sync_or_database_mutation() {
    let mut c = db();
    let mut g = record();
    g.title = "Neuroscience and machine learning".into();
    upsert(&mut c, vec![g]).unwrap();
    let original: String = c
        .query_row("SELECT payload FROM opportunities", [], |r| r.get(0))
        .unwrap();
    let mut legacy: serde_json::Value = serde_json::from_str(&original).unwrap();
    legacy["disciplines"] = json!(["Environment"]);
    legacy.as_object_mut().unwrap().remove("researchKeywords");
    let payload = legacy.to_string();
    c.execute("UPDATE opportunities SET payload=?1", [&payload])
        .unwrap();
    let result = catalogue(&c).unwrap();
    assert!(result.opportunities[0]
        .disciplines
        .contains(&"Neuroscience".into()));
    assert!(result.opportunities[0]
        .disciplines
        .contains(&"Artificial intelligence (AI)".into()));
    assert!(!result.opportunities[0]
        .disciplines
        .contains(&"Earth & environmental sciences".into()));
    assert_eq!(
        c.query_row("SELECT payload FROM opportunities", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        payload
    );
}
#[test]
fn source_keywords_are_retained_and_classified_without_eligibility_guessing() {
    let v = json!({"totalResults":1,"results":[{"language":"en","url":"https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/opportunities/topic-details/FIXTURE","metadata":{"type":["1"],"identifier":["FIXTURE"],"title":["Fixture open topic"],"callIdentifier":["FIXTURE-CALL"],"status":["31094502"],"keywords":["genomics","artificial intelligence"]}}]});
    let (mut gs, _) = parse_eu(&v).unwrap();
    let g = normalise(gs.remove(0)).unwrap();
    assert_eq!(g.research_keywords.len(), 2);
    assert!(g.disciplines.contains(&"Genetics & genomics".into()));
    assert!(g
        .disciplines
        .contains(&"Artificial intelligence (AI)".into()));
    assert!(g.eligibility.is_empty());
}
#[test]
fn research_taxonomy_is_complete_consistent_and_acyclic() {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../research-areas.json")).unwrap();
    let groups = v["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 13);
    let mut ids = std::collections::BTreeSet::new();
    let mut labels = std::collections::BTreeSet::new();
    let mut broader = std::collections::BTreeMap::new();
    let mut count = 0;
    for group in groups {
        for subject in std::iter::once(group).chain(group["children"].as_array().unwrap().iter()) {
            let id = subject["id"].as_str().unwrap();
            assert!(ids.insert(id));
            assert!(labels.insert(subject["label"].as_str().unwrap()));
            assert!(!subject["terms"].as_array().unwrap().is_empty());
            broader.insert(
                id,
                subject["broader"]
                    .as_array()
                    .map(|a| a.iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>())
                    .unwrap_or_default(),
            );
            count += 1;
        }
    }
    assert_eq!(count, 197);
    fn walk<'a>(
        id: &'a str,
        map: &std::collections::BTreeMap<&'a str, Vec<&'a str>>,
        path: &mut std::collections::BTreeSet<&'a str>,
    ) {
        assert!(path.insert(id), "Research taxonomy cycle");
        for parent in &map[id] {
            assert!(map.contains_key(parent));
            walk(parent, map, path);
        }
        path.remove(id);
    }
    for id in ids {
        walk(id, &broader, &mut std::collections::BTreeSet::new());
    }
}

#[test]
fn document_discovery_only_accepts_short_public_queries() {
    use grantorbit_funding::discovery::validate_query;
    assert_eq!(
        validate_query("  HORIZON-CL4-2027-01  ").unwrap(),
        "HORIZON-CL4-2027-01"
    );
    for value in [
        "ab",
        "https://localhost/private",
        "line one\nline two",
        &"x".repeat(201),
    ] {
        assert!(validate_query(value).is_err());
    }
}
#[test]
fn remembering_requires_recent_server_verified_candidates_and_deduplicates() {
    use grantorbit_funding::discovery::*;
    let mut c = db();
    let g = normalise(record()).unwrap();
    assert!(remember(&mut c, &g.id).is_err());
    c.execute(
        "INSERT INTO import_candidates(id,payload,fetched_at) VALUES(?1,?2,?3)",
        rusqlite::params![
            g.id,
            serde_json::to_string(&g).unwrap(),
            chrono::Utc::now().timestamp() - 86401
        ],
    )
    .unwrap();
    assert!(remember(&mut c, &g.id).is_err());
    c.execute(
        "UPDATE import_candidates SET fetched_at=?1",
        [chrono::Utc::now().timestamp()],
    )
    .unwrap();
    remember(&mut c, &g.id).unwrap();
    remember(&mut c, &g.id).unwrap();
    assert_eq!(remembered_count(&c).unwrap(), 1);
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 1);
    // Listing/snapshot refreshes cannot discard the durable remembered identifiers.
    upsert(&mut c, vec![record()]).unwrap();
    assert_eq!(remembered_count(&c).unwrap(), 1);
}
#[test]
fn remembered_candidate_cannot_inject_an_unofficial_url_and_keeps_source_details() {
    use grantorbit_funding::discovery::*;
    let mut c = db();
    let mut old = record();
    old.description = "Verified climate research".into();
    upsert(&mut c, vec![old]).unwrap();
    let mut g = normalise(record()).unwrap();
    c.execute(
        "INSERT INTO import_candidates(id,payload,fetched_at) VALUES(?1,?2,?3)",
        rusqlite::params![
            g.id,
            serde_json::to_string(&g).unwrap(),
            chrono::Utc::now().timestamp()
        ],
    )
    .unwrap();
    let remembered = remember(&mut c, &g.id).unwrap();
    assert_eq!(remembered.description, "Verified climate research");
    g.url = "https://evil.example/call".into();
    c.execute(
        "UPDATE import_candidates SET payload=?1",
        [serde_json::to_string(&g).unwrap()],
    )
    .unwrap();
    assert!(remember(&mut c, &g.id).is_err());
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 1);
}
#[test]
fn eu_discovery_uses_exact_structured_queries_not_ranking_only() {
    let query = discovery::eu_discovery_query("erc-2027-stg").unwrap();
    let clauses = &query["bool"]["must"][1]["bool"]["should"];
    assert_eq!(clauses[0]["terms"]["identifier"][1], "ERC-2027-STG");
    assert_eq!(clauses[1]["terms"]["title"][0], "erc-2027-stg");
    assert!(discovery::eu_discovery_query("https://localhost/a").is_err());
}

#[test]
fn delivered_catalogue_populates_a_fresh_database_offline_once() {
    let mut c = db();
    let added = seed::ensure_bundled(&mut c).unwrap();
    assert_eq!(added, 5658);
    let data = catalogue(&c).unwrap();
    assert_eq!(
        data.opportunities
            .iter()
            .filter(|g| has_call_year(g, 2026))
            .count(),
        4246
    );
    assert_eq!(
        data.bundled_catalogue_at.as_deref(),
        Some("2026-12-07T12:22:11.355075+00:00")
    );
    assert_eq!(
        data.opportunities
            .iter()
            .filter(|g| g.source_id == "grants-gov")
            .count(),
        3734
    );
    assert_eq!(
        data.opportunities
            .iter()
            .filter(|g| g.source_id == "eu-sedia")
            .count(),
        1924
    );
    assert!(
        data.runs.is_empty(),
        "Bundling records must not pretend a live sync succeeded"
    );
    assert_eq!(seed::ensure_bundled(&mut c).unwrap(), 0);
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 5658);
}
#[test]
fn bundled_calls_supplement_imports_without_overwriting_local_source_updates_or_preferences() {
    let mut c = db();
    let mut existing = record();
    existing.title = "More recently verified title".into();
    upsert(&mut c, vec![existing]).unwrap();
    set_pref(
        &c,
        "profile",
        r#"{"country":"DE","keywords":"climate","careerStage":""}"#,
    )
    .unwrap();
    let mut additional = record();
    additional.url = "https://www.grants.gov/search-results-detail/456".into();
    additional.external_id = "456".into();
    let snapshot = Snapshot {
        schema_version: 1,
        generated_at: "2026-12-07T12:00:00Z".into(),
        attribution: ATTRIBUTION.into(),
        opportunities: vec![record(), additional],
    };
    let count = seed::merge_bundled(&mut c, &serde_json::to_string(&snapshot).unwrap()).unwrap();
    assert_eq!(count, 1);
    let data = catalogue(&c).unwrap();
    assert_eq!(data.opportunities.len(), 2);
    assert!(data
        .opportunities
        .iter()
        .any(|g| g.title == "More recently verified title"));
    assert_eq!(data.profile.country, "DE");
    assert_eq!(data.profile.keywords, "climate");
}
#[test]
fn invalid_bundled_record_rejects_the_whole_bootstrap() {
    let mut c = db();
    let mut bad = record();
    bad.url = "https://unverified.example/call".into();
    let snapshot = Snapshot {
        schema_version: 1,
        generated_at: "2026-12-07T12:00:00Z".into(),
        attribution: ATTRIBUTION.into(),
        opportunities: vec![record(), bad],
    };
    assert!(seed::merge_bundled(&mut c, &serde_json::to_string(&snapshot).unwrap()).is_err());
    let data = catalogue(&c).unwrap();
    assert!(data.opportunities.is_empty());
    assert!(data.bundled_catalogue_at.is_none());
}
#[test]
fn copilot_selection_persists_and_rejects_missing_or_duplicate_calls() {
    let mut c = db();
    upsert(&mut c, vec![record()]).unwrap();
    let id = catalogue(&c).unwrap().opportunities[0].id.clone();
    set_pref(&c, "copilot_selection", &json!([id.clone()]).to_string()).unwrap();
    assert_eq!(catalogue(&c).unwrap().copilot_selection, vec![id.clone()]);
    assert!(set_pref(
        &c,
        "copilot_selection",
        &json!([id.clone(), id.clone()]).to_string()
    )
    .is_err());
    assert!(set_pref(
        &c,
        "copilot_selection",
        &json!(["not-in-catalogue"]).to_string()
    )
    .is_err());
    assert_eq!(catalogue(&c).unwrap().copilot_selection, vec![id]);
    set_pref(&c, "copilot_selection", "[]").unwrap();
    assert!(catalogue(&c).unwrap().copilot_selection.is_empty());
}
