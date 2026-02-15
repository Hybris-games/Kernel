use crate::kernel::commit::commit_pipeline::CommitPipeline;
use crate::kernel::error::kernel_error::KernelError;
use std::sync::Arc;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct LogicalUnitOfWork {
    commit_pipeline: Arc<CommitPipeline>,
    operations: Vec<String>,
    hashed_ops: Vec<Vec<u8>>,
}

impl LogicalUnitOfWork {
    pub fn new() -> Self {
        LogicalUnitOfWork {
            commit_pipeline: Arc::new(CommitPipeline::new()),
            operations: Vec::new(),
            hashed_ops: Vec::new(),
        }
    }

    pub fn add_operation(&mut self, op: String) {
        use ring::digest::{Context as DigestContext, SHA256};
        let mut context = DigestContext::new(&SHA256);
        context.update(op.as_bytes());
        let hash = context.finish().as_ref().to_vec();
        self.operations.push(op);
        self.hashed_ops.push(hash);
    }

    pub fn commit(&self) -> Result<(), KernelError> {
        self.commit_pipeline.execute(&self.operations, &self.hashed_ops)
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;