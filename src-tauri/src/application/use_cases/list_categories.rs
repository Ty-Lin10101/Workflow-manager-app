use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::CategoryReader;
use crate::domain::entities::Category;

pub struct ListCategories {
    reader: Arc<dyn CategoryReader>,
}

impl ListCategories {
    pub fn new(reader: Arc<dyn CategoryReader>) -> Self {
        Self { reader }
    }

    pub fn handle(&self) -> Result<Vec<Category>, AppError> {
        let _ = &self.reader;
        unimplemented!("Phase 1 stub")
    }
}
