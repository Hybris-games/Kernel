use crate::kernel::commit::journal::Journal;
use crate::kernel::error::kernel_error::KernelError;
use std::sync::Arc;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct CommitPipeline {
    journal: Arc<Journal>,
}

impl CommitPipeline {
    pub fn new() -> Self {
        CommitPipeline {
            journal: Arc::new(Journal::new()),
        }
    }

    pub fn execute(&self, operations: &Vec<String>, hashes: &Vec<Vec<u8>>) -> Result<(), KernelError> {
        if operations.len() != hashes.len() {
            return Err(KernelError::IntegrityError("Operation and hash count mismatch".to_string()));
        }
        for (op, hash) in operations.iter().zip(hashes.iter()) {
            self.journal.log(op, hash)?;
        }
        Ok(())
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;