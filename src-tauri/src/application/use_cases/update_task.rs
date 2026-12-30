use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{TaskWriter, UpdateTaskInput};
use crate::domain::entities::Task;

pub struct UpdateTask {
    writer: Arc<dyn TaskWriter>,
}

impl UpdateTask {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
        let _ = (&self.writer, id, input);
        unimplemented!("Phase 1 stub")
    }
}
