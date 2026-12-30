use rusqlite::Connection;

use crate::application::error::AppError;

pub fn run_migrations(connection: &Connection) -> Result<(), AppError> {
    let _ = connection;
    unimplemented!("Phase 1 stub")
}
