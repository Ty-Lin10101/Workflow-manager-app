use crate::application::error::AppError;
use crate::application::ports::DatabaseMaintenance;
use crate::infra::db::connection::SharedConnection;
use crate::infra::db::util::lock_connection;
use crate::infra::db::vacuum::vacuum;

pub struct SqliteMaintenance {
    connection: SharedConnection,
}

impl SqliteMaintenance {
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

impl DatabaseMaintenance for SqliteMaintenance {
    fn vacuum(&self) -> Result<(), AppError> {
        let connection = lock_connection(&self.connection)?;
        vacuum(&connection)
    }
}
