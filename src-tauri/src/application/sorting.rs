use std::cmp::Ordering;
use std::collections::HashMap;

use serde::Deserialize;

use crate::domain::entities::Task;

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
    #[serde(default)]
    pub category_id: Option<i64>,
}

impl TaskSortField {
    pub fn is_known(&self) -> bool {
        matches!(
            *self,
            Self::DueDate | Self::Category | Self::Status | Self::Topic | Self::Created
        )
    }

    pub fn all_known() -> [TaskSortField; 5] {
        [
            Self::DueDate,
            Self::Category,
            Self::Status,
            Self::Topic,
            Self::Created,
        ]
    }
}

impl SortDirection {
    pub fn is_known(&self) -> bool {
        matches!(*self, Self::Asc | Self::Desc)
    }
}

impl TaskStatusFilter {
    pub fn is_known(&self) -> bool {
        matches!(*self, Self::All | Self::Active | Self::Completed)
    }
}

impl TaskSortSpec {
    pub fn validate(&self) -> Result<(), String> {
        if !self.field.is_known() {
            return Err(format!("Unknown sort field: {:?}", self.field));
        }
        if !self.direction.is_known() {
            return Err(format!("Unknown sort direction: {:?}", self.direction));
        }
        Ok(())
    }
}

impl TaskFilterSpec {
    pub fn validate(&self) -> Result<(), String> {
        if !self.status.is_known() {
            return Err(format!("Unknown status filter: {:?}", self.status));
        }
        if let Some(category_id) = self.category_id {
            if category_id <= 0 {
                return Err("Category filter must be a positive category id".to_string());
            }
        }
        Ok(())
    }
}

pub fn directed(ordering: Ordering, direction: SortDirection) -> Ordering {
    match direction {
        SortDirection::Asc => ordering,
        SortDirection::Desc => ordering.reverse(),
    }
}

pub fn compare_tasks(
    a: &Task,
    b: &Task,
    sort: TaskSortSpec,
    category_names: &HashMap<i64, String>,
) -> Ordering {
    match sort.field {
        TaskSortField::DueDate => match (a.due_at, b.due_at) {
            (Some(x), Some(y)) => directed(x.cmp(&y), sort.direction),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        },
        TaskSortField::Category => directed(
            category_name(a.category_id, category_names)
                .cmp(&category_name(b.category_id, category_names)),
            sort.direction,
        ),
        TaskSortField::Status => directed(a.is_completed.cmp(&b.is_completed), sort.direction),
        TaskSortField::Topic => directed(a.topic.to_lowercase().cmp(&b.topic.to_lowercase()), sort.direction),
        TaskSortField::Created => directed(a.created_at.cmp(&b.created_at), sort.direction),
    }
}

pub fn sort_tasks(tasks: &mut [Task], sort: TaskSortSpec, category_names: &HashMap<i64, String>) {
    tasks.sort_by(|a, b| compare_tasks(a, b, sort, category_names));
}

pub fn task_matches_filter(task: &Task, filter: &TaskFilterSpec) -> bool {
    let status_matches = match filter.status {
        TaskStatusFilter::All => true,
        TaskStatusFilter::Active => !task.is_completed,
        TaskStatusFilter::Completed => task.is_completed,
    };
    let category_matches = match filter.category_id {
        None => true,
        Some(category_id) => task.category_id == category_id,
    };
    status_matches && category_matches
}

fn category_name(id: i64, names: &HashMap<i64, String>) -> String {
    names.get(&id).cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: i64, due: Option<i64>, category: i64, done: bool, topic: &str, created: i64) -> Task {
        Task {
            id,
            workflow_id: 1,
            topic: topic.to_string(),
            description: String::new(),
            due_at: due,
            category_id: category,
            is_completed: done,
            created_at: created,
            updated_at: created,
        }
    }

    fn names() -> HashMap<i64, String> {
        HashMap::from([(1, "General".to_string()), (2, "Urgent".to_string())])
    }

    #[test]
    fn all_known_fields_and_directions_validate() {
        for field in TaskSortField::all_known() {
            for direction in [SortDirection::Asc, SortDirection::Desc] {
                let spec = TaskSortSpec { field, direction };
                assert_eq!(spec.validate(), Ok(()));
            }
        }
    }

    #[test]
    fn rejects_non_positive_category_filter() {
        let bad = TaskFilterSpec {
            status: TaskStatusFilter::All,
            category_id: Some(0),
        };
        assert!(bad.validate().is_err());
        let good = TaskFilterSpec {
            status: TaskStatusFilter::All,
            category_id: Some(1),
        };
        assert_eq!(good.validate(), Ok(()));
    }

    #[test]
    fn due_date_sort_puts_nulls_last_regardless_of_direction() {
        let with_due = task(1, Some(2000), 1, false, "a", 100);
        let earlier = task(2, Some(1000), 1, false, "b", 100);
        let none = task(3, None, 1, false, "c", 100);
        let mut tasks = vec![none.clone(), with_due.clone(), earlier.clone()];
        sort_tasks(
            &mut tasks,
            TaskSortSpec {
                field: TaskSortField::DueDate,
                direction: SortDirection::Asc,
            },
            &names(),
        );
        assert_eq!(
            tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![2, 1, 3]
        );
        sort_tasks(
            &mut tasks,
            TaskSortSpec {
                field: TaskSortField::DueDate,
                direction: SortDirection::Desc,
            },
            &names(),
        );
        assert_eq!(
            tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn status_sort_prefers_incomplete_in_asc() {
        let done = task(1, None, 1, true, "a", 100);
        let pending = task(2, None, 1, false, "b", 100);
        let mut tasks = vec![done, pending];
        sort_tasks(
            &mut tasks,
            TaskSortSpec {
                field: TaskSortField::Status,
                direction: SortDirection::Asc,
            },
            &names(),
        );
        assert_eq!(tasks.iter().map(|t| t.id).collect::<Vec<_>>(), vec![2, 1]);
    }

    #[test]
    fn topic_sort_is_case_insensitive() {
        let upper = task(1, None, 1, false, "Zebra", 100);
        let lower = task(2, None, 1, false, "apple", 100);
        let mut tasks = vec![upper, lower];
        sort_tasks(
            &mut tasks,
            TaskSortSpec {
                field: TaskSortField::Topic,
                direction: SortDirection::Asc,
            },
            &names(),
        );
        assert_eq!(tasks.iter().map(|t| t.id).collect::<Vec<_>>(), vec![2, 1]);
    }

    #[test]
    fn category_sort_uses_category_name() {
        let general = task(1, None, 1, false, "a", 100);
        let urgent = task(2, None, 2, false, "b", 100);
        let mut tasks = vec![urgent, general];
        sort_tasks(
            &mut tasks,
            TaskSortSpec {
                field: TaskSortField::Category,
                direction: SortDirection::Asc,
            },
            &names(),
        );
        assert_eq!(tasks.iter().map(|t| t.id).collect::<Vec<_>>(), vec![1, 2]);
    }

    #[test]
    fn filter_selects_by_status_and_category() {
        let done_general = task(1, None, 1, true, "a", 100);
        let pending_general = task(2, None, 1, false, "b", 100);
        let pending_urgent = task(3, None, 2, false, "c", 100);
        let all = [&done_general, &pending_general, &pending_urgent];
        let active = TaskFilterSpec {
            status: TaskStatusFilter::Active,
            category_id: None,
        };
        assert_eq!(
            all.iter()
                .filter(|t| task_matches_filter(t, &active))
                .map(|t| t.id)
                .collect::<Vec<_>>(),
            vec![2, 3]
        );
        let active_general = TaskFilterSpec {
            status: TaskStatusFilter::Active,
            category_id: Some(1),
        };
        assert_eq!(
            all.iter()
                .filter(|t| task_matches_filter(t, &active_general))
                .map(|t| t.id)
                .collect::<Vec<_>>(),
            vec![2]
        );
    }

    #[test]
    fn unknown_sort_field_is_rejected_at_deserialization() {
        let result: Result<TaskSortSpec, _> =
            serde_json::from_str(r#"{"field":"priority","direction":"asc"}"#);
        assert!(result.is_err());
        let known: TaskSortSpec =
            serde_json::from_str(r#"{"field":"due_date","direction":"desc"}"#).unwrap();
        assert_eq!(
            known,
            TaskSortSpec {
                field: TaskSortField::DueDate,
                direction: SortDirection::Desc
            }
        );
    }
}
