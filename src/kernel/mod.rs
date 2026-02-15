pub mod engine;
pub mod dispatcher;
pub mod context;
pub mod session;
pub mod logical_unit_of_work;

pub mod transaction;
pub mod commit;
pub mod locking;
pub mod storage;
pub mod module;
pub mod memory;
pub mod audit;
pub mod security;
pub mod error;

#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub author: &'static str,
    pub email: &'static str,
}

pub const CLASS_INFO: ClassInfo = ClassInfo {
    author: "Alex Guy Yann Le Roy",
    email: "alex.leroy@cipron.eu",
};