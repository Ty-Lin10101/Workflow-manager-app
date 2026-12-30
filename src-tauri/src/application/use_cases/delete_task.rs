use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::TaskWriter;

pub struct DeleteTask {
    writer: Arc<dyn TaskWriter>,
}

impl DeleteTask {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64) -> Result<(), AppError> {
        self.writer.delete(id)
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

    fn seeded_task(mock: &Arc<MockTaskRepo>) -> i64 {
        CreateTask::new(mock.clone())
            .handle(CreateTaskInput {
                workflow_id: 1,
                topic: "Doomed".to_string(),
                description: String::new(),
                due_at: None,
                category_id: 1,
            })
            .unwrap()
            .id
    }

    fn remaining(mock: &Arc<MockTaskRepo>) -> usize {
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
        .len()
    }

    #[test]
    fn handle_deletes_task() {
        let mock = Arc::new(MockTaskRepo::new());
        let id = seeded_task(&mock);
        let use_case = DeleteTask::new(mock.clone());
        use_case.handle(id).unwrap();
        assert_eq!(remaining(&mock), 0);
    }

    #[test]
    fn handle_reports_missing_task() {
        let mock = Arc::new(MockTaskRepo::new());
        let use_case = DeleteTask::new(mock.clone());
        assert!(matches!(use_case.handle(999), Err(AppError::NotFound(_))));
    }
}
