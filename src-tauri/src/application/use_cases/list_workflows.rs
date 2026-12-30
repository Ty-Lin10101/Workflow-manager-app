use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::WorkflowReader;
use crate::domain::entities::Workflow;

pub struct ListWorkflows {
    reader: Arc<dyn WorkflowReader>,
}

impl ListWorkflows {
    pub fn new(reader: Arc<dyn WorkflowReader>) -> Self {
        Self { reader }
    }

    pub fn handle(&self) -> Result<Vec<Workflow>, AppError> {
        let _ = &self.reader;
        unimplemented!("Phase 1 stub")
    }
}
