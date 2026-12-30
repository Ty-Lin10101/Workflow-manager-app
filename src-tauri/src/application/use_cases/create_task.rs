use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{CreateTaskInput, TaskWriter};
use crate::domain::entities::Task;

pub struct CreateTask {
    writer: Arc<dyn TaskWriter>,
}

impl CreateTask {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, input: CreateTaskInput) -> Result<Task, AppError> {
        let _ = (&self.writer, input);
        unimplemented!("Phase 1 stub")
    }
}
