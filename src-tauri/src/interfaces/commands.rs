use tauri::State;

use crate::application::error::{AppError, ErrorCode, ErrorDto};
use crate::application::ports::{
    CreateTaskInput, CreateWorkflowInput, UpdateTaskInput, UpdateWorkflowInput,
};
use crate::application::sorting::{TaskFilterSpec, TaskSortSpec};
use crate::interfaces::clearable::Clearable;
use crate::interfaces::dto::{CategoryDto, TaskDto, WorkflowDto};
use crate::interfaces::error::to_error_dto;
use crate::interfaces::state::AppState;

async fn run_blocking<T, F>(operation: F) -> Result<T, ErrorDto>
where
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|e| ErrorDto {
            code: ErrorCode::Internal,
            message: format!("background database task failed: {e}"),
        })?
        .map_err(to_error_dto)
}

#[tauri::command]
pub async fn list_workflows(state: State<'_, AppState>) -> Result<Vec<WorkflowDto>, ErrorDto> {
    let use_case = state.list_workflows.clone();
    run_blocking(move || use_case.handle())
        .await
        .map(|workflows| workflows.into_iter().map(WorkflowDto::from).collect())
}

#[tauri::command]
pub async fn create_workflow(
    state: State<'_, AppState>,
    name: String,
    color: Option<String>,
    position: Option<i64>,
) -> Result<WorkflowDto, ErrorDto> {
    let use_case = state.create_workflow.clone();
    let input = CreateWorkflowInput {
        name,
        color,
        position: position.unwrap_or(0),
    };
    run_blocking(move || use_case.handle(input))
        .await
        .map(WorkflowDto::from)
}

#[tauri::command]
pub async fn update_workflow(
    state: State<'_, AppState>,
    id: i64,
    name: Option<String>,
    color: Clearable<String>,
    position: Option<i64>,
) -> Result<WorkflowDto, ErrorDto> {
    let use_case = state.update_workflow.clone();
    let input = UpdateWorkflowInput {
        name,
        color: color.into(),
        position,
    };
    run_blocking(move || use_case.handle(id, input))
        .await
        .map(WorkflowDto::from)
}

#[tauri::command]
pub async fn delete_workflow(state: State<'_, AppState>, id: i64) -> Result<(), ErrorDto> {
    let use_case = state.delete_workflow.clone();
    run_blocking(move || use_case.handle(id)).await
}

#[tauri::command]
pub async fn list_tasks(
    state: State<'_, AppState>,
    workflow_id: i64,
    sort: TaskSortSpec,
    filter: TaskFilterSpec,
) -> Result<Vec<TaskDto>, ErrorDto> {
    let use_case = state.list_tasks.clone();
    run_blocking(move || use_case.handle(workflow_id, sort, filter))
        .await
        .map(|tasks| tasks.into_iter().map(TaskDto::from).collect())
}

#[tauri::command]
pub async fn create_task(
    state: State<'_, AppState>,
    workflow_id: i64,
    topic: String,
    description: Option<String>,
    due_at: Option<i64>,
    category_id: i64,
) -> Result<TaskDto, ErrorDto> {
    let use_case = state.create_task.clone();
    let input = CreateTaskInput {
        workflow_id,
        topic,
        description: description.unwrap_or_default(),
        due_at,
        category_id,
    };
    run_blocking(move || use_case.handle(input))
        .await
        .map(TaskDto::from)
}

#[tauri::command]
pub async fn update_task(
    state: State<'_, AppState>,
    id: i64,
    topic: Option<String>,
    description: Option<String>,
    due_at: Clearable<i64>,
    category_id: Option<i64>,
) -> Result<TaskDto, ErrorDto> {
    let use_case = state.update_task.clone();
    let input = UpdateTaskInput {
        topic,
        description,
        due_at: due_at.into(),
        category_id,
    };
    run_blocking(move || use_case.handle(id, input))
        .await
        .map(TaskDto::from)
}

#[tauri::command]
pub async fn set_task_completed(
    state: State<'_, AppState>,
    id: i64,
    is_completed: bool,
) -> Result<TaskDto, ErrorDto> {
    let use_case = state.set_task_completion.clone();
    run_blocking(move || use_case.handle(id, is_completed))
        .await
        .map(TaskDto::from)
}

#[tauri::command]
pub async fn delete_task(state: State<'_, AppState>, id: i64) -> Result<(), ErrorDto> {
    let use_case = state.delete_task.clone();
    run_blocking(move || use_case.handle(id)).await
}

#[tauri::command]
pub async fn list_categories(state: State<'_, AppState>) -> Result<Vec<CategoryDto>, ErrorDto> {
    let use_case = state.list_categories.clone();
    run_blocking(move || use_case.handle())
        .await
        .map(|categories| categories.into_iter().map(CategoryDto::from).collect())
}

#[tauri::command]
pub async fn vacuum_database(state: State<'_, AppState>) -> Result<(), ErrorDto> {
    let maintenance = state.maintenance.clone();
    run_blocking(move || maintenance.vacuum()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_blocking_maps_app_errors_to_error_dtos() {
        let outcome = tauri::async_runtime::block_on(run_blocking::<(), _>(|| {
            Err(AppError::NotFound("workflow 9".to_string()))
        }));
        let dto = outcome.expect_err("command should fail");
        assert_eq!(dto.code, ErrorCode::NotFound);
        assert_eq!(dto.message, "workflow 9");
    }

    #[test]
    fn run_blocking_maps_panics_to_internal_error() {
        let outcome = tauri::async_runtime::block_on(run_blocking::<(), _>(|| {
            panic!("blocking task panicked")
        }));
        let dto = outcome.expect_err("command should fail");
        assert_eq!(dto.code, ErrorCode::Internal);
    }
}
