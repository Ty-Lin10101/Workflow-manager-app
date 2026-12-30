use rusqlite::types::ToSql;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};

use crate::application::error::AppError;
use crate::application::ports::{
    CreateWorkflowInput, UpdateWorkflowInput, WorkflowReader, WorkflowWriter,
};
use crate::domain::entities::Workflow;
use crate::infra::db::connection::SharedConnection;
use crate::infra::db::util::{db_err, lock_connection, now_millis};

pub struct SqliteWorkflowRepo {
    connection: SharedConnection,
}

impl SqliteWorkflowRepo {
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }
}

fn row_to_workflow(row: &Row) -> rusqlite::Result<Workflow> {
    Ok(Workflow {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        position: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
    })
}

fn find_workflow(connection: &Connection, id: i64) -> Result<Workflow, AppError> {
    connection
        .query_row(
            "SELECT id, name, color, position, created_at, updated_at FROM workflows WHERE id = ?1",
            params![id],
            row_to_workflow,
        )
        .optional()
        .map_err(db_err)?
        .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))
}

impl WorkflowReader for SqliteWorkflowRepo {
    fn list(&self) -> Result<Vec<Workflow>, AppError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection
            .prepare("SELECT id, name, color, position, created_at, updated_at FROM workflows ORDER BY position ASC, id ASC")
            .map_err(db_err)?;
        let workflows = statement
            .query_map([], row_to_workflow)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(workflows)
    }

    fn get(&self, id: i64) -> Result<Workflow, AppError> {
        let connection = lock_connection(&self.connection)?;
        find_workflow(&connection, id)
    }
}

impl WorkflowWriter for SqliteWorkflowRepo {
    fn create(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
        let connection = lock_connection(&self.connection)?;
        let now = now_millis();
        connection
            .execute(
                "INSERT INTO workflows (name, color, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
                params![input.name, input.color, input.position, now],
            )
            .map_err(db_err)?;
        find_workflow(&connection, connection.last_insert_rowid())
    }

    fn update(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
        let connection = lock_connection(&self.connection)?;
        let mut assignments: Vec<String> = Vec::new();
        let mut values: Vec<Box<dyn ToSql>> = vec![Box::new(id)];
        if let Some(name) = input.name {
            assignments.push(format!("name = ?{}", values.len() + 1));
            values.push(Box::new(name));
        }
        match input.color {
            Some(Some(color)) => {
                assignments.push(format!("color = ?{}", values.len() + 1));
                values.push(Box::new(color));
            }
            Some(None) => assignments.push("color = NULL".to_string()),
            None => {}
        }
        if let Some(position) = input.position {
            assignments.push(format!("position = ?{}", values.len() + 1));
            values.push(Box::new(position));
        }
        if assignments.is_empty() {
            return find_workflow(&connection, id);
        }
        assignments.push(format!("updated_at = ?{}", values.len() + 1));
        values.push(Box::new(now_millis()));
        let sql = format!(
            "UPDATE workflows SET {} WHERE id = ?1",
            assignments.join(", ")
        );
        let changed = connection
            .execute(
                sql.as_str(),
                params_from_iter(values.iter().map(|value| &**value)),
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err(AppError::NotFound(format!("workflow {id} not found")));
        }
        find_workflow(&connection, id)
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction().map_err(db_err)?;
        let deleted = transaction
            .execute("DELETE FROM workflows WHERE id = ?1", params![id])
            .map_err(db_err)?;
        if deleted == 0 {
            return Err(AppError::NotFound(format!("workflow {id} not found")));
        }
        transaction.commit().map_err(db_err)?;
        Ok(())
    }
}
