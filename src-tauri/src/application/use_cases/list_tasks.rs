use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::TaskReader;
use crate::application::sorting::{TaskFilterSpec, TaskSortSpec};
use crate::domain::entities::Task;

pub struct ListTasks {
    reader: Arc<dyn TaskReader>,
}

impl ListTasks {
    pub fn new(reader: Arc<dyn TaskReader>) -> Self {
        Self { reader }
    }

    pub fn handle(
        &self,
        workflow_id: i64,
        sort: TaskSortSpec,
        filter: TaskFilterSpec,
    ) -> Result<Vec<Task>, AppError> {
        sort.validate().map_err(AppError::Validation)?;
        filter.validate().map_err(AppError::Validation)?;
        self.reader
            .list_by_workflow(workflow_id, sort, filter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockTaskRepo;
    use crate::application::sorting::{
        SortDirection, TaskSortField, TaskStatusFilter,
    };
    use crate::domain::entities::{Category, Task};

    fn seeded_repo() -> Arc<MockTaskRepo> {
        let mock = Arc::new(MockTaskRepo::new());
        for category in [
            Category { id: 1, name: "General".to_string() },
            Category { id: 2, name: "Urgent".to_string() },
            Category { id: 3, name: "Deep Work".to_string() },
        ] {
            mock.seed_category(category).unwrap();
        }
        for task in [
            task(1, "Alpha", Some(2_000), 1, false, 1_000),
            task(2, "beta", None, 2, true, 2_000),
            task(3, "Charter", Some(1_000), 3, false, 3_000),
        ] {
            mock.seed_task(task).unwrap();
        }
        mock
    }

    fn task(
        id: i64,
        topic: &str,
        due_at: Option<i64>,
        category_id: i64,
        is_completed: bool,
        created_at: i64,
    ) -> Task {
        Task {
            id,
            workflow_id: 1,
            topic: topic.to_string(),
            description: String::new(),
            due_at,
            category_id,
            is_completed,
            created_at,
            updated_at: created_at,
        }
    }

    fn sort_spec(field: TaskSortField, direction: SortDirection) -> TaskSortSpec {
        TaskSortSpec { field, direction }
    }

    fn filter_spec(status: TaskStatusFilter, category_id: Option<i64>) -> TaskFilterSpec {
        TaskFilterSpec {
            status,
            category_id,
        }
    }

    fn ids(mock: &Arc<MockTaskRepo>, sort: TaskSortSpec, filter: TaskFilterSpec) -> Vec<i64> {
        ListTasks::new(mock.clone())
            .handle(1, sort, filter)
            .unwrap()
            .iter()
            .map(|task| task.id)
            .collect()
    }

    #[test]
    fn handle_sorts_by_due_date_with_nulls_last_in_both_directions() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::DueDate, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![3, 1, 2]
        );
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::DueDate, SortDirection::Desc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![1, 3, 2]
        );
    }

    #[test]
    fn handle_sorts_by_category_name() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Category, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![3, 1, 2]
        );
    }

    #[test]
    fn handle_sorts_incomplete_first_in_asc() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Status, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![1, 3, 2]
        );
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Status, SortDirection::Desc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![2, 1, 3]
        );
    }

    #[test]
    fn handle_sorts_topic_case_insensitively() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Topic, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn handle_sorts_by_created_date() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![1, 2, 3]
        );
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Created, SortDirection::Desc),
                filter_spec(TaskStatusFilter::All, None)
            ),
            vec![3, 2, 1]
        );
    }

    #[test]
    fn handle_filters_by_status() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::Active, None)
            ),
            vec![1, 3]
        );
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::Completed, None)
            ),
            vec![2]
        );
    }

    #[test]
    fn handle_filters_by_category_and_combines_with_status() {
        let mock = seeded_repo();
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, Some(2))
            ),
            vec![2]
        );
        assert_eq!(
            ids(
                &mock,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::Active, Some(1))
            ),
            vec![1]
        );
    }

    #[test]
    fn handle_scopes_to_requested_workflow() {
        let mock = Arc::new(MockTaskRepo::new());
        mock.seed_task(task(1, "Mine", None, 1, false, 1_000)).unwrap();
        let mut other = task(2, "Theirs", None, 1, false, 2_000);
        other.workflow_id = 7;
        mock.seed_task(other).unwrap();
        let listed = ListTasks::new(mock.clone())
            .handle(
                7,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None),
            )
            .unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].topic, "Theirs");
    }

    #[test]
    fn handle_returns_empty_for_unknown_workflow() {
        let mock = seeded_repo();
        let listed = ListTasks::new(mock.clone())
            .handle(
                999,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, None),
            )
            .unwrap();
        assert!(listed.is_empty());
    }

    #[test]
    fn handle_accepts_every_known_sort_spec() {
        let mock = seeded_repo();
        for field in TaskSortField::all_known() {
            for direction in [SortDirection::Asc, SortDirection::Desc] {
                assert!(ListTasks::new(mock.clone())
                    .handle(
                        1,
                        sort_spec(field, direction),
                        filter_spec(TaskStatusFilter::All, None)
                    )
                    .is_ok());
            }
        }
    }

    #[test]
    fn handle_rejects_non_positive_category_filter() {
        let mock = seeded_repo();
        assert!(matches!(
            ListTasks::new(mock.clone()).handle(
                1,
                sort_spec(TaskSortField::Created, SortDirection::Asc),
                filter_spec(TaskStatusFilter::All, Some(0))
            ),
            Err(AppError::Validation(_))
        ));
    }
}
