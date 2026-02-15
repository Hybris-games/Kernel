use crate::kernel::error::kernel_error::KernelError;
use std::fs::File;
use std::io::{Write};
use std::sync::Mutex;
use ring::digest::{Context as DigestContext, SHA256};
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

pub struct Journal {
    file: Mutex<File>,
}

impl Journal {
    pub fn new() -> Self {
        let file = File::create("journal.log").map_err(|e| KernelError::IoError(e)).unwrap();
        Journal {
            file: Mutex::new(file),
        }
    }

    pub fn log(&self, op: &str, expected_hash: &Vec<u8>) -> Result<(), KernelError> {
        let mut context = DigestContext::new(&SHA256);
        context.update(op.as_bytes());
        let computed_hash = context.finish().as_ref().to_vec();
        if &computed_hash != expected_hash {
            return Err(KernelError::IntegrityError("Hash mismatch".to_string()));
        }
        let mut file = self.file.lock().unwrap();
        writeln!(file, "{} | Hash: {:?}", op, expected_hash).map_err(|e| KernelError::IoError(e))
    }

    pub fn undo(&self, op: &str) -> Result<(), KernelError> {
        let mut file = self.file.lock().unwrap();
        writeln!(file, "Undo: {}", op).map_err(|e| KernelError::IoError(e))
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;