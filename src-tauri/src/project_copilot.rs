//! Explicit project links live in the private workspace DB, never the public catalogue.
use crate::{
    advisor::{self, Evidence},
    database::Database,
    error::CommandError,
    workspaces,
};
use rusqlite::params;
use std::{collections::BTreeSet, path::Path};

pub fn links(database: &Database, project_id: &str) -> Result<Vec<String>, CommandError> {
    workspaces::validate_owner(database, "project", project_id)?;
    let c = workspaces::lock(database)?;
    let mut q=c.prepare("SELECT opportunity_id FROM project_funding_links WHERE project_id=?1 ORDER BY opportunity_id")?;
    let rows = q
        .query_map([project_id], |r| r.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(rows)
}
pub fn set_links(
    database: &Database,
    project_id: &str,
    ids: Vec<String>,
    catalogue: &[grantorbit_funding::Opportunity],
) -> Result<(), CommandError> {
    workspaces::validate_owner(database, "project", project_id)?;
    if ids.len() > 5
        || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
        || ids.iter().any(|id| !catalogue.iter().any(|g| &g.id == id))
    {
        return Err(CommandError::new(
            "invalid_call_selection",
            "Select up to five distinct calls from the funding database.",
        ));
    }
    let mut c = workspaces::lock(database)?;
    let tx = c.transaction()?;
    tx.execute(
        "DELETE FROM project_funding_links WHERE project_id=?1",
        [project_id],
    )?;
    for id in ids {
        tx.execute(
            "INSERT INTO project_funding_links(project_id,opportunity_id) VALUES(?1,?2)",
            params![project_id, id],
        )?;
    }
    tx.commit()?;
    Ok(())
}
fn metadata(g: &grantorbit_funding::Opportunity) -> Evidence {
    // Keep the entire per-excerpt budget at 1,000 characters, like document evidence.
    let text=format!("OFFICIAL CALL METADATA ONLY — not the complete guidelines.\nOfficial URL: {}\nFetched: {}\nCall identifier: {}\nSource status: {}\nOpening: {:?}; deadline: {:?}; cutoffs: {:?}\nFunder country (not applicant eligibility): {}\nEligibility: {}\nSummary: {}",g.url,g.verified_at,g.external_id,g.status,g.opens,g.deadline,g.deadlines,g.country,g.eligibility,g.description);
    Evidence {
        document_id: format!("funding:{}", g.id),
        title: g.title.clone(),
        version: 0,
        ordinal: 0,
        kind: "Official call metadata".into(),
        content: text.chars().take(1000).collect(),
    }
}
pub fn combine(documents: Vec<Evidence>, calls: Vec<Evidence>) -> Vec<Evidence> {
    let mut result = calls.into_iter().take(5).collect::<Vec<_>>();
    let mut proposal = documents.iter().filter(|e| e.kind == "Proposal");
    let mut guidance = documents.iter().filter(|e| e.kind == "Grant guidance");
    while result.len() < 8 {
        let a = proposal.next();
        let b = guidance.next();
        if a.is_none() && b.is_none() {
            break;
        }
        if let Some(e) = a {
            result.push(e.clone());
        }
        if result.len() < 8 {
            if let Some(e) = b {
                result.push(e.clone());
            }
        }
    }
    result
}
pub fn evidence(
    database: &Database,
    path: &Path,
    project_id: &str,
    query: &str,
) -> Result<Vec<Evidence>, CommandError> {
    let docs = advisor::evidence(database, "project", project_id, query)?;
    let ids = links(database, project_id)?;
    if ids.is_empty() {
        return Ok(docs);
    }
    let c = grantorbit_funding::open(path)
        .map_err(|e| CommandError::new("funding_error", e.to_string()))?;
    let catalogue = grantorbit_funding::catalogue(&c)
        .map_err(|e| CommandError::new("funding_error", e.to_string()))?;
    let selected = catalogue
        .opportunities
        .iter()
        .filter(|g| ids.contains(&g.id))
        .map(metadata)
        .collect::<Vec<_>>();
    if selected.len() != ids.len() {
        return Err(CommandError::new(
            "missing_call",
            "A linked call is missing. Update this project's call selection before reviewing.",
        ));
    }
    Ok(combine(docs, selected))
}
pub fn require_comparison_sources(evidence: &[Evidence]) -> Result<(), CommandError> {
    if !evidence.iter().any(|e| e.kind == "Proposal")
        || !evidence
            .iter()
            .any(|e| matches!(e.kind.as_str(), "Grant guidance" | "Official call metadata"))
    {
        return Err(CommandError::new("missing_sources","Add prepared proposal text and explicitly link a funding call or a grant library with prepared guidance before reviewing."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn call(id: &str) -> grantorbit_funding::Opportunity {
        let (mut gs,_)=grantorbit_funding::parse_grants(&json!({"errorcode":0,"data":{"hitCount":1,"oppHits":[{"id":id,"title":format!("Fixture call {id}"),"agency":"Fixture funder","oppStatus":"posted","openDate":"01/01/2026","closeDate":"12/30/2026"}]}})).unwrap();
        grantorbit_funding::normalise(gs.remove(0)).unwrap()
    }
    fn db() -> Database {
        let d = Database::open(Path::new(":memory:")).unwrap();
        d.0.lock().unwrap().execute_batch("INSERT INTO proposal_projects(id,applicant_name,title) VALUES('p1','Alice','One'),('p2','Bob','Two'); INSERT INTO grant_knowledge_bases(id,name) VALUES('g1','Selected guide'),('g2','Unselected guide'); INSERT INTO project_grant_links(project_id,grant_knowledge_base_id) VALUES('p1','g1');").unwrap();
        d
    }
    fn doc(d: &Database, id: &str, project: Option<&str>, grant: Option<&str>) {
        let c = d.0.lock().unwrap();
        c.execute("INSERT INTO documents(id,proposal_project_id,grant_knowledge_base_id,title,document_type,source_kind,is_active) VALUES(?1,?2,?3,?1,'txt','file',1)",params![id,project,grant]).unwrap();
        c.execute("INSERT INTO document_versions(id,document_id,version_number,managed_file_name,sha256) VALUES(?1,?1,1,?1,?1)",[id]).unwrap();
        c.execute("INSERT INTO document_chunks(id,document_version_id,ordinal,content,content_sha256,vector_partition,embedding_model) VALUES(?1,?1,0,?1,?1,'test','none')",[id]).unwrap();
    }
    #[test]
    fn project_call_links_are_explicit_scoped_atomic_and_cascade() {
        let d = db();
        let a = call("123");
        let b = call("456");
        let calls = vec![a.clone(), b.clone()];
        set_links(&d, "p1", vec![a.id.clone()], &calls).unwrap();
        assert_eq!(links(&d, "p1").unwrap(), vec![a.id.clone()]);
        assert!(links(&d, "p2").unwrap().is_empty());
        assert!(set_links(&d, "p1", vec!["missing".into()], &calls).is_err());
        assert!(set_links(&d, "p1", vec![b.id.clone(), b.id.clone()], &calls).is_err());
        assert!(set_links(&d, "missing", vec![], &calls).is_err());
        assert_eq!(links(&d, "p1").unwrap(), vec![a.id]);
        d.0.lock()
            .unwrap()
            .execute("DELETE FROM proposal_projects WHERE id='p1'", [])
            .unwrap();
        let count: i64 =
            d.0.lock()
                .unwrap()
                .query_row("SELECT count(*) FROM project_funding_links", [], |r| {
                    r.get(0)
                })
                .unwrap();
        assert_eq!(count, 0);
    }
    #[test]
    fn project_evidence_uses_only_its_proposal_selected_guidance_and_linked_calls() {
        let d = db();
        doc(&d, "alice-proposal", Some("p1"), None);
        doc(&d, "bob-private", Some("p2"), None);
        doc(&d, "selected-guide", None, Some("g1"));
        doc(&d, "unselected-guide", None, Some("g2"));
        let a = call("123");
        let b = call("456");
        let calls = vec![a.clone(), b.clone()];
        let root = std::env::temp_dir().join(format!(
            "grantorbit-project-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("funding.db");
        let mut c = grantorbit_funding::open(&path).unwrap();
        grantorbit_funding::upsert(&mut c, calls.clone()).unwrap();
        grantorbit_funding::set_pref(&c, "copilot_selection", &json!([b.id]).to_string()).unwrap();
        set_links(&d, "p1", vec![a.id.clone()], &calls).unwrap();
        let e = evidence(&d, &path, "p1", "requirements").unwrap();
        require_comparison_sources(&e).unwrap();
        assert_eq!(e.len(), 3);
        assert!(e
            .iter()
            .any(|e| e.document_id == format!("funding:{}", a.id)));
        assert!(e
            .iter()
            .all(|e| !["bob-private", "unselected-guide"].contains(&e.document_id.as_str())));
        assert!(!e
            .iter()
            .any(|e| e.document_id == format!("funding:{}", b.id)));
        assert!(e
            .iter()
            .find(|e| e.kind == "Official call metadata")
            .unwrap()
            .content
            .contains("not the complete guidelines"));
        assert!(e.iter().all(|e| e.content.chars().count() <= 1000));
    }
    #[test]
    fn context_budget_balances_sources_and_missing_proposal_or_call_blocks_comparison() {
        let a = metadata(&call("123"));
        let mut p = a.clone();
        p.kind = "Proposal".into();
        let mut g = a.clone();
        g.kind = "Grant guidance".into();
        assert!(require_comparison_sources(std::slice::from_ref(&a)).is_err());
        assert!(require_comparison_sources(&[p.clone()]).is_err());
        require_comparison_sources(&[a.clone(), p.clone()]).unwrap();
        let combined = combine(
            vec![
                p.clone(),
                p.clone(),
                p.clone(),
                p,
                g.clone(),
                g.clone(),
                g.clone(),
                g,
            ],
            vec![a; 5],
        );
        assert_eq!(combined.len(), 8);
        assert_eq!(
            combined
                .iter()
                .filter(|e| e.kind == "Official call metadata")
                .count(),
            5
        );
        assert!(combined.iter().any(|e| e.kind == "Proposal"));
        assert!(combined.iter().any(|e| e.kind == "Grant guidance"));
    }
    #[test]
    fn migration_keeps_project_links_after_reopen() {
        let path = std::env::temp_dir().join(format!(
            "grantorbit-links-{}.db",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let a = call("123");
        {
            let d = Database::open(&path).unwrap();
            d.0.lock().unwrap().execute("INSERT INTO proposal_projects(id,applicant_name,title) VALUES('p','Alice','Project')",[]).unwrap();
            set_links(&d, "p", vec![a.id.clone()], std::slice::from_ref(&a)).unwrap();
        }
        let d = Database::open(&path).unwrap();
        assert_eq!(links(&d, "p").unwrap(), vec![a.id]);
    }
}
