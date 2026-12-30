use crate::application::error::ErrorDto;
use crate::application::sorting::{TaskFilterSpec, TaskSortSpec};
use crate::interfaces::dto::{CategoryDto, TaskDto, WorkflowDto};

#[tauri::command]
pub fn list_workflows() -> Result<Vec<WorkflowDto>, ErrorDto> {
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn create_workflow(
    name: String,
    color: Option<String>,
    position: Option<i64>,
) -> Result<WorkflowDto, ErrorDto> {
    let _ = (name, color, position);
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn update_workflow(
    id: i64,
    name: Option<String>,
    color: Option<Option<String>>,
    position: Option<i64>,
) -> Result<WorkflowDto, ErrorDto> {
    let _ = (id, name, color, position);
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn delete_workflow(id: i64) -> Result<(), ErrorDto> {
    let _ = id;
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn list_tasks(
    workflow_id: i64,
    sort: TaskSortSpec,
    filter: TaskFilterSpec,
) -> Result<Vec<TaskDto>, ErrorDto> {
    let _ = (workflow_id, sort, filter);
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn create_task(
    workflow_id: i64,
    topic: String,
    description: Option<String>,
    due_at: Option<i64>,
    category_id: i64,
) -> Result<TaskDto, ErrorDto> {
    let _ = (workflow_id, topic, description, due_at, category_id);
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn update_task(
    id: i64,
    topic: Option<String>,
    description: Option<String>,
    due_at: Option<Option<i64>>,
    category_id: Option<i64>,
) -> Result<TaskDto, ErrorDto> {
    let _ = (id, topic, description, due_at, category_id);
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn set_task_completed(id: i64, is_completed: bool) -> Result<TaskDto, ErrorDto> {
    let _ = (id, is_completed);
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn delete_task(id: i64) -> Result<(), ErrorDto> {
    let _ = id;
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn list_categories() -> Result<Vec<CategoryDto>, ErrorDto> {
    unimplemented!("Phase 1 stub")
}

#[tauri::command]
pub fn vacuum_database() -> Result<(), ErrorDto> {
    unimplemented!("Phase 1 stub")
}
