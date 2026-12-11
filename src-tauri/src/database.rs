use crate::error::CommandError;
use crate::models::AppSettings;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct Database(pub Mutex<Connection>);

const INITIAL_MIGRATION: &str = include_str!("../migrations/0001_initial.sql");
const WORKSPACES_MIGRATION: &str = include_str!("../migrations/0002_workspaces.sql");

impl Database {
    pub fn open(path: &Path) -> Result<Self, CommandError> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "busy_timeout", 5000)?;

        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version < 1 {
            connection.execute_batch(INITIAL_MIGRATION)?;
            connection.pragma_update(None, "user_version", 1)?;
        }
        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version < 2 {
            connection.execute_batch(WORKSPACES_MIGRATION)?;
            connection.pragma_update(None, "user_version", 2)?;
        }
        if version < 3 {
            connection.execute_batch(include_str!("../migrations/0003_advisor.sql"))?;
        }
        if version < 4 {
            connection.execute_batch(include_str!("../migrations/0004_office.sql"))?;
        }
        if version < 5 {
            connection.execute_batch(include_str!("../migrations/0005_project_funding.sql"))?;
        }
        Ok(Self(Mutex::new(connection)))
    }

    pub fn settings(&self, defaults: AppSettings) -> Result<AppSettings, CommandError> {
        let connection = self
            .0
            .lock()
            .map_err(|_| CommandError::new("database_locked", "The local database is busy."))?;
        let mut statement = connection.prepare("SELECT key, value FROM settings")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut result = defaults;
        for row in rows {
            let (key, value) = row?;
            match key.as_str() {
                "setup_complete" => result.setup_complete = value == "true",
                "ollama_endpoint" => result.ollama_endpoint = value,
                "chat_model" => result.chat_model = nonempty(value),
                "embedding_model" => result.embedding_model = nonempty(value),
                "storage_path" => result.storage_path = value,
                "privacy_mode" => result.privacy_mode = value != "false",
                "theme" => result.theme = value,
                "ai_provider" => result.ai_provider = value,
                "cloud_model" => result.cloud_model = nonempty(value),
                "cloud_api_base_url" => result.cloud_api_base_url = nonempty(value),
                "local_api_base_url" => result.local_api_base_url = value,
                "local_model" => result.local_model = nonempty(value),
                "local_model_confirmed" => result.local_model_confirmed = value == "true",
                "model_selection" => result.model_selection = value,
                "model_budget_gb" => result.model_budget_gb = value.parse().unwrap_or(12.0),
                "cloud_risk_accepted" => result.cloud_risk_accepted = value == "true",
                _ => {}
            }
        }
        Ok(result)
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), CommandError> {
        let mut connection = self
            .0
            .lock()
            .map_err(|_| CommandError::new("database_locked", "The local database is busy."))?;
        let transaction = connection.transaction()?;
        let values = [
            ("local_api_base_url", settings.local_api_base_url.clone()),
            ("local_model", settings.local_model.clone().unwrap_or_default()),
            ("local_model_confirmed", settings.local_model_confirmed.to_string()),
            ("setup_complete", settings.setup_complete.to_string()),
            ("ollama_endpoint", settings.ollama_endpoint.clone()),
            (
                "chat_model",
                settings.chat_model.clone().unwrap_or_default(),
            ),
            (
                "embedding_model",
                settings.embedding_model.clone().unwrap_or_default(),
            ),
            ("storage_path", settings.storage_path.clone()),
            ("privacy_mode", settings.privacy_mode.to_string()),
            ("theme", settings.theme.clone()),
            ("ai_provider", settings.ai_provider.clone()),
            (
                "cloud_risk_accepted",
                settings.cloud_risk_accepted.to_string(),
            ),
            ("model_selection", settings.model_selection.clone()),
            ("model_budget_gb", settings.model_budget_gb.to_string()),
            (
                "cloud_model",
                settings.cloud_model.clone().unwrap_or_default(),
            ),
            (
                "cloud_api_base_url",
                settings.cloud_api_base_url.clone().unwrap_or_default(),
            ),
        ];
        for (key, value) in values {
            transaction.execute(
                "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, CURRENT_TIMESTAMP) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = CURRENT_TIMESTAMP",
                params![key, value],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }
}

fn nonempty(value: String) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upgrades_v2_without_losing_existing_projects() {
        let path = std::env::temp_dir().join(crate::workspaces::new_id("grantorbit_migration"));
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch(INITIAL_MIGRATION).unwrap();
        connection.execute_batch(WORKSPACES_MIGRATION).unwrap();
        connection.execute("INSERT INTO proposal_projects(id,applicant_name,title) VALUES ('existing','Applicant','Retained')",[]).unwrap();
        drop(connection);
        let database = Database::open(&path).unwrap();
        {
            let connection = database.0.lock().unwrap();
            assert_eq!(
                connection
                    .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                5
            );
            assert_eq!(
                connection
                    .query_row(
                        "SELECT title FROM proposal_projects WHERE id='existing'",
                        [],
                        |r| r.get::<_, String>(0)
                    )
                    .unwrap(),
                "Retained"
            );
        }
        drop(database);
        let reopened = Database::open(&path).unwrap();
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }
}
