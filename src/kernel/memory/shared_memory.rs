use std::sync::{Arc, RwLock};
use std::collections::HashMap;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct SharedMemory {
    data: Arc<RwLock<HashMap<String, Vec<u8>>>>,
}

impl SharedMemory {
    pub fn new() -> Self {
        SharedMemory {
            data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn write(&self, key: String, value: Vec<u8>) {
        let mut data = self.data.write().unwrap();
        data.insert(key, value);
    }

    pub fn read(&self, key: &str) -> Option<Vec<u8>> {
        let data = self.data.read().unwrap();
        data.get(key).cloned()
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;