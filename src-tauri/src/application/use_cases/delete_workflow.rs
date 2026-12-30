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
        self.writer.delete(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockWorkflowRepo;
    use crate::application::ports::{CreateWorkflowInput, WorkflowReader};
    use crate::application::use_cases::create_workflow::CreateWorkflow;

    fn seeded_workflow(mock: &Arc<MockWorkflowRepo>) -> i64 {
        CreateWorkflow::new(mock.clone())
            .handle(CreateWorkflowInput {
                name: "Doomed".to_string(),
                color: None,
                position: 0,
            })
            .unwrap()
            .id
    }

    #[test]
    fn handle_deletes_workflow() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let id = seeded_workflow(&mock);
        let use_case = DeleteWorkflow::new(mock.clone());
        use_case.handle(id).unwrap();
        assert!(WorkflowReader::list(&*mock).unwrap().is_empty());
        assert!(matches!(
            WorkflowReader::get(&*mock, id),
            Err(AppError::NotFound(_))
        ));
    }

    #[test]
    fn handle_reports_missing_workflow() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = DeleteWorkflow::new(mock.clone());
        assert!(matches!(use_case.handle(999), Err(AppError::NotFound(_))));
    }
}
