pub mod transaction;
pub mod transaction_code;
pub mod execution;
pub mod state;
pub mod registry;

use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};
pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;