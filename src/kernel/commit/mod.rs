pub mod commit_pipeline;
pub mod rollback_pipeline;
pub mod journal;

use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;