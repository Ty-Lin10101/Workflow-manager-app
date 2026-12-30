use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use crate::application::error::AppError;
use crate::application::ports::{
    CategoryReader, CreateTaskInput, CreateWorkflowInput, DatabaseMaintenance, TaskReader,
    TaskWriter, UpdateTaskInput, UpdateWorkflowInput, WorkflowReader, WorkflowWriter,
};
use crate::application::sorting::{sort_tasks, task_matches_filter, TaskFilterSpec, TaskSortSpec};
use crate::domain::entities::{Category, Task, Workflow};

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, AppError> {
    mutex
        .lock()
        .map_err(|_| AppError::Internal("mock state lock poisoned".to_string()))
}

const CLOCK_STEP_MILLIS: i64 = 1_000;

struct WorkflowState {
    workflows: Vec<Workflow>,
    next_id: i64,
    clock: i64,
}

pub struct MockWorkflowRepo {
    state: Mutex<WorkflowState>,
}

impl Default for MockWorkflowRepo {
    fn default() -> Self {
        Self::new()
    }
}

impl MockWorkflowRepo {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(WorkflowState {
                workflows: Vec::new(),
                next_id: 1,
                clock: 0,
            }),
        }
    }

    pub fn seed(&self, workflow: Workflow) -> Result<(), AppError> {
        let mut state = lock(&self.state)?;
        state.next_id = state.next_id.max(workflow.id + 1);
        state.clock = state.clock.max(workflow.updated_at);
        state.workflows.push(workflow);
        Ok(())
    }
}

impl WorkflowReader for MockWorkflowRepo {
    fn list(&self) -> Result<Vec<Workflow>, AppError> {
        let state = lock(&self.state)?;
        let mut workflows = state.workflows.clone();
        workflows.sort_by(|a, b| a.position.cmp(&b.position).then(a.id.cmp(&b.id)));
        Ok(workflows)
    }

    fn get(&self, id: i64) -> Result<Workflow, AppError> {
        let state = lock(&self.state)?;
        state
            .workflows
            .iter()
            .find(|workflow| workflow.id == id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))
    }
}

impl WorkflowWriter for MockWorkflowRepo {
    fn create(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
        let mut state = lock(&self.state)?;
        let id = state.next_id;
        state.next_id += 1;
        let now = state.tick();
        let workflow = Workflow {
            id,
            name: input.name,
            color: input.color,
            position: input.position,
            created_at: now,
            updated_at: now,
        };
        state.workflows.push(workflow.clone());
        Ok(workflow)
    }

    fn update(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
        let mut state = lock(&self.state)?;
        let index = state
            .workflows
            .iter()
            .position(|workflow| workflow.id == id)
            .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))?;
        let now = state.tick();
        let workflow = &mut state.workflows[index];
        if let Some(name) = input.name {
            workflow.name = name;
        }
        if let Some(color) = input.color {
            workflow.color = color;
        }
        if let Some(position) = input.position {
            workflow.position = position;
        }
        workflow.updated_at = now;
        Ok(workflow.clone())
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let mut state = lock(&self.state)?;
        let index = state
            .workflows
            .iter()
            .position(|workflow| workflow.id == id)
            .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))?;
        state.workflows.remove(index);
        Ok(())
    }
}

impl WorkflowState {
    fn tick(&mut self) -> i64 {
        let base = self
            .workflows
            .iter()
            .map(|workflow| workflow.updated_at)
            .max()
            .unwrap_or(0)
            .max(self.clock);
        self.clock = base + CLOCK_STEP_MILLIS;
        self.clock
    }
}

struct TaskState {
    tasks: Vec<Task>,
    categories: Vec<Category>,
    next_id: i64,
    clock: i64,
}

pub struct MockTaskRepo {
    state: Mutex<TaskState>,
}

impl Default for MockTaskRepo {
    fn default() -> Self {
        Self::new()
    }
}

impl MockTaskRepo {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(TaskState {
                tasks: Vec::new(),
                categories: Vec::new(),
                next_id: 1,
                clock: 0,
            }),
        }
    }

    pub fn seed_task(&self, task: Task) -> Result<(), AppError> {
        let mut state = lock(&self.state)?;
        state.next_id = state.next_id.max(task.id + 1);
        state.clock = state.clock.max(task.updated_at);
        state.tasks.push(task);
        Ok(())
    }

    pub fn seed_category(&self, category: Category) -> Result<(), AppError> {
        let mut state = lock(&self.state)?;
        state.categories.push(category);
        Ok(())
    }
}

impl TaskReader for MockTaskRepo {
    fn list_by_workflow(
        &self,
        workflow_id: i64,
        sort: TaskSortSpec,
        filter: TaskFilterSpec,
    ) -> Result<Vec<Task>, AppError> {
        let state = lock(&self.state)?;
        let category_names: HashMap<i64, String> = state
            .categories
            .iter()
            .map(|category| (category.id, category.name.clone()))
            .collect();
        let mut tasks: Vec<Task> = state
            .tasks
            .iter()
            .filter(|task| task.workflow_id == workflow_id)
            .filter(|task| task_matches_filter(task, &filter))
            .cloned()
            .collect();
        sort_tasks(&mut tasks, sort, &category_names);
        Ok(tasks)
    }
}

impl TaskWriter for MockTaskRepo {
    fn create(&self, input: CreateTaskInput) -> Result<Task, AppError> {
        let mut state = lock(&self.state)?;
        let id = state.next_id;
        state.next_id += 1;
        let now = state.tick();
        let task = Task {
            id,
            workflow_id: input.workflow_id,
            topic: input.topic,
            description: input.description,
            due_at: input.due_at,
            category_id: input.category_id,
            is_completed: false,
            created_at: now,
            updated_at: now,
        };
        state.tasks.push(task.clone());
        Ok(task)
    }

    fn update(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
        let mut state = lock(&self.state)?;
        let index = state
            .tasks
            .iter()
            .position(|task| task.id == id)
            .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))?;
        let now = state.tick();
        let task = &mut state.tasks[index];
        if let Some(topic) = input.topic {
            task.topic = topic;
        }
        if let Some(description) = input.description {
            task.description = description;
        }
        if let Some(due_at) = input.due_at {
            task.due_at = due_at;
        }
        if let Some(category_id) = input.category_id {
            task.category_id = category_id;
        }
        task.updated_at = now;
        Ok(task.clone())
    }

    fn set_completed(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
        let mut state = lock(&self.state)?;
        let index = state
            .tasks
            .iter()
            .position(|task| task.id == id)
            .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))?;
        let now = state.tick();
        let task = &mut state.tasks[index];
        task.is_completed = is_completed;
        task.updated_at = now;
        Ok(task.clone())
    }

    fn delete(&self, id: i64) -> Result<(), AppError> {
        let mut state = lock(&self.state)?;
        let index = state
            .tasks
            .iter()
            .position(|task| task.id == id)
            .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))?;
        state.tasks.remove(index);
        Ok(())
    }
}

impl TaskState {
    fn tick(&mut self) -> i64 {
        let base = self
            .tasks
            .iter()
            .map(|task| task.updated_at)
            .max()
            .unwrap_or(0)
            .max(self.clock);
        self.clock = base + CLOCK_STEP_MILLIS;
        self.clock
    }
}

struct CategoryState {
    categories: Vec<Category>,
}

pub struct MockCategoryRepo {
    state: Mutex<CategoryState>,
}

impl Default for MockCategoryRepo {
    fn default() -> Self {
        Self::new()
    }
}

impl MockCategoryRepo {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(CategoryState {
                categories: Vec::new(),
            }),
        }
    }

    pub fn seed(&self, category: Category) -> Result<(), AppError> {
        let mut state = lock(&self.state)?;
        state.categories.push(category);
        Ok(())
    }
}

impl CategoryReader for MockCategoryRepo {
    fn list_categories(&self) -> Result<Vec<Category>, AppError> {
        let state = lock(&self.state)?;
        let mut categories = state.categories.clone();
        categories.sort_by_key(|category| category.id);
        Ok(categories)
    }
}

pub struct MockMaintenance {
    vacuum_calls: Mutex<usize>,
}

impl Default for MockMaintenance {
    fn default() -> Self {
        Self::new()
    }
}

impl MockMaintenance {
    pub fn new() -> Self {
        Self {
            vacuum_calls: Mutex::new(0),
        }
    }

    pub fn vacuum_call_count(&self) -> Result<usize, AppError> {
        lock(&self.vacuum_calls).map(|count| *count)
    }
}

impl DatabaseMaintenance for MockMaintenance {
    fn vacuum(&self) -> Result<(), AppError> {
        let mut calls = lock(&self.vacuum_calls)?;
        *calls += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::application::ports::{
        CreateTaskInput, CreateWorkflowInput, UpdateTaskInput, UpdateWorkflowInput,
    };
    use crate::application::sorting::{SortDirection, TaskSortField, TaskStatusFilter};
    use crate::application::use_cases::{
        CreateTask, CreateWorkflow, DeleteTask, DeleteWorkflow, ListCategories, ListTasks,
        ListWorkflows, SetTaskCompletion, UpdateTask, UpdateWorkflow,
    };

    struct AltWorkflowRepo {
        rows: Mutex<HashMap<i64, Workflow>>,
        next_id: Mutex<i64>,
        clock: Mutex<i64>,
    }

    impl AltWorkflowRepo {
        fn with_workflow(workflow: Workflow) -> Self {
            let rows = Mutex::new(HashMap::new());
            rows.lock().unwrap().insert(workflow.id, workflow);
            Self {
                rows,
                next_id: Mutex::new(100),
                clock: Mutex::new(0),
            }
        }

        fn tick(&self) -> i64 {
            let mut clock = self.clock.lock().unwrap();
            *clock += CLOCK_STEP_MILLIS;
            *clock
        }
    }

    impl WorkflowReader for AltWorkflowRepo {
        fn list(&self) -> Result<Vec<Workflow>, AppError> {
            let rows = self.rows.lock().unwrap();
            let mut workflows: Vec<Workflow> = rows.values().cloned().collect();
            workflows.sort_by(|a, b| a.position.cmp(&b.position).then(a.id.cmp(&b.id)));
            Ok(workflows)
        }

        fn get(&self, id: i64) -> Result<Workflow, AppError> {
            self.rows
                .lock()
                .unwrap()
                .get(&id)
                .cloned()
                .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))
        }
    }

    impl WorkflowWriter for AltWorkflowRepo {
        fn create(&self, input: CreateWorkflowInput) -> Result<Workflow, AppError> {
            let mut next_id = self.next_id.lock().unwrap();
            let id = *next_id;
            *next_id += 1;
            let now = self.tick();
            let workflow = Workflow {
                id,
                name: input.name,
                color: input.color,
                position: input.position,
                created_at: now,
                updated_at: now,
            };
            self.rows.lock().unwrap().insert(id, workflow.clone());
            Ok(workflow)
        }

        fn update(&self, id: i64, input: UpdateWorkflowInput) -> Result<Workflow, AppError> {
            let now = self.tick();
            let mut rows = self.rows.lock().unwrap();
            let workflow = rows
                .get_mut(&id)
                .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))?;
            if let Some(name) = input.name {
                workflow.name = name;
            }
            if let Some(color) = input.color {
                workflow.color = color;
            }
            if let Some(position) = input.position {
                workflow.position = position;
            }
            workflow.updated_at = now;
            Ok(workflow.clone())
        }

        fn delete(&self, id: i64) -> Result<(), AppError> {
            self.rows
                .lock()
                .unwrap()
                .remove(&id)
                .map(|_| ())
                .ok_or_else(|| AppError::NotFound(format!("workflow {id} not found")))
        }
    }

    struct AltTaskRepo {
        rows: Mutex<HashMap<i64, Task>>,
        names: Mutex<HashMap<i64, String>>,
        next_id: Mutex<i64>,
        clock: Mutex<i64>,
    }

    impl AltTaskRepo {
        fn with_task(task: Task, category: Category) -> Self {
            let rows = Mutex::new(HashMap::new());
            rows.lock().unwrap().insert(task.id, task);
            let names = Mutex::new(HashMap::new());
            names
                .lock()
                .unwrap()
                .insert(category.id, category.name.clone());
            Self {
                rows,
                names,
                next_id: Mutex::new(100),
                clock: Mutex::new(0),
            }
        }

        fn tick(&self) -> i64 {
            let mut clock = self.clock.lock().unwrap();
            *clock += CLOCK_STEP_MILLIS;
            *clock
        }
    }

    impl TaskReader for AltTaskRepo {
        fn list_by_workflow(
            &self,
            workflow_id: i64,
            sort: TaskSortSpec,
            filter: TaskFilterSpec,
        ) -> Result<Vec<Task>, AppError> {
            let names = self.names.lock().unwrap();
            let mut tasks: Vec<Task> = self
                .rows
                .lock()
                .unwrap()
                .values()
                .filter(|task| task.workflow_id == workflow_id)
                .filter(|task| task_matches_filter(task, &filter))
                .cloned()
                .collect();
            sort_tasks(&mut tasks, sort, &names);
            Ok(tasks)
        }
    }

    impl TaskWriter for AltTaskRepo {
        fn create(&self, input: CreateTaskInput) -> Result<Task, AppError> {
            let mut next_id = self.next_id.lock().unwrap();
            let id = *next_id;
            *next_id += 1;
            let now = self.tick();
            let task = Task {
                id,
                workflow_id: input.workflow_id,
                topic: input.topic,
                description: input.description,
                due_at: input.due_at,
                category_id: input.category_id,
                is_completed: false,
                created_at: now,
                updated_at: now,
            };
            self.rows.lock().unwrap().insert(id, task.clone());
            Ok(task)
        }

        fn update(&self, id: i64, input: UpdateTaskInput) -> Result<Task, AppError> {
            let now = self.tick();
            let mut rows = self.rows.lock().unwrap();
            let task = rows
                .get_mut(&id)
                .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))?;
            if let Some(topic) = input.topic {
                task.topic = topic;
            }
            if let Some(description) = input.description {
                task.description = description;
            }
            if let Some(due_at) = input.due_at {
                task.due_at = due_at;
            }
            if let Some(category_id) = input.category_id {
                task.category_id = category_id;
            }
            task.updated_at = now;
            Ok(task.clone())
        }

        fn set_completed(&self, id: i64, is_completed: bool) -> Result<Task, AppError> {
            let now = self.tick();
            let mut rows = self.rows.lock().unwrap();
            let task = rows
                .get_mut(&id)
                .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))?;
            task.is_completed = is_completed;
            task.updated_at = now;
            Ok(task.clone())
        }

        fn delete(&self, id: i64) -> Result<(), AppError> {
            self.rows
                .lock()
                .unwrap()
                .remove(&id)
                .map(|_| ())
                .ok_or_else(|| AppError::NotFound(format!("task {id} not found")))
        }
    }

    struct AltCategoryRepo {
        categories: Mutex<Vec<Category>>,
    }

    impl CategoryReader for AltCategoryRepo {
        fn list_categories(&self) -> Result<Vec<Category>, AppError> {
            Ok(self.categories.lock().unwrap().clone())
        }
    }

    struct AltMaintenance;

    impl DatabaseMaintenance for AltMaintenance {
        fn vacuum(&self) -> Result<(), AppError> {
            Ok(())
        }
    }

    fn exercise_workflow_use_cases(
        reader: Arc<dyn WorkflowReader>,
        writer: Arc<dyn WorkflowWriter>,
    ) {
        let created = CreateWorkflow::new(Arc::clone(&writer))
            .handle(CreateWorkflowInput {
                name: "Scenario".to_string(),
                color: Some("#ff0000".to_string()),
                position: 0,
            })
            .unwrap();
        assert_eq!(created.name, "Scenario");
        assert!(matches!(
            CreateWorkflow::new(Arc::clone(&writer)).handle(CreateWorkflowInput {
                name: String::new(),
                color: None,
                position: 0,
            }),
            Err(AppError::Validation(_))
        ));
        let listed = ListWorkflows::new(Arc::clone(&reader)).handle().unwrap();
        assert!(listed.iter().any(|w| w.id == created.id));
        let updated = UpdateWorkflow::new(Arc::clone(&writer))
            .handle(
                created.id,
                UpdateWorkflowInput {
                    name: Some("Renamed".to_string()),
                    color: Some(None),
                    position: Some(4),
                },
            )
            .unwrap();
        assert_eq!(
            (updated.name.as_str(), updated.color.is_none(), updated.position),
            ("Renamed", true, 4)
        );
        assert_eq!(reader.get(created.id).unwrap().name, "Renamed");
        DeleteWorkflow::new(Arc::clone(&writer))
            .handle(created.id)
            .unwrap();
        assert!(matches!(reader.get(created.id), Err(AppError::NotFound(_))));
    }

    fn exercise_task_use_cases(reader: Arc<dyn TaskReader>, writer: Arc<dyn TaskWriter>) {
        let created = CreateTask::new(Arc::clone(&writer))
            .handle(CreateTaskInput {
                workflow_id: 1,
                topic: "Scenario task".to_string(),
                description: String::new(),
                due_at: Some(1_750_000_000_000),
                category_id: 2,
            })
            .unwrap();
        assert_eq!(created.topic, "Scenario task");
        assert!(!created.is_completed);
        assert!(matches!(
            CreateTask::new(Arc::clone(&writer)).handle(CreateTaskInput {
                workflow_id: 1,
                topic: String::new(),
                description: String::new(),
                due_at: None,
                category_id: 2,
            }),
            Err(AppError::Validation(_))
        ));
        let completed = SetTaskCompletion::new(Arc::clone(&writer))
            .handle(created.id, true)
            .unwrap();
        assert!(completed.is_completed);
        let unmarked = SetTaskCompletion::new(Arc::clone(&writer))
            .handle(created.id, false)
            .unwrap();
        assert!(!unmarked.is_completed);
        let updated = UpdateTask::new(Arc::clone(&writer))
            .handle(
                created.id,
                UpdateTaskInput {
                    topic: Some("Renamed task".to_string()),
                    description: Some("details".to_string()),
                    due_at: Some(None),
                    category_id: Some(1),
                },
            )
            .unwrap();
        assert_eq!(
            (
                updated.topic.as_str(),
                updated.description.as_str(),
                updated.due_at,
                updated.category_id
            ),
            ("Renamed task", "details", None, 1)
        );
        let listed = ListTasks::new(Arc::clone(&reader))
            .handle(
                1,
                TaskSortSpec {
                    field: TaskSortField::DueDate,
                    direction: SortDirection::Asc,
                },
                TaskFilterSpec {
                    status: TaskStatusFilter::All,
                    category_id: None,
                },
            )
            .unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed.last().unwrap().due_at, None);
        DeleteTask::new(Arc::clone(&writer)).handle(created.id).unwrap();
        let remaining = ListTasks::new(Arc::clone(&reader))
            .handle(
                1,
                TaskSortSpec {
                    field: TaskSortField::Created,
                    direction: SortDirection::Asc,
                },
                TaskFilterSpec {
                    status: TaskStatusFilter::All,
                    category_id: None,
                },
            )
            .unwrap();
        assert_eq!(remaining.len(), 1);
        assert!(matches!(
            SetTaskCompletion::new(Arc::clone(&writer)).handle(created.id, true),
            Err(AppError::NotFound(_))
        ));
    }

    #[test]
    fn workflow_ports_substitutable_with_mock() {
        let mock = Arc::new(MockWorkflowRepo::new());
        exercise_workflow_use_cases(mock.clone(), mock.clone());
    }

    #[test]
    fn workflow_ports_substitutable_with_alternate_impl() {
        let seeded = Workflow {
            id: 50,
            name: "Preexisting".to_string(),
            color: None,
            position: 9,
            created_at: 1_000,
            updated_at: 1_000,
        };
        let alt = Arc::new(AltWorkflowRepo::with_workflow(seeded));
        exercise_workflow_use_cases(alt.clone(), alt.clone());
    }

    #[test]
    fn task_ports_substitutable_with_mock() {
        let mock = Arc::new(MockTaskRepo::new());
        mock.seed_category(Category {
            id: 1,
            name: "General".to_string(),
        })
        .unwrap();
        mock.seed_category(Category {
            id: 2,
            name: "Urgent".to_string(),
        })
        .unwrap();
        mock.seed_task(Task {
            id: 10,
            workflow_id: 1,
            topic: "No due date".to_string(),
            description: String::new(),
            due_at: None,
            category_id: 1,
            is_completed: false,
            created_at: 1_000,
            updated_at: 1_000,
        })
        .unwrap();
        exercise_task_use_cases(mock.clone(), mock.clone());
    }

    #[test]
    fn task_ports_substitutable_with_alternate_impl() {
        let seeded = Task {
            id: 90,
            workflow_id: 1,
            topic: "No due date".to_string(),
            description: String::new(),
            due_at: None,
            category_id: 1,
            is_completed: false,
            created_at: 1_000,
            updated_at: 1_000,
        };
        let alt = Arc::new(AltTaskRepo::with_task(
            seeded,
            Category {
                id: 1,
                name: "General".to_string(),
            },
        ));
        exercise_task_use_cases(alt.clone(), alt.clone());
    }

    #[test]
    fn category_ports_substitutable() {
        let seeded = vec![
            Category {
                id: 1,
                name: "General".to_string(),
            },
            Category {
                id: 2,
                name: "Urgent".to_string(),
            },
        ];
        let mock = Arc::new(MockCategoryRepo::new());
        for category in &seeded {
            mock.seed(category.clone()).unwrap();
        }
        let alt = Arc::new(AltCategoryRepo {
            categories: Mutex::new(seeded.clone()),
        });
        let readers: [Arc<dyn CategoryReader>; 2] = [mock, alt];
        for reader in readers {
            let listed = ListCategories::new(reader).handle().unwrap();
            assert_eq!(listed, seeded);
        }
    }

    #[test]
    fn maintenance_ports_substitutable() {
        let mock = Arc::new(MockMaintenance::new());
        let alt: Arc<dyn DatabaseMaintenance> = Arc::new(AltMaintenance);
        let maintenances: [Arc<dyn DatabaseMaintenance>; 2] = [mock.clone(), alt];
        for maintenance in maintenances {
            maintenance.vacuum().unwrap();
        }
        assert_eq!(mock.vacuum_call_count().unwrap(), 1);
    }
}
