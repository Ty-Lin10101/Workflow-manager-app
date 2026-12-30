use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{UpdateWorkflowInput, WorkflowWriter};
use crate::domain::entities::Workflow;
use crate::domain::validation::validate_workflow_name;

pub struct UpdateWorkflow {
    writer: Arc<dyn WorkflowWriter>,
}

impl UpdateWorkflow {
    pub fn new(writer: Arc<dyn WorkflowWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
        if let Some(name) = &input.name {
            validate_workflow_name(name).map_err(AppError::Validation)?;
        }
        self.writer.update(id, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockWorkflowRepo;
    use crate::application::ports::{CreateWorkflowInput, WorkflowReader};
    use crate::application::use_cases::CreateWorkflow;

    fn seeded_workflow(mock: &Arc<MockWorkflowRepo>) -> Workflow {
        CreateWorkflow::new(mock.clone())
            .handle(CreateWorkflowInput {
                name: "Original".to_string(),
                color: Some("#123456".to_string()),
                position: 0,
            })
            .unwrap()
    }

    #[test]
    fn handle_renames_and_updates_metadata() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let seeded = seeded_workflow(&mock);
        let use_case = UpdateWorkflow::new(mock.clone());
        let updated = use_case
            .handle(
                seeded.id,
                UpdateWorkflowInput {
                    name: Some("Renamed".to_string()),
                    color: Some(None),
                    position: Some(7),
                },
            )
            .unwrap();
        assert_eq!(updated.name, "Renamed");
        assert_eq!(updated.color, None);
        assert_eq!(updated.position, 7);
        assert!(updated.updated_at > seeded.updated_at);
        assert_eq!(updated.created_at, seeded.created_at);
        assert_eq!(WorkflowReader::get(&*mock, seeded.id).unwrap(), updated);
    }

    #[test]
    fn handle_keeps_fields_when_none() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let seeded = seeded_workflow(&mock);
        let use_case = UpdateWorkflow::new(mock.clone());
        let updated = use_case
            .handle(
                seeded.id,
                UpdateWorkflowInput {
                    name: None,
                    color: None,
                    position: None,
                },
            )
            .unwrap();
        assert_eq!(updated.name, "Original");
        assert_eq!(updated.color.as_deref(), Some("#123456"));
        assert_eq!(updated.position, 0);
        assert!(updated.updated_at > seeded.updated_at);
    }

    #[test]
    fn handle_rejects_invalid_name_without_mutating() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let seeded = seeded_workflow(&mock);
        let use_case = UpdateWorkflow::new(mock.clone());
        assert!(matches!(
            use_case.handle(
                seeded.id,
                UpdateWorkflowInput {
                    name: Some("   ".to_string()),
                    color: None,
                    position: None,
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert_eq!(
            WorkflowReader::get(&*mock, seeded.id).unwrap().name,
            "Original"
        );
    }

    #[test]
    fn handle_rejects_overlong_name() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let seeded = seeded_workflow(&mock);
        let use_case = UpdateWorkflow::new(mock.clone());
        assert!(matches!(
            use_case.handle(
                seeded.id,
                UpdateWorkflowInput {
                    name: Some("y".repeat(101)),
                    color: None,
                    position: None,
                }
            ),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn handle_reports_missing_workflow() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = UpdateWorkflow::new(mock.clone());
        assert!(matches!(
            use_case.handle(
                999,
                UpdateWorkflowInput {
                    name: Some("Ghost".to_string()),
                    color: None,
                    position: None,
                }
            ),
            Err(AppError::NotFound(_))
        ));
    }
}
