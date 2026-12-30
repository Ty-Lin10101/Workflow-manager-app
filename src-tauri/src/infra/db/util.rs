use std::sync::MutexGuard;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

use crate::application::error::AppError;
use crate::infra::db::connection::SharedConnection;

pub(crate) fn db_err(error: rusqlite::Error) -> AppError {
    AppError::Db(error.to_string())
}

pub(crate) fn lock_connection(
    connection: &SharedConnection,
) -> Result<MutexGuard<'_, Connection>, AppError> {
    connection
        .lock()
        .map_err(|_| AppError::Internal("database connection lock poisoned".to_string()))
}

pub(crate) fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}
