use crate::application::error::AppError;
use crate::application::ports::CategoryReader;
use crate::domain::entities::Category;
use crate::infra::db::connection::SharedConnection;

pub struct SqliteCategoryRepo {
    connection: SharedConnection,
}

impl SqliteCategoryRepo {
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

impl CategoryReader for SqliteCategoryRepo {
    fn list_categories(&self) -> Result<Vec<Category>, AppError> {
        let _ = &self.connection;
        unimplemented!("Phase 1 stub")
    }
}
