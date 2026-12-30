use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{TaskWriter, UpdateTaskInput};
use crate::domain::entities::Task;
use crate::domain::validation::{
    validate_due_at, validate_task_description, validate_task_topic,
};

pub struct UpdateTask {
    writer: Arc<dyn TaskWriter>,
}

impl UpdateTask {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
        if let Some(topic) = &input.topic {
            validate_task_topic(topic).map_err(AppError::Validation)?;
        }
        if let Some(description) = &input.description {
            validate_task_description(description).map_err(AppError::Validation)?;
        }
        if let Some(Some(due_at)) = input.due_at {
            validate_due_at(due_at).map_err(AppError::Validation)?;
        }
        self.writer.update(id, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockTaskRepo;
    use crate::application::ports::{CreateTaskInput, TaskReader};
    use crate::application::sorting::{
        SortDirection, TaskFilterSpec, TaskSortField, TaskSortSpec, TaskStatusFilter,
    };
    use crate::application::use_cases::create_task::CreateTask;

    fn first_topic(mock: &Arc<MockTaskRepo>, workflow_id: i64) -> String {
        TaskReader::list_by_workflow(
            &**mock,
            workflow_id,
            TaskSortSpec {
                field: TaskSortField::Created,
                direction: SortDirection::Asc,
            },
            TaskFilterSpec {
                status: TaskStatusFilter::All,
                category_id: None,
            },
        )
        .unwrap()[0]
        .topic
        .clone()
    }

    fn seeded_task(mock: &Arc<MockTaskRepo>) -> Task {
        CreateTask::new(mock.clone())
            .handle(CreateTaskInput {
                workflow_id: 1,
                topic: "Original topic".to_string(),
                description: "Original description".to_string(),
                due_at: Some(1_750_000_000_000),
                category_id: 1,
            })
            .unwrap()
    }

    #[test]
    fn handle_updates_provided_fields_only() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = UpdateTask::new(mock.clone());
        let updated = use_case
            .handle(
                seeded.id,
                UpdateTaskInput {
                    topic: Some("Renamed topic".to_string()),
                    description: None,
                    due_at: None,
                    category_id: Some(4),
                },
            )
            .unwrap();
        assert_eq!(updated.topic, "Renamed topic");
        assert_eq!(updated.description, "Original description");
        assert_eq!(updated.due_at, Some(1_750_000_000_000));
        assert_eq!(updated.category_id, 4);
        assert!(updated.updated_at > seeded.updated_at);
    }

    #[test]
    fn handle_clears_due_date_when_some_none() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = UpdateTask::new(mock.clone());
        let updated = use_case
            .handle(
                seeded.id,
                UpdateTaskInput {
                    topic: None,
                    description: None,
                    due_at: Some(None),
                    category_id: None,
                },
            )
            .unwrap();
        assert_eq!(updated.due_at, None);
    }

    #[test]
    fn handle_sets_new_due_date() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = UpdateTask::new(mock.clone());
        let updated = use_case
            .handle(
                seeded.id,
                UpdateTaskInput {
                    topic: None,
                    description: None,
                    due_at: Some(Some(1_800_000_000_000)),
                    category_id: None,
                },
            )
            .unwrap();
        assert_eq!(updated.due_at, Some(1_800_000_000_000));
    }

    #[test]
    fn handle_rejects_invalid_topic_without_mutating() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = UpdateTask::new(mock.clone());
        assert!(matches!(
            use_case.handle(
                seeded.id,
                UpdateTaskInput {
                    topic: Some("".to_string()),
                    description: None,
                    due_at: None,
                    category_id: None,
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert_eq!(first_topic(&mock, seeded.workflow_id), "Original topic");
    }

    #[test]
    fn handle_rejects_invalid_description_and_due_at() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = UpdateTask::new(mock.clone());
        assert!(matches!(
            use_case.handle(
                seeded.id,
                UpdateTaskInput {
                    topic: None,
                    description: Some("d".repeat(5001)),
                    due_at: None,
                    category_id: None,
                }
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            use_case.handle(
                seeded.id,
                UpdateTaskInput {
                    topic: None,
                    description: None,
                    due_at: Some(Some(0)),
                    category_id: None,
                }
            ),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn handle_reports_missing_task() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = UpdateTask::new(mock.clone());
        assert!(matches!(
            use_case.handle(
                999,
                UpdateTaskInput {
                    topic: Some("Ghost".to_string()),
                    description: None,
                    due_at: None,
                    category_id: None,
                }
            ),
            Err(AppError::NotFound(_))
        ));
    }
}
