use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TaskSortField {
    #[serde(rename = "due_date")]
    DueDate,
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "status")]
    Status,
    #[serde(rename = "topic")]
    Topic,
    #[serde(rename = "created")]
    Created,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum SortDirection {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TaskStatusFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSortSpec {
    pub field: TaskSortField,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskFilterSpec {
    pub status: TaskStatusFilter,
    pub category_id: Option<i64>,
}
