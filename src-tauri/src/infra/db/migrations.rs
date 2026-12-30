use rusqlite::{params, Connection};

use crate::application::error::AppError;
use crate::infra::db::util::{db_err, now_millis};

struct Migration {
    version: i64,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    sql: r#"
CREATE TABLE workflows (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  color TEXT,
  position INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE TABLE categories (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE);
CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  workflow_id INTEGER NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
  topic TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  due_at INTEGER,
  category_id INTEGER NOT NULL REFERENCES categories(id),
  is_completed INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX idx_tasks_workflow ON tasks(workflow_id);
INSERT INTO categories (id, name) VALUES (1, 'General'), (2, 'Urgent'), (3, 'Deep Work'), (4, 'Admin'), (5, 'Personal');
"#,
}];

const BOOTSTRAP_SQL: &str =
    "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);";

pub fn run_migrations(connection: &Connection) -> Result<(), AppError> {
    connection.execute_batch(BOOTSTRAP_SQL).map_err(db_err)?;
    let current: i64 = connection
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    for migration in MIGRATIONS {
        if migration.version <= current {
            continue;
        }
        apply(connection, migration)?;
    }
    Ok(())
}

fn apply(connection: &Connection, migration: &Migration) -> Result<(), AppError> {
    connection
        .execute_batch("SAVEPOINT apply_migration;")
        .map_err(db_err)?;
    let result = connection.execute_batch(migration.sql).and_then(|_| {
        connection.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
            params![migration.version, now_millis()],
        )
    });
    match result {
        Ok(_) => connection
            .execute_batch("RELEASE apply_migration;")
            .map_err(db_err),
        Err(error) => {
            connection
                .execute_batch("ROLLBACK TO apply_migration; RELEASE apply_migration;")
                .map_err(db_err)?;
            Err(db_err(error))
        }
    }
}
