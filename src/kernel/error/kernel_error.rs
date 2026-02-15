use thiserror::Error;
use std::io::Error as IoError;

#[derive(Error, Debug)]
pub enum KernelError {
    #[error("IO error: {0}")]
    IoError(IoError),
    #[error("Lock error: {0}")]
    LockError(String),
    #[error("Module error: {0}")]
    ModuleError(String),
    #[error("Security error: {0}")]
    SecurityError(String),
    #[error("Integrity error: {0}")]
    IntegrityError(String),
    #[error("Execution error: {0}")]
    ExecutionError(String),
    #[error("Invalid transaction code: {0}")]
    InvalidTransactionCode(String),
    #[error("Panic captured: {0}")]
    PanicError(String),
}

use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;