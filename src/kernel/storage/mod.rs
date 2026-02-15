pub mod storage_engine;
pub mod storage_transaction;
pub mod write_ahead_log;

use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;