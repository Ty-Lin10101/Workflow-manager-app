use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{CreateWorkflowInput, WorkflowWriter};
use crate::domain::entities::Workflow;

pub struct CreateWorkflow {
    writer: Arc<dyn WorkflowWriter>,
}

impl CreateWorkflow {
    pub fn new(writer: Arc<dyn WorkflowWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
        let _ = (&self.writer, input);
        unimplemented!("Phase 1 stub")
    }
}
