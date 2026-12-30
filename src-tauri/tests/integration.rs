use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use workflow_manager_lib::application::ports::{
    CategoryReader, CreateTaskInput, CreateWorkflowInput, DatabaseMaintenance, TaskReader,
    UpdateTaskInput, WorkflowReader,
};
use workflow_manager_lib::application::sorting::{
    SortDirection, TaskFilterSpec, TaskSortField, TaskSortSpec, TaskStatusFilter,
};
use workflow_manager_lib::application::use_cases::{
    CreateTask, CreateWorkflow, DeleteWorkflow, ListTasks, SetTaskCompletion, UpdateTask,
};
use workflow_manager_lib::domain::entities::Task;
use workflow_manager_lib::infra::db::connection::{database_path, open_connection, SharedConnection};
use workflow_manager_lib::infra::db::migrations::run_migrations;
use workflow_manager_lib::infra::db::repos::category_repo::SqliteCategoryRepo;
use workflow_manager_lib::infra::db::repos::maintenance::SqliteMaintenance;
use workflow_manager_lib::infra::db::repos::task_repo::SqliteTaskRepo;
use workflow_manager_lib::infra::db::repos::workflow_repo::SqliteWorkflowRepo;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let unique = format!(
            "wf-manager-integration-{tag}-{}-{}",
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

fn migrated_connection(db_path: &Path) -> SharedConnection {
    let connection = open_connection(db_path).expect("open database");
    {
        let guard = connection.lock().expect("lock connection");
        run_migrations(&guard).expect("run migrations");
    }
    connection
}

fn sort(field: TaskSortField, direction: SortDirection) -> TaskSortSpec {
    TaskSortSpec { field, direction }
}

fn filter(status: TaskStatusFilter, category_id: Option<i64>) -> TaskFilterSpec {
    TaskFilterSpec {
        status,
        category_id,
    }
}

fn topics(tasks: &[Task]) -> Vec<String> {
    tasks.iter().map(|task| task.topic.clone()).collect()
}

fn listed_topics(repo: &SqliteTaskRepo, workflow_id: i64, spec: TaskSortSpec) -> Vec<String> {
    let tasks = TaskReader::list_by_workflow(
        repo,
        workflow_id,
        spec,
        filter(TaskStatusFilter::All, None),
    )
    .expect("list tasks");
    topics(&tasks)
}

fn filtered_topics(
    use_case: &ListTasks,
    workflow_id: i64,
    spec: TaskSortSpec,
    task_filter: TaskFilterSpec,
) -> Vec<String> {
    let tasks = use_case
        .handle(workflow_id, spec, task_filter)
        .expect("list tasks through use case");
    topics(&tasks)
}

#[test]
fn full_stack_end_to_end() {
    let dir = TempDir::new("e2e");
    let db_path = database_path(&dir.0);
    let launch_id;
    let archive_id;

    {
        let connection = migrated_connection(&db_path);

        let workflow_repo = Arc::new(SqliteWorkflowRepo::new(connection.clone()));
        let task_repo = Arc::new(SqliteTaskRepo::new(connection.clone()));
        let category_repo = Arc::new(SqliteCategoryRepo::new(connection.clone()));

        let categories = category_repo.list_categories().expect("list categories");
        assert_eq!(
            categories
                .iter()
                .map(|category| (category.id, category.name.as_str()))
                .collect::<Vec<_>>(),
            vec![
                (1, "General"),
                (2, "Urgent"),
                (3, "Deep Work"),
                (4, "Admin"),
                (5, "Personal"),
            ]
        );

        let launch = CreateWorkflow::new(workflow_repo.clone())
            .handle(CreateWorkflowInput {
                name: "Launch".to_string(),
                color: Some("#6366f1".to_string()),
                position: 0,
            })
            .expect("create launch workflow");
        launch_id = launch.id;
        assert_eq!(launch.name, "Launch");
        assert_eq!(launch.color.as_deref(), Some("#6366f1"));

        let archive = CreateWorkflow::new(workflow_repo.clone())
            .handle(CreateWorkflowInput {
                name: "Archive".to_string(),
                color: None,
                position: 1,
            })
            .expect("create archive workflow");
        archive_id = archive.id;

        let create_task = CreateTask::new(task_repo.clone());
        let mut task_ids = HashMap::<String, i64>::new();
        for (topic, due_at, category_id) in [
            ("apple", Some(300), 1),
            ("Banana", Some(100), 4),
            ("cherry", None, 3),
            ("Date", Some(200), 5),
            ("Egg", None, 2),
        ] {
            let task = create_task
                .handle(CreateTaskInput {
                    workflow_id: launch_id,
                    topic: topic.to_string(),
                    description: format!("description for {topic}"),
                    due_at,
                    category_id,
                })
                .expect("create task");
            task_ids.insert(topic.to_string(), task.id);
        }

        let toggle = SetTaskCompletion::new(task_repo.clone());
        for topic in ["Banana", "Egg"] {
            toggle.handle(task_ids[topic], true).expect("complete task");
        }

        {
            let guard = connection.lock().expect("lock connection");
            for (topic, created_at) in [
                ("apple", 500),
                ("Banana", 400),
                ("cherry", 300),
                ("Date", 200),
                ("Egg", 100),
            ] {
                guard
                    .execute(
                        "UPDATE tasks SET created_at = ?1 WHERE id = ?2",
                        rusqlite::params![created_at, task_ids[topic]],
                    )
                    .expect("backdate created_at");
            }
        }

        assert_eq!(
            listed_topics(&task_repo, launch_id, sort(TaskSortField::DueDate, SortDirection::Asc)),
            vec!["Banana", "Date", "apple", "cherry", "Egg"]
        );
        assert_eq!(
            listed_topics(
                &task_repo,
                launch_id,
                sort(TaskSortField::DueDate, SortDirection::Desc)
            ),
            vec!["apple", "Date", "Banana", "cherry", "Egg"]
        );
        assert_eq!(
            listed_topics(
                &task_repo,
                launch_id,
                sort(TaskSortField::Category, SortDirection::Asc)
            ),
            vec!["Banana", "cherry", "apple", "Date", "Egg"]
        );
        assert_eq!(
            listed_topics(
                &task_repo,
                launch_id,
                sort(TaskSortField::Status, SortDirection::Asc)
            ),
            vec!["apple", "cherry", "Date", "Banana", "Egg"]
        );
        assert_eq!(
            listed_topics(
                &task_repo,
                launch_id,
                sort(TaskSortField::Topic, SortDirection::Asc)
            ),
            vec!["apple", "Banana", "cherry", "Date", "Egg"]
        );
        assert_eq!(
            listed_topics(
                &task_repo,
                launch_id,
                sort(TaskSortField::Created, SortDirection::Asc)
            ),
            vec!["Egg", "Date", "cherry", "Banana", "apple"]
        );
        assert_eq!(
            listed_topics(
                &task_repo,
                launch_id,
                sort(TaskSortField::Created, SortDirection::Desc)
            ),
            vec!["apple", "Banana", "cherry", "Date", "Egg"]
        );

        let list_tasks = ListTasks::new(task_repo.clone());
        let by_topic = sort(TaskSortField::Topic, SortDirection::Asc);
        assert_eq!(
            filtered_topics(&list_tasks, launch_id, by_topic, filter(TaskStatusFilter::Active, None)),
            vec!["apple", "cherry", "Date"]
        );
        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                by_topic,
                filter(TaskStatusFilter::Completed, None)
            ),
            vec!["Banana", "Egg"]
        );
        assert_eq!(
            filtered_topics(&list_tasks, launch_id, by_topic, filter(TaskStatusFilter::All, Some(4))),
            vec!["Banana"]
        );
        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                by_topic,
                filter(TaskStatusFilter::Active, Some(1))
            ),
            vec!["apple"]
        );

        toggle
            .handle(task_ids["cherry"], true)
            .expect("complete cherry");
        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                by_topic,
                filter(TaskStatusFilter::Completed, None)
            ),
            vec!["Banana", "cherry", "Egg"]
        );
        let reopened_cherry = toggle
            .handle(task_ids["cherry"], false)
            .expect("uncomplete cherry");
        assert!(!reopened_cherry.is_completed);
        toggle
            .handle(task_ids["Date"], true)
            .expect("complete date");

        let updated_apple = UpdateTask::new(task_repo.clone())
            .handle(
                task_ids["apple"],
                UpdateTaskInput {
                    topic: None,
                    description: Some("updated description".to_string()),
                    due_at: Some(None),
                    category_id: Some(2),
                },
            )
            .expect("update apple");
        assert_eq!(updated_apple.due_at, None);
        assert_eq!(updated_apple.category_id, 2);
        assert_eq!(updated_apple.description, "updated description");

        let archive_task = create_task
            .handle(CreateTaskInput {
                workflow_id: archive_id,
                topic: "legacy notes".to_string(),
                description: String::new(),
                due_at: None,
                category_id: 1,
            })
            .expect("create archive task");
        assert_eq!(archive_task.workflow_id, archive_id);

        DeleteWorkflow::new(workflow_repo.clone())
            .handle(archive_id)
            .expect("delete archive workflow");

        let archive_tasks = task_repo
            .list_by_workflow(
                archive_id,
                sort(TaskSortField::Created, SortDirection::Asc),
                filter(TaskStatusFilter::All, None),
            )
            .expect("list archive tasks");
        assert!(archive_tasks.is_empty());
        {
            let guard = connection.lock().expect("lock connection");
            let count: i64 = guard
                .query_row(
                    "SELECT COUNT(*) FROM tasks WHERE workflow_id = ?1",
                    rusqlite::params![archive_id],
                    |row| row.get(0),
                )
                .expect("count archive tasks");
            assert_eq!(count, 0);
        }
        assert_eq!(
            listed_topics(&task_repo, launch_id, by_topic),
            vec!["apple", "Banana", "cherry", "Date", "Egg"]
        );
    }

    {
        let reopened = migrated_connection(&db_path);
        {
            let guard = reopened.lock().expect("lock reopened connection");
            let versions: Vec<i64> = guard
                .prepare("SELECT version FROM schema_migrations ORDER BY version ASC")
                .expect("prepare migration versions")
                .query_map([], |row| row.get(0))
                .expect("query migration versions")
                .collect::<Result<Vec<_>, _>>()
                .expect("collect migration versions");
            assert_eq!(versions, vec![1]);
        }

        let workflow_repo = Arc::new(SqliteWorkflowRepo::new(reopened.clone()));
        let task_repo = Arc::new(SqliteTaskRepo::new(reopened.clone()));
        let category_repo = Arc::new(SqliteCategoryRepo::new(reopened.clone()));

        let workflows = workflow_repo.list().expect("list restored workflows");
        assert_eq!(workflows.len(), 1);
        assert_eq!(workflows[0].id, launch_id);
        assert_eq!(workflows[0].name, "Launch");
        assert_eq!(workflows[0].color.as_deref(), Some("#6366f1"));
        assert_eq!(workflows[0].position, 0);

        assert_eq!(
            category_repo
                .list_categories()
                .expect("list restored categories")
                .len(),
            5
        );

        let list_tasks = ListTasks::new(task_repo.clone());
        let by_topic = sort(TaskSortField::Topic, SortDirection::Asc);
        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                by_topic,
                filter(TaskStatusFilter::All, None)
            ),
            vec!["apple", "Banana", "cherry", "Date", "Egg"]
        );
        let restored = list_tasks
            .handle(
                launch_id,
                by_topic,
                filter(TaskStatusFilter::All, None),
            )
            .expect("list restored tasks");
        assert_eq!(restored[0].due_at, None);
        assert_eq!(restored[0].category_id, 2);
        assert_eq!(restored[0].description, "updated description");

        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                by_topic,
                filter(TaskStatusFilter::Completed, None)
            ),
            vec!["Banana", "Date", "Egg"]
        );
        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                sort(TaskSortField::DueDate, SortDirection::Asc),
                filter(TaskStatusFilter::All, None)
            ),
            vec!["Banana", "Date", "apple", "cherry", "Egg"]
        );

        let maintenance = SqliteMaintenance::new(reopened.clone());
        maintenance.vacuum().expect("vacuum after restart");

        assert_eq!(
            filtered_topics(
                &list_tasks,
                launch_id,
                by_topic,
                filter(TaskStatusFilter::All, None)
            ),
            vec!["apple", "Banana", "cherry", "Date", "Egg"]
        );
    }
}
