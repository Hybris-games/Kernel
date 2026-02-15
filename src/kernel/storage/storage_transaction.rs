use ring::digest::{Context as DigestContext, SHA256};
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct StorageTransaction {
    pub operations: Vec<String>,
    pub hashed_ops: Vec<Vec<u8>>,
}

impl StorageTransaction {
    pub fn new() -> Self {
        StorageTransaction {
            operations: Vec::new(),
            hashed_ops: Vec::new(),
        }
    }

    pub fn add_operation(&mut self, op: String) {
        let mut context = DigestContext::new(&SHA256);
        context.update(op.as_bytes());
        let hash = context.finish().as_ref().to_vec();
        self.operations.push(op);
        self.hashed_ops.push(hash);
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;