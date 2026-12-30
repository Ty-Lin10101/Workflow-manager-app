use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{UpdateWorkflowInput, WorkflowWriter};
use crate::domain::entities::Workflow;

pub struct UpdateWorkflow {
    writer: Arc<dyn WorkflowWriter>,
}

impl UpdateWorkflow {
    pub fn new(writer: Arc<dyn WorkflowWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
        let _ = (&self.writer, id, input);
        unimplemented!("Phase 1 stub")
    }
}
