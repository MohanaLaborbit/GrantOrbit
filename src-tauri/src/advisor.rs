use crate::{
    database::Database,
    error::CommandError,
    models::{AppSettings, OllamaModel},
};
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRoute {
    pub model: String,
    pub task: String,
    pub reason: String,
    pub size_gb: f64,
}

pub fn route(
    models: &[OllamaModel],
    task: &str,
    settings: &AppSettings,
) -> Result<ModelRoute, CommandError> {
    task_instruction(task)?;
    let candidates: Vec<&OllamaModel> = models
        .iter()
        .filter(|model| {
            model.local
                && model.capabilities.iter().any(|cap| cap == "completion")
                && !["safeguard", "guard", "rerank"]
                    .iter()
                    .any(|kind| model.name.to_lowercase().contains(kind))
                && model.context_length.is_none_or(|length| length >= 8192)
                && model.size as f64 <= settings.model_budget_gb * 1_000_000_000.0
        })
        .collect();
    let deep = matches!(task, "review" | "compliance" | "gap");
    let model = if settings.model_selection == "manual" {
        candidates.iter().find(|model| Some(&model.name) == settings.chat_model.as_ref()).copied()
            .ok_or_else(|| CommandError::new("model_unavailable",
                "Your selected model is missing, is not a verified local chat model, has insufficient context, or exceeds the model size limit. Check AI settings."))?
    } else if deep {
        candidates
            .into_iter()
            .max_by_key(|model| {
                (
                    model.capabilities.iter().any(|cap| cap == "thinking"),
                    model.size,
                    &model.name,
                )
            })
            .ok_or_else(no_model)?
    } else {
        candidates
            .into_iter()
            .min_by_key(|model| (model.size, &model.name))
            .ok_or_else(no_model)?
    };
    let reason = if settings.model_selection == "manual" {
        "Your manually selected model.".to_string()
    } else if deep {
        "Review task: prefers a reasoning-capable model, then the largest eligible model within your size limit. This is a selection heuristic, not a quality benchmark.".into()
    } else {
        "Quick task: selects the smallest eligible local model within your size limit to reduce loading and response time.".into()
    };
    Ok(ModelRoute {
        model: model.name.clone(),
        task: task.into(),
        reason,
        size_gb: model.size as f64 / 1_000_000_000.0,
    })
}

fn no_model() -> CommandError {
    CommandError::new("no_suitable_model", "No verified local chat model fits your size limit and context requirement. Install a chat model in Ollama, refresh models, or raise the size limit in Settings.")
}

pub fn task_instruction(task: &str) -> Result<&'static str, CommandError> {
    match task {
        "question" => Ok("Answer the question using the supplied excerpts."),
        "summary" => Ok("Summarise the supplied excerpts with key points, dates and open questions."),
        "review" => Ok("Give a preliminary review: strengths, weaknesses, excellence, impact, implementation, missing evidence and priority revisions. Do not imply full-document coverage."),
        "compliance" => Ok("Produce a preliminary compliance checklist with requirement, evidence, status and next action. Use 'Requires human verification' wherever the excerpts are insufficient. Do not certify compliance."),
        "gap" => Ok("Compare the proposal excerpts with the selected grant excerpts. Identify missing or weak evidence and rank revision priorities. Distinguish absent from the excerpts from absent from the full proposal."),
        _ => Err(CommandError::new("invalid_task", "Choose a supported advisor task.")),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub document_id: String,
    pub title: String,
    pub version: i64,
    pub ordinal: i64,
    pub kind: String,
    pub content: String,
}

/// Scope is enforced in SQL before ranking: active latest versions only, no other applicant.
pub fn evidence(
    database: &Database,
    owner_type: &str,
    owner_id: &str,
    query: &str,
) -> Result<Vec<Evidence>, CommandError> {
    crate::workspaces::validate_owner(database, owner_type, owner_id)?;
    let connection = crate::workspaces::lock(database)?;
    let mut statement = connection.prepare(
        "SELECT d.id,d.title,v.version_number,c.ordinal,
         CASE WHEN d.proposal_project_id IS NULL THEN 'Grant guidance' ELSE 'Proposal' END,c.content
         FROM documents d JOIN document_versions v ON v.document_id=d.id
         JOIN document_chunks c ON c.document_version_id=v.id
         WHERE d.is_active=1 AND v.version_number=(SELECT MAX(version_number) FROM document_versions WHERE document_id=d.id)
         AND ((?1='grant' AND d.grant_knowledge_base_id=?2) OR
              (?1='project' AND (d.proposal_project_id=?2 OR d.grant_knowledge_base_id IN
                (SELECT grant_knowledge_base_id FROM project_grant_links WHERE project_id=?2))))
         ORDER BY d.id,c.ordinal")?;
    let words: Vec<String> = query
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| word.len() > 3)
        .map(str::to_lowercase)
        .collect();
    let rows = statement.query_map(params![owner_type, owner_id], |row| {
        Ok(Evidence {
            document_id: row.get(0)?,
            title: row.get(1)?,
            version: row.get(2)?,
            ordinal: row.get(3)?,
            kind: row.get(4)?,
            content: row.get(5)?,
        })
    })?;
    let mut ranked = Vec::new();
    for row in rows {
        let item = row?;
        let text = item.content.to_lowercase();
        let score = words
            .iter()
            .filter(|word| text.contains(word.as_str()))
            .count();
        ranked.push((score, item));
    }
    ranked.sort_by_key(|item| std::cmp::Reverse(item.0));
    // Balance the selected grant and proposal evidence. Cap each document to two chunks.
    let mut counts = std::collections::HashMap::<String, usize>::new();
    let mut result = Vec::new();
    for kind in ["Proposal", "Grant guidance"] {
        let limit = if owner_type == "grant" { 8 } else { 4 };
        let mut count = 0;
        for (_, item) in &ranked {
            if item.kind != kind || count >= limit {
                continue;
            }
            let used = counts.entry(item.document_id.clone()).or_default();
            if *used >= 2 {
                continue;
            }
            *used += 1;
            count += 1;
            let mut excerpt = item.clone();
            // Bound source context; the saved snapshot is exactly what the model receives.
            excerpt.content = excerpt.content.chars().take(1000).collect();
            result.push(excerpt);
        }
    }
    Ok(result)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub id: String,
    pub task: String,
    pub question: String,
    pub answer: String,
    pub model: String,
    pub routing_reason: String,
    pub evidence: Vec<Evidence>,
    pub created_at: String,
}

pub fn list(
    database: &Database,
    owner_type: &str,
    owner_id: &str,
) -> Result<Vec<Analysis>, CommandError> {
    crate::workspaces::validate_owner(database, owner_type, owner_id)?;
    let connection = crate::workspaces::lock(database)?;
    let mut statement = connection.prepare(
        "SELECT id,task,question,answer,model,routing_reason,evidence_json,created_at
        FROM advisor_analyses WHERE (?1='grant' AND grant_id=?2) OR (?1='project' AND project_id=?2)
        ORDER BY created_at DESC,rowid DESC",
    )?;
    let rows = statement.query_map(params![owner_type, owner_id], |row| {
        Ok(Analysis {
            id: row.get(0)?,
            task: row.get(1)?,
            question: row.get(2)?,
            answer: row.get(3)?,
            model: row.get(4)?,
            routing_reason: row.get(5)?,
            evidence: serde_json::from_str(&row.get::<_, String>(6)?).unwrap_or_default(),
            created_at: row.get(7)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn save(
    database: &Database,
    owner_type: &str,
    owner_id: &str,
    question: &str,
    answer: &str,
    route: ModelRoute,
    evidence: Vec<Evidence>,
) -> Result<Analysis, CommandError> {
    let id = crate::workspaces::new_id("analysis");
    let evidence_json = serde_json::to_string(&evidence)
        .map_err(|_| CommandError::new("save_failed", "Could not save the source excerpts."))?;
    let connection = crate::workspaces::lock(database)?;
    connection.execute("INSERT INTO advisor_analyses (id,grant_id,project_id,task,question,answer,model,routing_reason,evidence_json)
        VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)", params![id,
        (owner_type=="grant").then_some(owner_id), (owner_type=="project").then_some(owner_id),
        route.task, question, answer, route.model, route.reason, evidence_json])?;
    let created_at = connection.query_row(
        "SELECT created_at FROM advisor_analyses WHERE id=?1",
        params![id],
        |row| row.get(0),
    )?;
    Ok(Analysis {
        id,
        task: route.task,
        question: question.into(),
        answer: answer.into(),
        model: route.model,
        routing_reason: route.reason,
        evidence,
        created_at,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    id: String,
    title: String,
    kind: String,
    owner_id: String,
    owner_type: String,
    excerpt: String,
}

pub fn search(database: &Database, query: &str) -> Result<Vec<SearchResult>, CommandError> {
    let connection = crate::workspaces::lock(database)?;
    if query.trim().chars().count() < 2 {
        return Ok(Vec::new());
    }
    let pattern = format!(
        "%{}%",
        query
            .trim()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let mut statement = connection.prepare(
        "SELECT id,name,'Library',id,'grant',COALESCE(description,'') FROM grant_knowledge_bases
         WHERE name LIKE ?1 ESCAPE '\\' OR programme LIKE ?1 ESCAPE '\\' OR funder LIKE ?1 ESCAPE '\\'
         UNION ALL SELECT id,title,'Project',id,'project',applicant_name FROM proposal_projects
         WHERE title LIKE ?1 ESCAPE '\\' OR applicant_name LIKE ?1 ESCAPE '\\' OR acronym LIKE ?1 ESCAPE '\\'
         UNION ALL SELECT d.id,d.title,'Document',COALESCE(d.grant_knowledge_base_id,d.proposal_project_id),
         CASE WHEN d.grant_knowledge_base_id IS NULL THEN 'project' ELSE 'grant' END,COALESCE(d.category,'')
         FROM documents d WHERE d.title LIKE ?1 ESCAPE '\\' OR EXISTS
         (SELECT 1 FROM document_versions v JOIN document_sections s ON s.document_version_id=v.id
          WHERE v.document_id=d.id AND v.version_number=(SELECT MAX(version_number) FROM document_versions WHERE document_id=d.id)
          AND s.extracted_text LIKE ?1 ESCAPE '\\')
         UNION ALL SELECT id,question,'Analysis',COALESCE(grant_id,project_id),
         CASE WHEN grant_id IS NULL THEN 'project' ELSE 'grant' END,substr(answer,1,180)
         FROM advisor_analyses WHERE question LIKE ?1 ESCAPE '\\' OR answer LIKE ?1 ESCAPE '\\'
         LIMIT 60")?;
    let rows = statement.query_map(params![pattern], |row| {
        Ok(SearchResult {
            id: row.get(0)?,
            title: row.get(1)?,
            kind: row.get(2)?,
            owner_id: row.get(3)?,
            owner_type: row.get(4)?,
            excerpt: row.get(5)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentVersion {
    id: String,
    version: i64,
    created_at: String,
    text: String,
    byte_size: i64,
}

pub fn versions(database: &Database, id: &str) -> Result<Vec<DocumentVersion>, CommandError> {
    let connection = crate::workspaces::lock(database)?;
    let mut statement = connection.prepare("SELECT v.id,v.version_number,v.created_at,
        COALESCE((SELECT group_concat(extracted_text,char(10)) FROM document_sections WHERE document_version_id=v.id),''),
        v.byte_size FROM document_versions v WHERE v.document_id=?1 ORDER BY v.version_number DESC")?;
    let rows = statement.query_map(params![id], |row| {
        Ok(DocumentVersion {
            id: row.get(0)?,
            version: row.get(1)?,
            created_at: row.get(2)?,
            text: row.get(3)?,
            byte_size: row.get(4)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model(name: &str, gb: u64, caps: &[&str]) -> OllamaModel {
        OllamaModel {
            name: name.into(),
            size: gb * 1_000_000_000,
            modified_at: String::new(),
            family: None,
            capabilities: caps.iter().map(|x| x.to_string()).collect(),
            context_length: Some(32768),
            local: true,
        }
    }
    fn settings() -> AppSettings {
        serde_json::from_value(serde_json::json!({
            "setupComplete":true,"ollamaEndpoint":"http://localhost:11434",
            "chatModel":null,"embeddingModel":null,"storagePath":"","databasePath":"",
            "vectorDatabasePath":"","privacyMode":true,"theme":"system","aiProvider":"ollama",
            "cloudModel":null,"cloudApiBaseUrl":null,"modelSelection":"automatic","modelBudgetGb":12
        }))
        .unwrap()
    }
    #[test]
    fn routes_by_task_with_capability_and_size_limits() {
        let models = vec![
            model("fast", 2, &["completion"]),
            model("reasoning", 8, &["completion", "thinking"]),
            model("too-big", 40, &["completion", "thinking"]),
            model("embed", 1, &["embedding"]),
            model("safeguard", 10, &["completion", "thinking"]),
        ];
        assert_eq!(
            route(&models, "question", &settings()).unwrap().model,
            "fast"
        );
        assert_eq!(
            route(&models, "compliance", &settings()).unwrap().model,
            "reasoning"
        );
        let mut manual = settings();
        manual.model_selection = "manual".into();
        manual.chat_model = Some("missing".into());
        assert!(route(&models, "review", &manual).is_err());
    }
    #[test]
    fn rejects_remote_and_tiny_context_models() {
        let mut remote = model("remote", 1, &["completion"]);
        remote.local = false;
        let mut tiny = model("tiny", 1, &["completion"]);
        tiny.context_length = Some(2048);
        assert!(route(&[remote, tiny], "question", &settings()).is_err());
        assert!(route(&[], "unknown", &settings()).is_err());
    }

    #[test]
    fn evidence_is_latest_active_and_scoped_and_history_persists() {
        let database = Database::open(std::path::Path::new(":memory:")).unwrap();
        {
            let db = database.0.lock().unwrap();
            db.execute_batch("INSERT INTO grant_knowledge_bases(id,name) VALUES ('g1','Selected'),('g2','Unselected');
                INSERT INTO proposal_projects(id,applicant_name,title) VALUES ('p1','Alice','Research'),('p2','Bob','Private');
                INSERT INTO project_grant_links(project_id,grant_knowledge_base_id) VALUES ('p1','g1');").unwrap();
            for (id, grant, project, active) in [
                ("guidance", Some("g1"), None, 1),
                ("other_grant", Some("g2"), None, 1),
                ("proposal", None, Some("p1"), 1),
                ("private", None, Some("p2"), 1),
                ("inactive", None, Some("p1"), 0),
            ] {
                db.execute("INSERT INTO documents(id,grant_knowledge_base_id,proposal_project_id,title,document_type,source_kind,is_active)
                    VALUES (?1,?2,?3,?1,'txt','file',?4)",params![id,grant,project,active]).unwrap();
                for version in 1..=2 {
                    let vid = format!("{id}-{version}");
                    db.execute("INSERT INTO document_versions(id,document_id,version_number,managed_file_name,sha256) VALUES (?1,?2,?3,?1,?1)",params![vid,id,version]).unwrap();
                    db.execute("INSERT INTO document_chunks(id,document_version_id,ordinal,content,content_sha256,vector_partition,embedding_model)
                        VALUES (?1,?1,0,?1,?1,'test','none')",params![vid]).unwrap();
                }
            }
        }
        let sources = evidence(&database, "project", "p1", "research").unwrap();
        assert_eq!(sources.len(), 2);
        assert!(sources
            .iter()
            .all(|e| e.version == 2 && ["guidance", "proposal"].contains(&e.document_id.as_str())));
        assert_eq!(evidence(&database, "grant", "g2", "").unwrap().len(), 1);
        assert!(evidence(&database, "project", "missing", "").is_err());
        let route = route(
            &[model("local", 2, &["completion"])],
            "summary",
            &settings(),
        )
        .unwrap();
        save(
            &database,
            "project",
            "p1",
            "Summarise research",
            "Verified fixture answer",
            route,
            sources,
        )
        .unwrap();
        assert_eq!(
            list(&database, "project", "p1").unwrap()[0].evidence.len(),
            2
        );
        assert!(list(&database, "project", "p2").unwrap().is_empty());
        assert_eq!(search(&database, "Verified fixture").unwrap().len(), 1);
        assert!(search(&database, "%").unwrap().is_empty());
        assert_eq!(versions(&database, "proposal").unwrap()[0].version, 2);
    }

    #[test]
    #[ignore = "Requires a running local Ollama and an installed chat model; uses only synthetic text"]
    fn live_ollama_selection_and_answer() {
        tauri::async_runtime::block_on(async {
            let client = crate::ollama::OllamaClient::new().unwrap();
            let models = client.models("http://localhost:11434").await.unwrap();
            let route = route(&models, "question", &settings()).unwrap();
            let answer = client.answer("http://localhost:11434",&route.model,
                "Answer using only the supplied source. Cite [1].",
                "What is the application deadline? [1] Example grant applications close on 30 November 2027.").await.unwrap();
            assert!(
                answer.contains("2027"),
                "Expected the synthetic source date in the answer"
            );
            println!("Verified local generation with {}", route.model);
        });
    }
}
