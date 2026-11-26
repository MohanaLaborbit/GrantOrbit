use crate::error::CommandError;
use crate::models::ApiKeyStatus;
use keyring::{Entry, Error as KeyringError};

const SERVICE: &str = "com.grantorbit.desktop.api-keys";

fn validate_provider(provider: &str) -> Result<(), CommandError> {
    if matches!(
        provider,
        "openai" | "anthropic" | "google" | "openai-compatible"
    ) {
        Ok(())
    } else {
        Err(CommandError::new(
            "invalid_ai_provider",
            "Choose a supported cloud AI provider.",
        ))
    }
}

fn entry(provider: &str) -> Result<Entry, CommandError> {
    validate_provider(provider)?;
    Entry::new(SERVICE, provider).map_err(|_| {
        CommandError::new(
            "keychain_unavailable",
            "GrantOrbit could not access the macOS Keychain.",
        )
    })
}

pub fn status(provider: &str) -> Result<ApiKeyStatus, CommandError> {
    let configured = match entry(provider)?.get_password() {
        Ok(secret) => !secret.trim().is_empty(),
        Err(KeyringError::NoEntry) => false,
        Err(_) => {
            return Err(CommandError::new(
                "keychain_error",
                "GrantOrbit could not read this credential from the macOS Keychain.",
            ))
        }
    };
    Ok(ApiKeyStatus {
        provider: provider.into(),
        configured,
    })
}

pub fn store(provider: &str, api_key: &str) -> Result<ApiKeyStatus, CommandError> {
    validate_provider(provider)?;
    if api_key.trim().len() < 8 {
        return Err(CommandError::new(
            "invalid_api_key",
            "Enter a valid API key with at least 8 characters.",
        ));
    }
    entry(provider)?.set_password(api_key.trim()).map_err(|_| {
        CommandError::new(
            "keychain_error",
            "GrantOrbit could not save the API key in the macOS Keychain.",
        )
    })?;
    Ok(ApiKeyStatus {
        provider: provider.into(),
        configured: true,
    })
}

pub fn remove(provider: &str) -> Result<ApiKeyStatus, CommandError> {
    match entry(provider)?.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(ApiKeyStatus {
            provider: provider.into(),
            configured: false,
        }),
        Err(_) => Err(CommandError::new(
            "keychain_error",
            "GrantOrbit could not remove the API key from the macOS Keychain.",
        )),
    }
}

// Secrets remain in the native process and are never returned to the web editor.
pub fn read(provider: &str) -> Result<String, CommandError> {
    entry(provider)?.get_password().map_err(|_| {
        CommandError::new(
            "missing_api_key",
            "Save your API key in Settings before using this provider.",
        )
    })
}
