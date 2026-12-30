use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::TaskWriter;
use crate::domain::entities::Task;

pub struct SetTaskCompletion {
    writer: Arc<dyn TaskWriter>,
}

impl SetTaskCompletion {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
        self.writer.set_completed(id, is_completed)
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

    fn seeded_task(mock: &Arc<MockTaskRepo>) -> Task {
        CreateTask::new(mock.clone())
            .handle(CreateTaskInput {
                workflow_id: 1,
                topic: "Toggle me".to_string(),
                description: String::new(),
                due_at: None,
                category_id: 1,
            })
            .unwrap()
    }

    #[test]
    fn handle_marks_task_complete() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = SetTaskCompletion::new(mock.clone());
        let completed = use_case.handle(seeded.id, true).unwrap();
        assert!(completed.is_completed);
        assert!(completed.updated_at > seeded.updated_at);
    }

    #[test]
    fn handle_unmarks_completed_task() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = SetTaskCompletion::new(mock.clone());
        use_case.handle(seeded.id, true).unwrap();
        let unmarked = use_case.handle(seeded.id, false).unwrap();
        assert!(!unmarked.is_completed);
    }

    #[test]
    fn handle_persists_state_through_reader() {
        let mock = Arc::new(MockTaskRepo::new());
        let seeded = seeded_task(&mock);
        let use_case = SetTaskCompletion::new(mock.clone());
        use_case.handle(seeded.id, true).unwrap();
        let listed = TaskReader::list_by_workflow(&*mock,
            1,
            TaskSortSpec {
                field: TaskSortField::Created,
                direction: SortDirection::Asc,
            },
            TaskFilterSpec {
                status: TaskStatusFilter::Completed,
                category_id: None,
            },
        )
        .unwrap();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].is_completed);
    }

    #[test]
    fn handle_reports_missing_task() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = SetTaskCompletion::new(mock.clone());
        assert!(matches!(
            use_case.handle(999, true),
            Err(AppError::NotFound(_))
        ));
    }
}
