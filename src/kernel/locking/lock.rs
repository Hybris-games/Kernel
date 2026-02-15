use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

#[derive(Clone, Debug, PartialEq)]
pub enum Lock {
    Shared,
    Exclusive,
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;