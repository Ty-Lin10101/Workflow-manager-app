use crate::application::error::AppError;
use crate::application::sorting::{TaskFilterSpec, TaskSortSpec};
use crate::domain::entities::{Category, Task, Workflow};

#[derive(Debug, Clone)]
pub struct CreateWorkflowInput {
    pub name: String,
    pub color: Option<String>,
    pub position: i64,
}

#[derive(Debug, Clone)]
pub struct UpdateWorkflowInput {
    pub name: Option<String>,
    pub color: Option<Option<String>>,
    pub position: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct CreateTaskInput {
    pub workflow_id: i64,
    pub topic: String,
    pub description: String,
    pub due_at: Option<i64>,
    pub category_id: i64,
}

#[derive(Debug, Clone)]
pub struct UpdateTaskInput {
    pub topic: Option<String>,
    pub description: Option<String>,
    pub due_at: Option<Option<i64>>,
    pub category_id: Option<i64>,
}

pub trait WorkflowReader: Send + Sync {
    fn list(&self) -> Result<Vec<Workflow>, AppError>;
    fn get(&self, id: i64) -> Result<Workflow, AppError>;
}

pub trait WorkflowWriter: Send + Sync {
    fn create(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError>;
    fn update(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError>;
    fn delete(&self, id: i64) -> Result<(), AppError>;
}

pub trait TaskReader: Send + Sync {
    fn list_by_workflow(
        &self,
        workflow_id: i64,
        sort: TaskSortSpec,
        filter: TaskFilterSpec,
    ) -> Result<Vec<Task>, AppError>;
}

pub trait TaskWriter: Send + Sync {
    fn create(&self, input: CreateTaskInput) -> Result<Task, AppError>;
    fn update(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError>;
    fn set_completed(&self, id: i64, is_completed: bool) -> Result<Task, AppError>;
    fn delete(&self, id: i64) -> Result<(), AppError>;
}

pub trait CategoryReader: Send + Sync {
    fn list_categories(&self) -> Result<Vec<Category>, AppError>;
}

pub trait DatabaseMaintenance: Send + Sync {
    fn vacuum(&self) -> Result<(), AppError>;
}
