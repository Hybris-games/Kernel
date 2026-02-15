use crate::kernel::locking::lock::Lock;
use crate::kernel::error::kernel_error::KernelError;
use std::collections::HashMap;
use std::sync::Mutex;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct LockTable {
    locks: Mutex<HashMap<String, Lock>>,
}

impl LockTable {
    pub fn new() -> Self {
        LockTable {
            locks: Mutex::new(HashMap::new()),
        }
    }

    pub fn add_lock(&self, resource: String, lock_type: Lock) -> Result<(), KernelError> {
        let mut locks = self.locks.lock().unwrap();
        if locks.contains_key(&resource) {
            return Err(KernelError::LockError("Resource already locked".to_string()));
        }
        locks.insert(resource, lock_type);
        Ok(())
    }

    pub fn remove_lock(&self, resource: &str) -> Result<(), KernelError> {
        let mut locks = self.locks.lock().unwrap();
        if locks.remove(resource).is_none() {
            return Err(KernelError::LockError("No lock to release".to_string()));
        }
        Ok(())
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;