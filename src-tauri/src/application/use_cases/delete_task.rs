use std::sync::Arc;

use crate::application::error::AppError;
use crate::application::ports::TaskWriter;

pub struct DeleteTask {
    writer: Arc<dyn TaskWriter>,
}

impl DeleteTask {
    pub fn new(writer: Arc<dyn TaskWriter>) -> Self {
        Self { writer }
    }

    pub fn handle(&self, id: i64) -> Result<(), AppError> {
        let _ = (&self.writer, id);
        unimplemented!("Phase 1 stub")
    }
}
