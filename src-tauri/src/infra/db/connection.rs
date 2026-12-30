use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::application::error::AppError;

pub type SharedConnection = Arc<Mutex<Connection>>;

pub fn open_connection(database_path: &Path) -> Result<SharedConnection, AppError> {
    let _ = database_path;
    unimplemented!("Phase 1 stub")
}
