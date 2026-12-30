use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::{CreateTaskInput, TaskWriter};
use crate::domain::entities::Task;
use crate::domain::validation::{
    validate_due_at, validate_task_description, validate_task_topic,
};

pub struct CreateTask {
    writer: Arc<dyn TaskWriter>,
}

impl CreateTask {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, input: CreateTaskInput) -> Result<Task, AppError> {
        validate_task_topic(&input.topic).map_err(AppError::Validation)?;
        validate_task_description(&input.description).map_err(AppError::Validation)?;
        if let Some(due_at) = input.due_at {
            validate_due_at(due_at).map_err(AppError::Validation)?;
        }
        self.writer.create(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockTaskRepo;
    use crate::application::ports::TaskReader;
    use crate::application::sorting::{SortDirection, TaskFilterSpec, TaskSortField, TaskSortSpec, TaskStatusFilter};

    fn input(topic: &str) -> CreateTaskInput {
        CreateTaskInput {
            workflow_id: 1,
            topic: topic.to_string(),
            description: "Some details".to_string(),
            due_at: Some(1_750_000_000_000),
            category_id: 3,
        }
    }

    fn list_all(mock: &Arc<MockTaskRepo>) -> Vec<Task> {
        TaskReader::list_by_workflow(
            &**mock,
            1,
            TaskSortSpec {
                field: TaskSortField::Created,
                direction: SortDirection::Asc,
            },
            TaskFilterSpec {
                status: TaskStatusFilter::All,
                category_id: None,
            },
        )
        .unwrap()
    }

    #[test]
    fn handle_creates_task() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        let created = use_case.handle(input("Write spec")).unwrap();
        assert_eq!(created.topic, "Write spec");
        assert_eq!(created.description, "Some details");
        assert_eq!(created.due_at, Some(1_750_000_000_000));
        assert_eq!(created.category_id, 3);
        assert!(!created.is_completed);
        assert_eq!(created.created_at, created.updated_at);
        assert_eq!(list_all(&mock), vec![created.clone()]);
    }

    #[test]
    fn handle_rejects_empty_topic() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        assert!(matches!(
            use_case.handle(input("  ")),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn handle_rejects_overlong_topic_but_accepts_boundary() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        assert!(matches!(
            use_case.handle(input(&"t".repeat(201))),
            Err(AppError::Validation(_))
        ));
        assert!(use_case.handle(input(&"t".repeat(200))).is_ok());
    }

    #[test]
    fn handle_rejects_overlong_description() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        let mut bad = input("Write spec");
        bad.description = "d".repeat(5001);
        assert!(matches!(use_case.handle(bad), Err(AppError::Validation(_))));
    }

    #[test]
    fn handle_rejects_insane_due_at() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        for due_at in [0, -1, 253_402_300_800_000] {
            let mut bad = input("Write spec");
            bad.due_at = Some(due_at);
            assert!(matches!(use_case.handle(bad), Err(AppError::Validation(_))));
        }
    }

    #[test]
    fn handle_accepts_missing_due_at() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        let mut no_due = input("Write spec");
        no_due.due_at = None;
        assert!(use_case.handle(no_due).unwrap().due_at.is_none());
    }

    #[test]
    fn handle_rejects_input_without_persisting() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = CreateTask::new(mock.clone());
        assert!(use_case.handle(input("")).is_err());
        assert!(list_all(&mock).is_empty());
    }
}
