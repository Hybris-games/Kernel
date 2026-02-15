use std::fs::File;
use std::io::Write;
use std::sync::Mutex;
use chrono::Utc;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct AuditEngine {
    file: Mutex<File>,
}

impl AuditEngine {
    pub fn new() -> Self {
        let file = File::create("audit.log").unwrap();
        AuditEngine {
            file: Mutex::new(file),
        }
    }

    pub fn log(&self, entry: &str) {
        let timestamp = Utc::now().to_rfc3339();
        let mut file = self.file.lock().unwrap();
        writeln!(file, "[{}] {}", timestamp, entry).ok();
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;