use std::collections::HashMap;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct KernelContext {
    config: HashMap<String, String>,
}

impl KernelContext {
    pub fn new() -> Self {
        KernelContext {
            config: HashMap::new(),
        }
    }

    pub fn configure(&mut self, config: &str) {
        for line in config.lines() {
            if let Some((key, value)) = line.split_once('=') {
                self.config.insert(key.trim().to_string(), value.trim().to_string());
            }
        }
    }

    pub fn get_config(&self, key: &str) -> Option<&String> {
        self.config.get(key)
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;