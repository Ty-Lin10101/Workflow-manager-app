use rusqlite::Connection;

use crate::application::error::AppError;
use crate::infra::db::util::db_err;

pub fn vacuum(connection: &Connection) -> Result<(), AppError> {
    connection.execute_batch("VACUUM;").map_err(db_err)
}
