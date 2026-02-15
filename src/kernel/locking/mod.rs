pub mod lock_manager;
pub mod lock;
pub mod lock_table;

use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;