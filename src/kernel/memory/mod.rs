pub mod shared_memory;
pub mod buffer_pool;

use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;