use crate::kernel::error::kernel_error::KernelError;
use std::fs::File;
use std::io::Write;
use std::sync::Mutex;
use ring::digest::{Context as DigestContext, SHA256};
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// WriteAheadLog ensures durability by logging operations ahead of commits with hash verification.
pub struct WriteAheadLog {
    file: Mutex<File>,
}

impl WriteAheadLog {
    pub fn new() -> Self {
        let file = File::create("wal.log").unwrap();
        WriteAheadLog {
            file: Mutex::new(file),
        }
    }

    pub fn log(&self, operations: &Vec<String>, hashes: &Vec<Vec<u8>>) -> Result<(), KernelError> {
        if operations.len() != hashes.len() {
            return Err(KernelError::IntegrityError("Mismatch in operations and hashes".to_string()));
        }
        let mut file = self.file.lock().unwrap();
        for (op, hash) in operations.iter().zip(hashes.iter()) {
            let mut context = DigestContext::new(&SHA256);
            context.update(op.as_bytes());
            let computed = context.finish().as_ref().to_vec();
            if computed != *hash {
                return Err(KernelError::IntegrityError("WAL hash mismatch".to_string()));
            }
            writeln!(file, "{} | Hash: {:?}", op, hash).map_err(|e| KernelError::IoError(e))?;
        }
        file.flush().map_err(|e| KernelError::IoError(e))
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;