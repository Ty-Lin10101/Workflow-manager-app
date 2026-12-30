use crate::application::error::AppError;
use crate::application::ports::CategoryReader;
use crate::domain::entities::Category;
use crate::infra::db::connection::SharedConnection;
use crate::infra::db::util::{db_err, lock_connection};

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
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection
            .prepare("SELECT id, name FROM categories ORDER BY id ASC")
            .map_err(db_err)?;
        let categories = statement
            .query_map([], |row| {
                Ok(Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(categories)
    }
}
