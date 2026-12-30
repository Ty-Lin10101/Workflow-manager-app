use std::sync::Arc;

use crate::application::ports::DatabaseMaintenance;
use crate::application::use_cases::{
    create_task::CreateTask, create_workflow::CreateWorkflow, delete_task::DeleteTask,
    delete_workflow::DeleteWorkflow, list_categories::ListCategories, list_tasks::ListTasks,
    list_workflows::ListWorkflows, set_task_completion::SetTaskCompletion,
    update_task::UpdateTask, update_workflow::UpdateWorkflow,
};

pub struct AppState {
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
