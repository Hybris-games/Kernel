// src/kernel/locking/lock_manager.rs
use crate::kernel::locking::lock_table::LockTable;
use crate::kernel::locking::lock::Lock;
use crate::kernel::error::kernel_error::KernelError;
use std::sync::Arc;
use ring::digest::{Context as DigestContext, SHA256};
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// LockManager handles concurrency control with hashed resource identifiers.
pub struct LockManager {
    lock_table: Arc<LockTable>,
}

impl LockManager {
    pub fn new() -> Self {
        LockManager {
            lock_table: Arc::new(LockTable::new()),
        }
    }

    pub fn acquire(&self, resource: String, lock_type: Lock) -> Result<(), KernelError> {
        let hashed_resource = self.hash_resource(&resource);
        self.lock_table.add_lock(hashed_resource, lock_type)
    }

    pub fn release(&self, resource: String) -> Result<(), KernelError> {
        let hashed_resource = self.hash_resource(&resource);
        self.lock_table.remove_lock(&hashed_resource)
    }

    fn hash_resource(&self, resource: &str) -> String {
        let mut context = DigestContext::new(&SHA256);
        context.update(resource.as_bytes());
        let hash = context.finish();
        hex::encode(hash.as_ref())
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;