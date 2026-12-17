//! Key/value settings stored as JSON.

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};

/// Reads a setting. Returns `None` when it was never set.
pub fn get<T: DeserializeOwned>(conn: &Connection, key: &str) -> Result<Option<T>> {
    let raw: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .optional()?;
    raw.map(|json| {
        serde_json::from_str(&json)
            .map_err(|e| Error::Invalid(format!("setting {key} is not valid: {e}")))
    })
    .transpose()
}

/// Reads a setting, falling back to `default` when it was never set.
pub fn get_or<T: DeserializeOwned>(conn: &Connection, key: &str, default: T) -> Result<T> {
    Ok(get(conn, key)?.unwrap_or(default))
}

pub fn set<T: Serialize + ?Sized>(conn: &Connection, key: &str, value: &T) -> Result<()> {
    let json = serde_json::to_string(value)
        .map_err(|e| Error::Invalid(format!("setting {key} cannot be stored: {e}")))?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, json],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn round_trips_values_and_defaults() {
        let conn = open_in_memory().unwrap();
        assert_eq!(get::<bool>(&conn, "preferFlac").unwrap(), None);
        assert!(get_or(&conn, "preferFlac", true).unwrap());

        set(&conn, "preferFlac", &false).unwrap();
        assert_eq!(get::<bool>(&conn, "preferFlac").unwrap(), Some(false));
        set(&conn, "preferFlac", &true).unwrap();
        assert_eq!(get::<bool>(&conn, "preferFlac").unwrap(), Some(true));

        set(&conn, "motion", "system").unwrap();
        assert_eq!(
            get::<String>(&conn, "motion").unwrap().as_deref(),
            Some("system")
        );
    }

    #[test]
    fn wrong_type_is_an_error_not_a_panic() {
        let conn = open_in_memory().unwrap();
        set(&conn, "volume", "loud").unwrap();
        assert!(get::<f64>(&conn, "volume").is_err());
    }
}
