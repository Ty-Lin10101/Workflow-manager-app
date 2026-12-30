use crate::application::error::AppError;
use crate::application::ports::{
    CategoryReader, CreateTaskInput, CreateWorkflowInput, DatabaseMaintenance, TaskReader,
    TaskWriter, UpdateTaskInput, UpdateWorkflowInput, WorkflowReader, WorkflowWriter,
};
use crate::application::sorting::{TaskFilterSpec, TaskSortSpec};
use crate::domain::entities::{Category, Task, Workflow};

pub struct MockWorkflowRepo;

impl WorkflowReader for MockWorkflowRepo {
    fn list(&self) -> Result<Vec<Workflow>, AppError> {
        unimplemented!("Phase 1 stub")
    }

    fn get(&self, id: i64) -> Result<Workflow, AppError> {
        let _ = id;
        unimplemented!("Phase 1 stub")
    }
}

impl WorkflowWriter for MockWorkflowRepo {
    fn create(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
        let _ = input;
        unimplemented!("Phase 1 stub")
    }

    fn update(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
        let _ = (id, input);
        unimplemented!("Phase 1 stub")
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let _ = id;
        unimplemented!("Phase 1 stub")
    }
}

pub struct MockTaskRepo;

impl TaskReader for MockTaskRepo {
    fn list_by_workflow(
        &self,
        workflow_id: i64,
        sort: TaskSortSpec,
        filter: TaskFilterSpec,
    ) -> Result<Vec<Task>, AppError> {
        let _ = (workflow_id, sort, filter);
        unimplemented!("Phase 1 stub")
    }
}

impl TaskWriter for MockTaskRepo {
    fn create(&self, input: CreateTaskInput) -> Result<Task, AppError> {
        let _ = input;
        unimplemented!("Phase 1 stub")
    }

    fn update(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
        let _ = (id, input);
        unimplemented!("Phase 1 stub")
    }

    fn set_completed(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
        let _ = (id, is_completed);
        unimplemented!("Phase 1 stub")
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let _ = id;
        unimplemented!("Phase 1 stub")
    }
}

pub struct MockCategoryRepo;

impl CategoryReader for MockCategoryRepo {
    fn list_categories(&self) -> Result<Vec<Category>, AppError> {
        unimplemented!("Phase 1 stub")
    }
}

pub struct MockMaintenance;

impl DatabaseMaintenance for MockMaintenance {
    fn vacuum(&self) -> Result<(), AppError> {
        unimplemented!("Phase 1 stub")
    }
}
