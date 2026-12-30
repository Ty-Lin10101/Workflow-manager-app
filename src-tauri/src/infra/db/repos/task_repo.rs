use crate::application::error::AppError;
use crate::application::ports::{CreateTaskInput, TaskReader, TaskWriter, UpdateTaskInput};
use crate::application::sorting::{TaskFilterSpec, TaskSortSpec};
use crate::domain::entities::Task;
use crate::infra::db::connection::SharedConnection;

pub struct SqliteTaskRepo {
    connection: SharedConnection,
}

impl SqliteTaskRepo {
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

impl TaskReader for SqliteTaskRepo {
    fn list_by_workflow(
        &self,
        workflow_id: i64,
        sort: TaskSortSpec,
        filter: TaskFilterSpec,
    ) -> Result<Vec<Task>, AppError> {
        let _ = (&self.connection, workflow_id, sort, filter);
        unimplemented!("Phase 1 stub")
    }
}

impl TaskWriter for SqliteTaskRepo {
    fn create(&self, input: CreateTaskInput) -> Result<Task, AppError> {
        let _ = (&self.connection, input);
        unimplemented!("Phase 1 stub")
    }

    fn update(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
        let _ = (&self.connection, id, input);
        unimplemented!("Phase 1 stub")
    }

    fn set_completed(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
        let _ = (&self.connection, id, is_completed);
        unimplemented!("Phase 1 stub")
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let _ = (&self.connection, id);
        unimplemented!("Phase 1 stub")
    }
}
