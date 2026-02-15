use std::str::FromStr;
use crate::kernel::error::kernel_error::KernelError;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TransactionCode {
    VA01,
    VA02,
    VA03,
    Custom(String),
}

impl TransactionCode {
    pub fn from_string(s: &str) -> Result<Self, KernelError> {
        match s {
            "VA01" => Ok(TransactionCode::VA01),
            "VA02" => Ok(TransactionCode::VA02),
            "VA03" => Ok(TransactionCode::VA03),
            _ => Ok(TransactionCode::Custom(s.to_string())),
        }
    }
}

impl FromStr for TransactionCode {
    type Err = KernelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_string(s)
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;