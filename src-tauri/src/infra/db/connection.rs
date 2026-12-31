use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::application::error::AppError;
use crate::infra::db::util::db_err;

pub type SharedConnection = Arc<Mutex<Connection>>;

pub fn database_path(app_local_data_dir: &Path) -> PathBuf {
    app_local_data_dir.join("workflow-manager").join("app.db")
}

pub fn portable_data_dir(exe_dir: &Path) -> Option<PathBuf> {
    let candidate = exe_dir.join("data");
    if candidate.is_dir() {
        Some(candidate)
    } else {
        None
    }
}

pub fn resolve_database_path(exe_dir: Option<&Path>, app_local_data_dir: &Path) -> PathBuf {
    exe_dir
        .and_then(portable_data_dir)
        .map(|portable| portable.join("app.db"))
        .unwrap_or_else(|| database_path(app_local_data_dir))
}

pub fn open_connection(database_path: &Path) -> Result<SharedConnection, AppError> {
    if let Some(parent) = database_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            AppError::Internal(format!("failed to create database directory: {error}"))
        })?;
    }
    let connection = Connection::open(database_path).map_err(|error| {
        AppError::Db(format!(
            "failed to open database at {}: {error}",
            database_path.display()
        ))
    })?;
    apply_pragmas(&connection)?;
    Ok(Arc::new(Mutex::new(connection)))
}

fn apply_pragmas(connection: &Connection) -> Result<(), AppError> {
    let journal_mode: String = connection
        .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
        .map_err(db_err)?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(AppError::Internal(format!(
            "failed to enable WAL journal mode (active mode: {journal_mode})"
        )));
    }
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(db_err)?;
    let foreign_keys: i64 = connection
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .map_err(db_err)?;
    if foreign_keys != 1 {
        return Err(AppError::Internal(
            "failed to enable foreign key enforcement".to_string(),
        ));
    }
    Ok(())
}
