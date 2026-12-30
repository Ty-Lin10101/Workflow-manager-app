use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{CreateWorkflowInput, WorkflowWriter};
use crate::domain::entities::Workflow;
use crate::domain::validation::validate_workflow_name;

pub struct CreateWorkflow {
    writer: Arc<dyn WorkflowWriter>,
}

impl CreateWorkflow {
    pub fn new(writer: Arc<dyn WorkflowWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
        validate_workflow_name(&input.name).map_err(AppError::Validation)?;
        self.writer.create(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockWorkflowRepo;
    use crate::application::ports::WorkflowReader;

    fn input(name: &str) -> CreateWorkflowInput {
        CreateWorkflowInput {
            name: name.to_string(),
            color: Some("#00aa88".to_string()),
            position: 2,
        }
    }

    #[test]
    fn handle_creates_workflow() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = CreateWorkflow::new(mock.clone());
        let created = use_case.handle(input("Inbox")).unwrap();
        assert_eq!(created.name, "Inbox");
        assert_eq!(created.color.as_deref(), Some("#00aa88"));
        assert_eq!(created.position, 2);
        assert_eq!(created.created_at, created.updated_at);
        assert_eq!(WorkflowReader::get(&*mock, created.id).unwrap(), created);
    }

    #[test]
    fn handle_rejects_empty_name() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = CreateWorkflow::new(mock.clone());
        assert!(matches!(
            use_case.handle(input("")),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn handle_rejects_whitespace_only_name() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = CreateWorkflow::new(mock.clone());
        assert!(matches!(
            use_case.handle(input("   ")),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn handle_rejects_overlong_name_but_accepts_boundary() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = CreateWorkflow::new(mock.clone());
        assert!(matches!(
            use_case.handle(input(&"x".repeat(101))),
            Err(AppError::Validation(_))
        ));
        assert!(use_case.handle(input(&"x".repeat(100))).is_ok());
    }

    #[test]
    fn handle_rejects_name_without_persisting() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = CreateWorkflow::new(mock.clone());
        assert!(use_case.handle(input("")).is_err());
        assert!(WorkflowReader::list(&*mock).unwrap().is_empty());
    }
}
