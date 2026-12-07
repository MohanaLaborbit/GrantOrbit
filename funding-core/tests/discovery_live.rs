//! Explicit opt-in checks against public official APIs, using an isolated temporary database.
use grantorbit_funding::{catalogue, discovery, open};
#[tokio::test]
#[ignore = "Requires network access to the two official public APIs"]
async fn official_document_lookup_remember_and_refresh() {
    let root = std::env::temp_dir().join(format!(
        "grantorbit-discovery-live-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("funding.db");
    for (source, query) in [
        ("grants-gov", "355824"),
        ("eu-sedia", "AGRIP-MULTI-2026-IM"),
    ] {
        let result = discovery::search(&path, source, query).await.unwrap();
        let g = result
            .candidates
            .iter()
            .find(|g| g.external_id == query)
            .expect("Exact public identifier should be returned by official API");
        println!(
            "{source}: {} verified matches; exact identifier {}",
            result.total, g.external_id
        );
        let mut c = open(&path).unwrap();
        discovery::remember(&mut c, &g.id).unwrap();
        discovery::remember(&mut c, &g.id).unwrap();
    }
    assert_eq!(
        discovery::search(&path, "eu-sedia", "GRANTORBIT-NO-SUCH-CALL-00000000")
            .await
            .unwrap()
            .total,
        0
    );
    let mut c = open(&path).unwrap();
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 2);
    assert_eq!(discovery::remembered_count(&c).unwrap(), 2);
    let runs = discovery::refresh_learned(&mut c, None).await.unwrap();
    for run in &runs {
        println!("{}: {} {}", run.source_id, run.status, run.message);
    }
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().all(|r| r.status == "success"));
    drop(c);
    let c = open(&path).unwrap();
    assert_eq!(catalogue(&c).unwrap().opportunities.len(), 2);
    println!("Isolated verification database: {}", path.display());
}
