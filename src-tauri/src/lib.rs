pub mod application;
pub mod domain;
pub mod infra;
pub mod interfaces;

use std::error::Error;
use std::sync::Arc;

use tauri::Manager;

use crate::application::error::AppError;
use crate::application::ports::DatabaseMaintenance;
use crate::application::use_cases::{
    create_task::CreateTask, create_workflow::CreateWorkflow, delete_task::DeleteTask,
    delete_workflow::DeleteWorkflow, list_categories::ListCategories, list_tasks::ListTasks,
    list_workflows::ListWorkflows, set_task_completion::SetTaskCompletion,
    update_task::UpdateTask, update_workflow::UpdateWorkflow,
};
use crate::infra::db::connection::{open_connection, resolve_database_path, SharedConnection};
use crate::infra::db::migrations::run_migrations;
use crate::infra::db::repos::{
    category_repo::SqliteCategoryRepo, maintenance::SqliteMaintenance, task_repo::SqliteTaskRepo,
    workflow_repo::SqliteWorkflowRepo,
};
use crate::interfaces::commands::{
    create_task, create_workflow, delete_task, delete_workflow, list_categories, list_tasks,
    list_workflows, set_task_completed, update_task, update_workflow, vacuum_database,
};
use crate::interfaces::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let state = initialize(app)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_workflows,
            create_workflow,
            update_workflow,
            delete_workflow,
            list_tasks,
            create_task,
            update_task,
            set_task_completed,
            delete_task,
            list_categories,
            vacuum_database
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn initialize(app: &tauri::App) -> Result<AppState, Box<dyn Error>> {
    let data_dir = app.path().app_local_data_dir()?;
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.to_path_buf()));
    let db_path = resolve_database_path(exe_dir.as_deref(), &data_dir);
    let connection = open_connection(&db_path)?;
    migrate(&connection)?;
    Ok(build_app_state(connection))
}

fn migrate(connection: &SharedConnection) -> Result<(), AppError> {
    let guard = connection
        .lock()
        .map_err(|e| AppError::Internal(format!("sqlite connection lock poisoned: {e}")))?;
    run_migrations(&guard)
}

fn build_app_state(connection: SharedConnection) -> AppState {
    let workflow_repo = Arc::new(SqliteWorkflowRepo::new(connection.clone()));
    let task_repo = Arc::new(SqliteTaskRepo::new(connection.clone()));
    let category_repo = Arc::new(SqliteCategoryRepo::new(connection.clone()));
    let maintenance: Arc<dyn DatabaseMaintenance> =
        Arc::new(SqliteMaintenance::new(connection.clone()));

    let list_workflows = Arc::new(ListWorkflows::new(workflow_repo.clone()));
    let create_workflow = Arc::new(CreateWorkflow::new(workflow_repo.clone()));
    let update_workflow = Arc::new(UpdateWorkflow::new(workflow_repo.clone()));
    let delete_workflow = Arc::new(DeleteWorkflow::new(workflow_repo.clone()));
    let list_tasks = Arc::new(ListTasks::new(task_repo.clone()));
    let create_task = Arc::new(CreateTask::new(task_repo.clone()));
    let update_task = Arc::new(UpdateTask::new(task_repo.clone()));
    let set_task_completion = Arc::new(SetTaskCompletion::new(task_repo.clone()));
    let delete_task = Arc::new(DeleteTask::new(task_repo.clone()));
    let list_categories = Arc::new(ListCategories::new(category_repo.clone()));

    AppState {
        maintenance,
        list_workflows,
        create_workflow,
        update_workflow,
        delete_workflow,
        list_tasks,
        create_task,
        update_task,
        set_task_completion,
        delete_task,
        list_categories,
    }
}
