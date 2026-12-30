use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::WorkflowWriter;

pub struct DeleteWorkflow {
    writer: Arc<dyn WorkflowWriter>,
}

impl DeleteWorkflow {
    pub fn new(writer: Arc<dyn WorkflowWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64) -> Result<(), AppError> {
        let _ = (&self.writer, id);
        unimplemented!("Phase 1 stub")
    }
}
