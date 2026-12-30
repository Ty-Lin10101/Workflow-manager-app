use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::WorkflowReader;
use crate::domain::entities::Workflow;

pub struct ListWorkflows {
    reader: Arc<dyn WorkflowReader>,
}

impl ListWorkflows {
    pub fn new(reader: Arc<dyn WorkflowReader>) -> Self {
        Self { reader }
    }

    pub fn handle(&self) -> Result<Vec<Workflow>, AppError> {
        self.reader.list()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::mocks::MockWorkflowRepo;

    fn workflow(id: i64, name: &str, position: i64) -> Workflow {
        Workflow {
            id,
            name: name.to_string(),
            color: None,
            position,
            created_at: id * 100,
            updated_at: id * 100,
        }
    }

    #[test]
    fn handle_returns_empty_list_when_none_exist() {
        let mock = Arc::new(MockWorkflowRepo::new());
        let use_case = ListWorkflows::new(mock.clone());
        assert_eq!(use_case.handle().unwrap(), Vec::new());
    }

    #[test]
    fn handle_returns_all_workflows_ordered_by_position() {
        let mock = Arc::new(MockWorkflowRepo::new());
        for workflow in [
            workflow(1, "Third", 30),
            workflow(2, "First", 10),
            workflow(3, "Second", 20),
        ] {
            mock.seed(workflow).unwrap();
        }
        let use_case = ListWorkflows::new(mock.clone());
        let listed = use_case.handle().unwrap();
        assert_eq!(
            listed.iter().map(|w| w.name.as_str()).collect::<Vec<_>>(),
            vec!["First", "Second", "Third"]
        );
    }
}
