use std::collections::HashMap;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// ModuleContext provides contextual data for module execution.
pub struct ModuleContext {
    data: HashMap<String, String>,
}

impl ModuleContext {
    pub fn new() -> Self {
        ModuleContext {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;