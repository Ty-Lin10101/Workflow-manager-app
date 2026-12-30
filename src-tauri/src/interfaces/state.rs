use std::sync::Arc;

use crate::application::ports::DatabaseMaintenance;
use crate::application::use_cases::{
    create_task::CreateTask, create_workflow::CreateWorkflow, delete_task::DeleteTask,
    delete_workflow::DeleteWorkflow, list_categories::ListCategories, list_tasks::ListTasks,
    list_workflows::ListWorkflows, set_task_completion::SetTaskCompletion,
    update_task::UpdateTask, update_workflow::UpdateWorkflow,
};
use crate::infra::db::connection::SharedConnection;
use crate::infra::db::repos::{
    category_repo::SqliteCategoryRepo, task_repo::SqliteTaskRepo,
    workflow_repo::SqliteWorkflowRepo,
};

pub struct AppState {
    pub connection: SharedConnection,
    pub workflow_repo: Arc<SqliteWorkflowRepo>,
    pub task_repo: Arc<SqliteTaskRepo>,
    pub category_repo: Arc<SqliteCategoryRepo>,
    pub maintenance: Arc<dyn DatabaseMaintenance>,
    pub list_workflows: Arc<ListWorkflows>,
    pub create_workflow: Arc<CreateWorkflow>,
    pub update_workflow: Arc<UpdateWorkflow>,
    pub delete_workflow: Arc<DeleteWorkflow>,
    pub list_tasks: Arc<ListTasks>,
    pub create_task: Arc<CreateTask>,
    pub update_task: Arc<UpdateTask>,
    pub set_task_completion: Arc<SetTaskCompletion>,
    pub delete_task: Arc<DeleteTask>,
    pub list_categories: Arc<ListCategories>,
}
