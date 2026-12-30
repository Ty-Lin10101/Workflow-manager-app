use crate::application::error::AppError;
use crate::application::ports::{CreateWorkflowInput, UpdateWorkflowInput, WorkflowReader, WorkflowWriter};
use crate::domain::entities::Workflow;
use crate::infra::db::connection::SharedConnection;

pub struct SqliteWorkflowRepo {
    connection: SharedConnection,
}

impl SqliteWorkflowRepo {
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

impl WorkflowReader for SqliteWorkflowRepo {
    fn list(&self) -> Result<Vec<Workflow>, AppError> {
        let _ = &self.connection;
        unimplemented!("Phase 1 stub")
    }

    fn get(&self, id: i64) -> Result<Workflow, AppError> {
        let _ = (&self.connection, id);
        unimplemented!("Phase 1 stub")
    }
}

impl WorkflowWriter for SqliteWorkflowRepo {
    fn create(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
        let _ = (&self.connection, input);
        unimplemented!("Phase 1 stub")
    }

    fn update(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
        let _ = (&self.connection, id, input);
        unimplemented!("Phase 1 stub")
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let _ = (&self.connection, id);
        unimplemented!("Phase 1 stub")
    }
}
