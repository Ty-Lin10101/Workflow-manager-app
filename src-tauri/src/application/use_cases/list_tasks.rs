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
        let _ = (&self.reader, workflow_id, sort, filter);
        unimplemented!("Phase 1 stub")
    }
}
