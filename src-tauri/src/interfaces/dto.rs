use serde::Serialize;

use crate::domain::entities::{Category, Task, Workflow};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowDto {
    pub id: i64,
    pub name: String,
    pub color: Option<String>,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<Workflow> for WorkflowDto {
    fn from(value: Workflow) -> Self {
        Self {
            id: value.id,
            name: value.name,
            color: value.color,
            position: value.position,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    pub id: i64,
    pub workflow_id: i64,
    pub topic: String,
    pub description: String,
    pub due_at: Option<i64>,
    pub category_id: i64,
    pub is_completed: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<Task> for TaskDto {
    fn from(value: Task) -> Self {
        Self {
            id: value.id,
            workflow_id: value.workflow_id,
            topic: value.topic,
            description: value.description,
            due_at: value.due_at,
            category_id: value.category_id,
            is_completed: value.is_completed,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: i64,
    pub name: String,
}

impl From<Category> for CategoryDto {
    fn from(value: Category) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}
