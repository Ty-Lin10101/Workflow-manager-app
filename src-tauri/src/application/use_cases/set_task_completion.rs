use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::TaskWriter;
use crate::domain::entities::Task;

pub struct SetTaskCompletion {
    writer: Arc<dyn TaskWriter>,
}

impl SetTaskCompletion {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
        let _ = (&self.writer, id, is_completed);
        unimplemented!("Phase 1 stub")
    }
}
