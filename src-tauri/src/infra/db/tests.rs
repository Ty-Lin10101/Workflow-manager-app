use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use rusqlite::params;

use crate::application::error::AppError;
use crate::application::ports::{
    CategoryReader, CreateTaskInput, CreateWorkflowInput, DatabaseMaintenance, TaskReader,
    TaskWriter, UpdateTaskInput, UpdateWorkflowInput, WorkflowReader, WorkflowWriter,
};
use crate::application::sorting::{
    SortDirection, TaskFilterSpec, TaskSortField, TaskSortSpec, TaskStatusFilter,
};
use crate::domain::entities::{Task, Workflow};
use crate::infra::db::connection::{
    database_path, open_connection, portable_data_dir, resolve_database_path, SharedConnection,
};
use crate::infra::db::migrations::run_migrations;
use crate::infra::db::repos::category_repo::SqliteCategoryRepo;
use crate::infra::db::repos::maintenance::SqliteMaintenance;
use crate::infra::db::repos::task_repo::SqliteTaskRepo;
use crate::infra::db::repos::workflow_repo::SqliteWorkflowRepo;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let unique = format!(
            "wf-manager-db-test-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        Self(std::env::temp_dir().join(unique))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn test_db(tag: &str) -> (TempDir, SharedConnection) {
    let dir = TempDir::new(tag);
    let connection = open_connection(&dir.0.join("app.db")).expect("open test database");
    {
        let conn = connection.lock().expect("lock connection");
        run_migrations(&conn).expect("run migrations");
    }
    (dir, Arc::clone(&connection))
}

fn sort(field: TaskSortField, direction: SortDirection) -> TaskSortSpec {
    TaskSortSpec { field, direction }
}

fn filter(status: TaskStatusFilter, category_id: Option<i64>) -> TaskFilterSpec {
    TaskFilterSpec { status, category_id }
}

fn topic_refs(tasks: &[Task]) -> Vec<&str> {
    tasks.iter().map(|task| task.topic.as_str()).collect()
}

fn create_workflow(repo: &SqliteWorkflowRepo, name: &str) -> Workflow {
    repo.create(CreateWorkflowInput {
        name: name.to_string(),
        color: None,
        position: 0,
    })
    .expect("create workflow")
}

fn create_task(
    repo: &SqliteTaskRepo,
    workflow_id: i64,
    topic: &str,
    due_at: Option<i64>,
    category_id: i64,
    is_completed: bool,
) -> Task {
    let task = repo
        .create(CreateTaskInput {
            workflow_id,
            topic: topic.to_string(),
            description: format!("description for {topic}"),
            due_at,
            category_id,
        })
        .expect("create task");
    if is_completed {
        repo.set_completed(task.id, true).expect("complete task")
    } else {
        task
    }
}

fn set_task_column(connection: &SharedConnection, task_id: i64, column: &str, value: i64) {
    let conn = connection.lock().expect("lock connection");
    let sql = format!("UPDATE tasks SET {column} = ?1 WHERE id = ?2");
    conn.execute(sql.as_str(), params![value, task_id])
        .expect("set task column");
}

fn seed_sort_fixture(
    connection: &SharedConnection,
    workflows: &SqliteWorkflowRepo,
    tasks: &SqliteTaskRepo,
) -> (Workflow, Vec<Task>) {
    let workflow = create_workflow(workflows, "Sorts");
    let fixture = vec![
        create_task(tasks, workflow.id, "apple", Some(300), 1, false),
        create_task(tasks, workflow.id, "Banana", Some(100), 4, true),
        create_task(tasks, workflow.id, "cherry", None, 3, false),
        create_task(tasks, workflow.id, "Date", Some(200), 5, false),
        create_task(tasks, workflow.id, "Egg", None, 2, true),
    ];
    for (index, task) in fixture.iter().enumerate() {
        set_task_column(connection, task.id, "created_at", 500 - (index as i64) * 100);
    }
    (workflow, fixture)
}

#[test]
fn connection_enables_wal_and_foreign_keys() {
    let (_dir, connection) = test_db("pragmas");
    let conn = connection.lock().expect("lock connection");
    let journal_mode: String = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("journal mode");
    assert_eq!(journal_mode.to_ascii_lowercase(), "wal");
    let foreign_keys: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("foreign keys");
    assert_eq!(foreign_keys, 1);
}

#[test]
fn database_path_is_nested_under_base_dir() {
    let base = Path::new("C:/Users/example/AppData/Local");
    assert_eq!(
        database_path(base),
        base.join("workflow-manager").join("app.db")
    );
}

#[test]
fn portable_data_dir_returns_dir_when_present() {
    let exe_dir = TempDir::new("portable-exe");
    let portable = exe_dir.0.join("data");
    std::fs::create_dir_all(&portable).expect("create portable data dir");
    assert_eq!(portable_data_dir(&exe_dir.0), Some(portable));
}

#[test]
fn resolve_database_path_prefers_portable_dir_when_present() {
    let exe_dir = TempDir::new("portable-resolve");
    std::fs::create_dir_all(exe_dir.0.join("data")).expect("create portable data dir");
    let appdata = TempDir::new("portable-resolve-appdata");
    assert_eq!(
        resolve_database_path(Some(&exe_dir.0), &appdata.0),
        exe_dir.0.join("data").join("app.db")
    );
}

#[test]
fn resolve_database_path_falls_back_without_data_dir() {
    let exe_dir = TempDir::new("portable-missing");
    let appdata = TempDir::new("portable-missing-appdata");
    assert_eq!(
        resolve_database_path(Some(&exe_dir.0), &appdata.0),
        database_path(&appdata.0)
    );
}

#[test]
fn resolve_database_path_falls_back_when_exe_dir_is_none() {
    let appdata = TempDir::new("portable-none-appdata");
    assert_eq!(
        resolve_database_path(None, &appdata.0),
        database_path(&appdata.0)
    );
}

#[test]
fn resolve_database_path_falls_back_when_data_is_a_file() {
    let exe_dir = TempDir::new("portable-file");
    std::fs::create_dir_all(&exe_dir.0).expect("create exe dir");
    std::fs::write(exe_dir.0.join("data"), b"not a directory").expect("write data file");
    let appdata = TempDir::new("portable-file-appdata");
    assert_eq!(
        resolve_database_path(Some(&exe_dir.0), &appdata.0),
        database_path(&appdata.0)
    );
}

#[test]
fn migrations_apply_once_and_are_idempotent() {
    let (_dir, connection) = test_db("idempotent");
    let conn = connection.lock().expect("lock connection");
    run_migrations(&conn).expect("rerun migrations");
    let versions: Vec<i64> = conn
        .prepare("SELECT version FROM schema_migrations")
        .expect("prepare versions")
        .query_map([], |row| row.get(0))
        .expect("query versions")
        .collect::<Result<Vec<_>, _>>()
        .expect("collect versions");
    assert_eq!(versions, vec![1]);
    let names: Vec<String> = conn
        .prepare("SELECT name FROM categories ORDER BY id ASC")
        .expect("prepare names")
        .query_map([], |row| row.get(0))
        .expect("query names")
        .collect::<Result<Vec<_>, _>>()
        .expect("collect names");
    assert_eq!(
        names,
        vec![
            "General".to_string(),
            "Urgent".to_string(),
            "Deep Work".to_string(),
            "Admin".to_string(),
            "Personal".to_string()
        ]
    );
}

#[test]
fn categories_are_seeded_in_id_order() {
    let (_dir, connection) = test_db("categories");
    let repo = SqliteCategoryRepo::new(Arc::clone(&connection));
    let categories = repo.list_categories().expect("list categories");
    let pairs: Vec<(i64, &str)> = categories
        .iter()
        .map(|category| (category.id, category.name.as_str()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            (1, "General"),
            (2, "Urgent"),
            (3, "Deep Work"),
            (4, "Admin"),
            (5, "Personal")
        ]
    );
}

#[test]
fn workflow_crud_roundtrip() {
    let (_dir, connection) = test_db("workflow-crud");
    let repo = SqliteWorkflowRepo::new(Arc::clone(&connection));

    let created = repo
        .create(CreateWorkflowInput {
            name: "Inbox".to_string(),
            color: Some("#ff5733".to_string()),
            position: 2,
        })
        .expect("create workflow");
    assert_eq!(created.name, "Inbox");
    assert_eq!(created.color.as_deref(), Some("#ff5733"));
    assert_eq!(created.position, 2);
    assert!(created.created_at > 0);
    assert!(created.updated_at >= created.created_at);

    let fetched = repo.get(created.id).expect("get workflow");
    assert_eq!(fetched, created);

    let unchanged = repo
        .update(
            created.id,
            UpdateWorkflowInput {
                name: None,
                color: None,
                position: None,
            },
        )
        .expect("noop update");
    assert_eq!(unchanged, created);

    let updated = repo
        .update(
            created.id,
            UpdateWorkflowInput {
                name: Some("Renamed".to_string()),
                color: Some(None),
                position: Some(7),
            },
        )
        .expect("update workflow");
    assert_eq!(updated.name, "Renamed");
    assert_eq!(updated.color, None);
    assert_eq!(updated.position, 7);
    assert!(updated.updated_at >= created.updated_at);

    let listed = repo.list().expect("list workflows");
    assert_eq!(listed, vec![updated.clone()]);

    let second = repo
        .create(CreateWorkflowInput {
            name: "First".to_string(),
            color: None,
            position: 0,
        })
        .expect("create second workflow");
    let ordered = repo.list().expect("list ordered");
    assert_eq!(
        ordered.iter().map(|w| w.id).collect::<Vec<_>>(),
        vec![second.id, updated.id]
    );

    assert!(matches!(
        repo.get(999).expect_err("missing workflow"),
        AppError::NotFound(_)
    ));
    assert!(matches!(
        repo.update(
            999,
            UpdateWorkflowInput {
                name: Some("Ghost".to_string()),
                color: None,
                position: None
            }
        )
        .expect_err("update missing workflow"),
        AppError::NotFound(_)
    ));
    assert!(matches!(
        repo.delete(999).expect_err("delete missing workflow"),
        AppError::NotFound(_)
    ));

    repo.delete(updated.id).expect("delete workflow");
    let remaining = repo.list().expect("list after delete");
    assert_eq!(
        remaining.iter().map(|w| w.id).collect::<Vec<_>>(),
        vec![second.id]
    );
}

#[test]
fn deleting_workflow_cascades_to_tasks() {
    let (_dir, connection) = test_db("cascade");
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    let first = create_workflow(&workflows, "First");
    let second = create_workflow(&workflows, "Second");
    create_task(&tasks, first.id, "a1", Some(10), 1, false);
    create_task(&tasks, first.id, "a2", None, 2, true);
    create_task(&tasks, second.id, "b1", Some(20), 3, false);

    workflows.delete(first.id).expect("delete workflow");

    let first_tasks = tasks
        .list_by_workflow(
            first.id,
            sort(TaskSortField::Created, SortDirection::Asc),
            filter(TaskStatusFilter::All, None),
        )
        .expect("list first workflow tasks");
    assert!(first_tasks.is_empty());

    let second_tasks = tasks
        .list_by_workflow(
            second.id,
            sort(TaskSortField::Created, SortDirection::Asc),
            filter(TaskStatusFilter::All, None),
        )
        .expect("list second workflow tasks");
    assert_eq!(topic_refs(&second_tasks), vec!["b1"]);

    let conn = connection.lock().expect("lock connection");
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM tasks WHERE workflow_id = ?1",
            params![first.id],
            |row| row.get(0),
        )
        .expect("count remaining tasks");
    assert_eq!(count, 0);
}

#[test]
fn task_crud_roundtrip() {
    let (_dir, connection) = test_db("task-crud");
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    let workflow = create_workflow(&workflows, "Tasks");

    let created = tasks
        .create(CreateTaskInput {
            workflow_id: workflow.id,
            topic: "Write spec".to_string(),
            description: "Initial draft".to_string(),
            due_at: Some(1000),
            category_id: 2,
        })
        .expect("create task");
    assert_eq!(created.workflow_id, workflow.id);
    assert_eq!(created.topic, "Write spec");
    assert_eq!(created.description, "Initial draft");
    assert_eq!(created.due_at, Some(1000));
    assert_eq!(created.category_id, 2);
    assert!(!created.is_completed);
    assert!(created.created_at > 0);

    set_task_column(&connection, created.id, "updated_at", 1);
    let updated = tasks
        .update(
            created.id,
            UpdateTaskInput {
                topic: Some("Write spec v2".to_string()),
                description: None,
                due_at: Some(Some(2000)),
                category_id: Some(3),
            },
        )
        .expect("update task");
    assert_eq!(updated.topic, "Write spec v2");
    assert_eq!(updated.description, "Initial draft");
    assert_eq!(updated.due_at, Some(2000));
    assert_eq!(updated.category_id, 3);
    assert!(updated.updated_at > 1);

    let unchanged = tasks
        .update(
            created.id,
            UpdateTaskInput {
                topic: None,
                description: None,
                due_at: None,
                category_id: None,
            },
        )
        .expect("noop update task");
    assert_eq!(unchanged, updated);

    let cleared = tasks
        .update(
            created.id,
            UpdateTaskInput {
                topic: None,
                description: None,
                due_at: Some(None),
                category_id: None,
            },
        )
        .expect("clear due date");
    assert_eq!(cleared.due_at, None);

    set_task_column(&connection, created.id, "updated_at", 1);
    let completed = tasks
        .set_completed(created.id, true)
        .expect("complete task");
    assert!(completed.is_completed);
    assert!(completed.updated_at > 1);

    let reopened = tasks
        .set_completed(created.id, false)
        .expect("reopen task");
    assert!(!reopened.is_completed);
    assert!(reopened.updated_at >= completed.updated_at);

    tasks.delete(created.id).expect("delete task");
    assert!(tasks
        .list_by_workflow(
            workflow.id,
            sort(TaskSortField::Created, SortDirection::Asc),
            filter(TaskStatusFilter::All, None)
        )
        .expect("list tasks")
        .is_empty());
    assert!(matches!(
        tasks.delete(created.id).expect_err("delete missing task"),
        AppError::NotFound(_)
    ));
    assert!(matches!(
        tasks.update(
            999,
            UpdateTaskInput {
                topic: Some("Ghost".to_string()),
                description: None,
                due_at: None,
                category_id: None
            }
        )
        .expect_err("update missing task"),
        AppError::NotFound(_)
    ));
}

#[test]
fn all_sort_fields_both_directions_match_contract() {
    let (_dir, connection) = test_db("sorts");
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    let (workflow, _fixture) = seed_sort_fixture(&connection, &workflows, &tasks);
    let cases: Vec<(TaskSortSpec, Vec<&str>)> = vec![
        (
            sort(TaskSortField::DueDate, SortDirection::Asc),
            vec!["Banana", "Date", "apple", "cherry", "Egg"],
        ),
        (
            sort(TaskSortField::DueDate, SortDirection::Desc),
            vec!["apple", "Date", "Banana", "cherry", "Egg"],
        ),
        (
            sort(TaskSortField::Category, SortDirection::Asc),
            vec!["Banana", "cherry", "apple", "Date", "Egg"],
        ),
        (
            sort(TaskSortField::Category, SortDirection::Desc),
            vec!["Egg", "Date", "apple", "cherry", "Banana"],
        ),
        (
            sort(TaskSortField::Status, SortDirection::Asc),
            vec!["apple", "cherry", "Date", "Banana", "Egg"],
        ),
        (
            sort(TaskSortField::Status, SortDirection::Desc),
            vec!["Banana", "Egg", "apple", "cherry", "Date"],
        ),
        (
            sort(TaskSortField::Topic, SortDirection::Asc),
            vec!["apple", "Banana", "cherry", "Date", "Egg"],
        ),
        (
            sort(TaskSortField::Topic, SortDirection::Desc),
            vec!["Egg", "Date", "cherry", "Banana", "apple"],
        ),
        (
            sort(TaskSortField::Created, SortDirection::Asc),
            vec!["Egg", "Date", "cherry", "Banana", "apple"],
        ),
        (
            sort(TaskSortField::Created, SortDirection::Desc),
            vec!["apple", "Banana", "cherry", "Date", "Egg"],
        ),
    ];
    for (spec, expected) in cases {
        let listed = tasks
            .list_by_workflow(workflow.id, spec, filter(TaskStatusFilter::All, None))
            .expect("list sorted tasks");
        assert_eq!(topic_refs(&listed), expected, "sort {:?}", spec);
    }
}

#[test]
fn status_and_category_filters_combine_with_sort() {
    let (_dir, connection) = test_db("filters");
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    let (workflow, _) = seed_sort_fixture(&connection, &workflows, &tasks);
    let by_topic = sort(TaskSortField::Topic, SortDirection::Asc);
    let cases: Vec<(TaskFilterSpec, TaskSortSpec, Vec<&str>)> = vec![
        (
            filter(TaskStatusFilter::All, None),
            sort(TaskSortField::Created, SortDirection::Asc),
            vec!["Egg", "Date", "cherry", "Banana", "apple"],
        ),
        (
            filter(TaskStatusFilter::Active, None),
            by_topic,
            vec!["apple", "cherry", "Date"],
        ),
        (
            filter(TaskStatusFilter::Completed, None),
            by_topic,
            vec!["Banana", "Egg"],
        ),
        (
            filter(TaskStatusFilter::All, Some(4)),
            by_topic,
            vec!["Banana"],
        ),
        (
            filter(TaskStatusFilter::Active, Some(4)),
            by_topic,
            vec![],
        ),
        (
            filter(TaskStatusFilter::Completed, Some(4)),
            by_topic,
            vec!["Banana"],
        ),
        (
            filter(TaskStatusFilter::All, Some(3)),
            by_topic,
            vec!["cherry"],
        ),
        (
            filter(TaskStatusFilter::All, Some(999)),
            by_topic,
            vec![],
        ),
        (
            filter(TaskStatusFilter::Active, None),
            sort(TaskSortField::DueDate, SortDirection::Asc),
            vec!["Date", "apple", "cherry"],
        ),
    ];
    for (task_filter, task_sort, expected) in cases {
        let listed = tasks
            .list_by_workflow(workflow.id, task_sort, task_filter.clone())
            .expect("list filtered tasks");
        assert_eq!(topic_refs(&listed), expected, "filter {:?}", task_filter);
    }
}

#[test]
fn foreign_keys_are_enforced() {
    let (_dir, connection) = test_db("foreign-keys");
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    let workflow = create_workflow(&workflows, "FK");

    assert!(matches!(
        tasks
            .create(CreateTaskInput {
                workflow_id: 999,
                topic: "orphan".to_string(),
                description: String::new(),
                due_at: None,
                category_id: 1
            })
            .expect_err("task with missing workflow"),
        AppError::Db(_)
    ));
    assert!(matches!(
        tasks
            .create(CreateTaskInput {
                workflow_id: workflow.id,
                topic: "bad category".to_string(),
                description: String::new(),
                due_at: None,
                category_id: 999
            })
            .expect_err("task with missing category"),
        AppError::Db(_)
    ));

    let task = create_task(&tasks, workflow.id, "valid", None, 1, false);
    assert!(matches!(
        tasks.update(
            task.id,
            UpdateTaskInput {
                topic: None,
                description: None,
                due_at: None,
                category_id: Some(999)
            }
        )
        .expect_err("update to missing category"),
        AppError::Db(_)
    ));
    assert_eq!(
        tasks
            .list_by_workflow(
                workflow.id,
                sort(TaskSortField::Created, SortDirection::Asc),
                filter(TaskStatusFilter::All, None)
            )
            .expect("list tasks")
            .len(),
        1
    );
}

#[test]
fn vacuum_succeeds_and_database_stays_usable() {
    let (_dir, connection) = test_db("vacuum");
    let maintenance = SqliteMaintenance::new(Arc::clone(&connection));
    maintenance.vacuum().expect("vacuum empty database");

    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    let workflow = create_workflow(&workflows, "Vacuum");
    for index in 0..25 {
        tasks
            .create(CreateTaskInput {
                workflow_id: workflow.id,
                topic: format!("task {index}"),
                description: "x".to_string(),
                due_at: None,
                category_id: 1,
            })
            .expect("create bulk task");
    }
    let listed = tasks
        .list_by_workflow(
            workflow.id,
            sort(TaskSortField::Created, SortDirection::Asc),
            filter(TaskStatusFilter::All, None),
        )
        .expect("list bulk tasks");
    assert_eq!(listed.len(), 25);
    for task in listed {
        tasks.delete(task.id).expect("delete bulk task");
    }
    maintenance.vacuum().expect("vacuum after deletes");

    assert!(tasks
        .list_by_workflow(
            workflow.id,
            sort(TaskSortField::Created, SortDirection::Asc),
            filter(TaskStatusFilter::All, None)
        )
        .expect("list after vacuum")
        .is_empty());
}

#[test]
fn data_survives_connection_reopen() {
    let (dir, connection) = test_db("reopen");
    let db_path = dir.0.join("app.db");
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&connection));
    let workflow = workflows
        .create(CreateWorkflowInput {
            name: "Persisted".to_string(),
            color: None,
            position: 0,
        })
        .expect("create workflow");
    let tasks = SqliteTaskRepo::new(Arc::clone(&connection));
    create_task(&tasks, workflow.id, "survives restart", Some(42), 1, false);
    drop(tasks);
    drop(workflows);
    drop(connection);

    let reopened = open_connection(&db_path).expect("reopen database");
    {
        let conn = reopened.lock().expect("lock connection");
        run_migrations(&conn).expect("migrations on reopen");
    }
    let workflows = SqliteWorkflowRepo::new(Arc::clone(&reopened));
    let restored = workflows.list().expect("list restored workflows");
    assert_eq!(restored.len(), 1);
    let tasks = SqliteTaskRepo::new(Arc::clone(&reopened));
    let restored_tasks = tasks
        .list_by_workflow(
            restored[0].id,
            sort(TaskSortField::DueDate, SortDirection::Asc),
            filter(TaskStatusFilter::All, None),
        )
        .expect("list restored tasks");
    assert_eq!(topic_refs(&restored_tasks), vec!["survives restart"]);
}
