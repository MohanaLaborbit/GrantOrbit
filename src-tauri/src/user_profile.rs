//! Personal display details stay in the local workspace, independent of AI settings.
use crate::{database::Database, error::CommandError, workspaces};
use rusqlite::params;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserProfile {
    pub name: String,
    pub position: String,
    pub organization: String,
}
impl UserProfile {
    fn normalized(self) -> Result<Self, CommandError> {
        let value = Self {
            name: self.name.trim().into(),
            position: self.position.trim().into(),
            organization: self.organization.trim().into(),
        };
        for (field, text, limit) in [
            ("Name", &value.name, 150),
            ("Position", &value.position, 150),
            ("Organization", &value.organization, 250),
        ] {
            if text.chars().count() > limit || text.chars().any(char::is_control) {
                return Err(CommandError::new(
                    "invalid_profile",
                    format!("{field} must be a single line of up to {limit} characters."),
                ));
            }
        }
        Ok(value)
    }
}
pub fn load(database: &Database) -> Result<UserProfile, CommandError> {
    let c = workspaces::lock(database)?;
    let mut q=c.prepare("SELECT key,value FROM settings WHERE key IN ('user_name','user_position','user_organization')")?;
    let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut p = UserProfile::default();
    for row in rows {
        let (k, v) = row?;
        match k.as_str() {
            "user_name" => p.name = v,
            "user_position" => p.position = v,
            "user_organization" => p.organization = v,
            _ => {}
        }
    }
    Ok(p)
}
pub fn save(database: &Database, profile: UserProfile) -> Result<UserProfile, CommandError> {
    let p = profile.normalized()?;
    let mut c = workspaces::lock(database)?;
    let tx = c.transaction()?;
    for (k, v) in [
        ("user_name", &p.name),
        ("user_position", &p.position),
        ("user_organization", &p.organization),
    ] {
        tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_at=CURRENT_TIMESTAMP",params![k,v])?;
    }
    tx.commit()?;
    Ok(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_defaults_saves_and_reopens_without_changing_provider_settings() {
        let path = std::env::temp_dir().join(format!(
            "grantorbit-profile-{}.db",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let d = Database::open(&path).unwrap();
            assert_eq!(load(&d).unwrap(), UserProfile::default());
            d.0.lock()
                .unwrap()
                .execute(
                    "INSERT INTO settings(key,value) VALUES('ai_provider','ollama')",
                    [],
                )
                .unwrap();
            let saved = save(
                &d,
                UserProfile {
                    name: "  Ada Müller  ".into(),
                    position: " Research fellow ".into(),
                    organization: " University fixture ".into(),
                },
            )
            .unwrap();
            assert_eq!(saved.name, "Ada Müller");
        }
        let d = Database::open(&path).unwrap();
        let p = load(&d).unwrap();
        assert_eq!(p.position, "Research fellow");
        assert_eq!(p.organization, "University fixture");
        let provider: String =
            d.0.lock()
                .unwrap()
                .query_row(
                    "SELECT value FROM settings WHERE key='ai_provider'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
        assert_eq!(provider, "ollama");
    }
    #[test]
    fn invalid_profile_does_not_replace_saved_values_and_empty_fields_clear_them() {
        let d = Database::open(std::path::Path::new(":memory:")).unwrap();
        let valid = UserProfile {
            name: "Test user".into(),
            ..UserProfile::default()
        };
        save(&d, valid.clone()).unwrap();
        for p in [
            UserProfile {
                name: "x".repeat(151),
                ..UserProfile::default()
            },
            UserProfile {
                organization: "University\nInjected".into(),
                ..UserProfile::default()
            },
        ] {
            assert!(save(&d, p).is_err());
            assert_eq!(load(&d).unwrap(), valid);
        }
        save(&d, UserProfile::default()).unwrap();
        assert_eq!(load(&d).unwrap(), UserProfile::default());
    }
}
