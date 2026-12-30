pub mod application;
pub mod domain;
pub mod infra;
pub mod interfaces;

use interfaces::commands::{
    create_task, create_workflow, delete_task, delete_workflow, list_categories, list_tasks,
    list_workflows, set_task_completed, update_task, update_workflow, vacuum_database,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
