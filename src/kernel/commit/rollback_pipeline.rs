use crate::kernel::commit::journal::Journal;
use crate::kernel::error::kernel_error::KernelError;
use std::sync::Arc;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct RollbackPipeline {
    journal: Arc<Journal>,
}

impl RollbackPipeline {
    pub fn new() -> Self {
        RollbackPipeline {
            journal: Arc::new(Journal::new()),
        }
    }

    pub fn execute(&self, operations: &Vec<String>) -> Result<(), KernelError> {
        for op in operations.iter().rev() {
            self.journal.undo(op)?;
        }
        Ok(())
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;