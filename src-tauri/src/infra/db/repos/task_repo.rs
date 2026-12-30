use rusqlite::types::ToSql;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};

use crate::application::error::AppError;
use crate::application::ports::{CreateTaskInput, TaskReader, TaskWriter, UpdateTaskInput};
use crate::application::sorting::{
    SortDirection, TaskFilterSpec, TaskSortField, TaskSortSpec, TaskStatusFilter,
};
use crate::domain::entities::Task;
use crate::infra::db::connection::SharedConnection;
use crate::infra::db::util::{db_err, lock_connection, now_millis};

pub struct SqliteTaskRepo {
    connection: SharedConnection,
}

impl SqliteTaskRepo {
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

const TASK_SELECT: &str = "SELECT t.id, t.workflow_id, t.topic, t.description, t.due_at, t.category_id, t.is_completed, t.created_at, t.updated_at FROM tasks t";

fn row_to_task(row: &Row) -> rusqlite::Result<Task> {
    let is_completed: i64 = row.get(6)?;
    Ok(Task {
        id: row.get(0)?,
        workflow_id: row.get(1)?,
        topic: row.get(2)?,
        description: row.get(3)?,
        due_at: row.get(4)?,
        category_id: row.get(5)?,
        is_completed: is_completed != 0,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

fn find_task(connection: &Connection, id: i64) -> Result<Task, AppError> {
    connection
        .query_row(
            "SELECT id, workflow_id, topic, description, due_at, category_id, is_completed, created_at, updated_at FROM tasks WHERE id = ?1",
            params![id],
            row_to_task,
        )
        .optional()
        .map_err(db_err)?
        .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))
}

fn order_clause(sort: TaskSortSpec) -> &'static str {
    match (sort.field, sort.direction) {
        (TaskSortField::DueDate, SortDirection::Asc) => "t.due_at IS NULL ASC, t.due_at ASC",
        (TaskSortField::DueDate, SortDirection::Desc) => "t.due_at IS NULL ASC, t.due_at DESC",
        (TaskSortField::Category, SortDirection::Asc) => "c.name ASC",
        (TaskSortField::Category, SortDirection::Desc) => "c.name DESC",
        (TaskSortField::Status, SortDirection::Asc) => "t.is_completed ASC",
        (TaskSortField::Status, SortDirection::Desc) => "t.is_completed DESC",
        (TaskSortField::Topic, SortDirection::Asc) => "LOWER(t.topic) ASC",
        (TaskSortField::Topic, SortDirection::Desc) => "LOWER(t.topic) DESC",
        (TaskSortField::Created, SortDirection::Asc) => "t.created_at ASC",
        (TaskSortField::Created, SortDirection::Desc) => "t.created_at DESC",
    }
}

impl TaskReader for SqliteTaskRepo {
    fn list_by_workflow(
        &self,
        workflow_id: i64,
        sort: TaskSortSpec,
        filter: TaskFilterSpec,
    ) -> Result<Vec<Task>, AppError> {
        let connection = lock_connection(&self.connection)?;
        let mut sql = String::from(TASK_SELECT);
        if matches!(sort.field, TaskSortField::Category) {
            sql.push_str(" JOIN categories c ON c.id = t.category_id");
        }
        sql.push_str(" WHERE t.workflow_id = ?1");
        let mut values: Vec<i64> = vec![workflow_id];
        match filter.status {
            TaskStatusFilter::All => {}
            TaskStatusFilter::Active => {
                sql.push_str(&format!(" AND t.is_completed = ?{}", values.len() + 1));
                values.push(0);
            }
            TaskStatusFilter::Completed => {
                sql.push_str(&format!(" AND t.is_completed = ?{}", values.len() + 1));
                values.push(1);
            }
        }
        if let Some(category_id) = filter.category_id {
            sql.push_str(&format!(" AND t.category_id = ?{}", values.len() + 1));
            values.push(category_id);
        }
        sql.push_str(" ORDER BY ");
        sql.push_str(order_clause(sort));
        sql.push_str(", t.id ASC");
        let mut statement = connection.prepare(sql.as_str()).map_err(db_err)?;
        let tasks = statement
            .query_map(params_from_iter(values.iter()), row_to_task)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(tasks)
    }
}

impl TaskWriter for SqliteTaskRepo {
    fn create(&self, input: CreateTaskInput) -> Result<Task, AppError> {
        let connection = lock_connection(&self.connection)?;
        let now = now_millis();
        connection
            .execute(
                "INSERT INTO tasks (workflow_id, topic, description, due_at, category_id, is_completed, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?6)",
                params![
                    input.workflow_id,
                    input.topic,
                    input.description,
                    input.due_at,
                    input.category_id,
                    now
                ],
            )
            .map_err(db_err)?;
        find_task(&connection, connection.last_insert_rowid())
    }

    fn update(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
        let connection = lock_connection(&self.connection)?;
        let mut assignments: Vec<String> = Vec::new();
        let mut values: Vec<Box<dyn ToSql>> = vec![Box::new(id)];
        if let Some(topic) = input.topic {
            assignments.push(format!("topic = ?{}", values.len() + 1));
            values.push(Box::new(topic));
        }
        if let Some(description) = input.description {
            assignments.push(format!("description = ?{}", values.len() + 1));
            values.push(Box::new(description));
        }
        match input.due_at {
            Some(Some(due_at)) => {
                assignments.push(format!("due_at = ?{}", values.len() + 1));
                values.push(Box::new(due_at));
            }
            Some(None) => assignments.push("due_at = NULL".to_string()),
            None => {}
        }
        if let Some(category_id) = input.category_id {
            assignments.push(format!("category_id = ?{}", values.len() + 1));
            values.push(Box::new(category_id));
        }
        if assignments.is_empty() {
            return find_task(&connection, id);
        }
        assignments.push(format!("updated_at = ?{}", values.len() + 1));
        values.push(Box::new(now_millis()));
        let sql = format!("UPDATE tasks SET {} WHERE id = ?1", assignments.join(", "));
        let changed = connection
            .execute(
                sql.as_str(),
                params_from_iter(values.iter().map(|value| &**value)),
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("task {id} not found")));
        }
        find_task(&connection, id)
    }

    fn set_completed(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
        let connection = lock_connection(&self.connection)?;
        let flag: i64 = if is_completed { 1 } else { 0 };
        let changed = connection
            .execute(
                "UPDATE tasks SET is_completed = ?1, updated_at = ?2 WHERE id = ?3",
                params![flag, now_millis(), id],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("task {id} not found")));
        }
        find_task(&connection, id)
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let connection = lock_connection(&self.connection)?;
        let deleted = connection
            .execute("DELETE FROM tasks WHERE id = ?1", params![id])
            .map_err(db_err)?;
        if deleted == 0 {
            return Err(AppError::NotFound(format!("task {id} not found")));
        }
        Ok(())
    }
}
