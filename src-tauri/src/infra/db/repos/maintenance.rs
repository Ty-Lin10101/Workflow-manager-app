use crate::application::error::AppError;
use crate::application::ports::DatabaseMaintenance;
use crate::infra::db::connection::SharedConnection;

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
        let _ = &self.connection;
        unimplemented!("Phase 1 stub")
    }
}
