// src/kernel/engine.rs
use std::sync::{Arc, Mutex};
use std::panic;
use tokio::sync::mpsc;
use tonic::{Request, Response, Status, async_trait};
use prost::Message;
use ring::digest::{Context as DigestContext, SHA256};
use crate::kernel::dispatcher::Dispatcher;
use crate::kernel::context::KernelContext;
use crate::kernel::session::Session;
use crate::kernel::logical_unit_of_work::LogicalUnitOfWork;
use crate::kernel::transaction::transaction_code::TransactionCode;
use crate::kernel::transaction::registry::TransactionRegistry;
use crate::kernel::commit::commit_pipeline::CommitPipeline;
use crate::kernel::locking::lock_manager::LockManager;
use crate::kernel::storage::storage_engine::StorageEngine;
use crate::kernel::module::module_registry::ModuleRegistry;
use crate::kernel::memory::shared_memory::SharedMemory;
use crate::kernel::audit::audit_engine::AuditEngine;
use crate::kernel::security::authorization::Authorization;
use crate::kernel::error::kernel_error::KernelError;
use crate::kernel::{ClassInfo, CLASS_INFO as KERNEL_CLASS_INFO};

// KernelEngine is the central component managing the ERP kernel's operations, including gRPC service integration and transaction processing.
pub struct KernelEngine {
    dispatcher: Arc<Dispatcher>,
    context: Arc<Mutex<KernelContext>>,
    sessions: Arc<Mutex<Vec<Session>>>,
    luws: Arc<Mutex<Vec<LogicalUnitOfWork>>>,
    transaction_registry: Arc<TransactionRegistry>,
    commit_pipeline: Arc<CommitPipeline>,
    lock_manager: Arc<LockManager>,
    storage_engine: Arc<StorageEngine>,
    module_registry: Arc<ModuleRegistry>,
    shared_memory: Arc<SharedMemory>,
    audit_engine: Arc<AuditEngine>,
    authorization: Arc<Authorization>,
    panic_tx: mpsc::Sender<String>,
}

// SetupRequest message for gRPC setup endpoint.
#[derive(Clone, PartialEq, Message)]
pub struct SetupRequest {
    #[prost(string, tag = "1")]
    pub config: String,
    #[prost(bytes, tag = "2")]
    pub auth_hash: Vec<u8>,  // Hashed authentication for setup
}

// SetupResponse message for gRPC setup endpoint.
#[derive(Clone, PartialEq, Message)]
pub struct SetupResponse {
    #[prost(bool, tag = "1")]
    pub success: bool,
    #[prost(string, tag = "2")]
    pub message: String,
}

// ExecuteTransactionRequest message for gRPC transaction execution.
#[derive(Clone, PartialEq, Message)]
pub struct ExecuteTransactionRequest {
    #[prost(string, tag = "1")]
    pub tcode: String,
    #[prost(bytes, tag = "2")]
    pub session_hash: Vec<u8>,
}

// ExecuteTransactionResponse message for gRPC transaction execution.
#[derive(Clone, PartialEq, Message)]
pub struct ExecuteTransactionResponse {
    #[prost(bool, tag = "1")]
    pub success: bool,
    #[prost(string, tag = "2")]
    pub result: String,
}

// KernelService trait for gRPC service definition.
#[tonic::async_trait]
pub trait KernelService {
    async fn setup(&self, request: Request<SetupRequest>) -> Result<Response<SetupResponse>, Status>;
    async fn execute_transaction(&self, request: Request<ExecuteTransactionRequest>) -> Result<Response<ExecuteTransactionResponse>, Status>;
}

impl KernelEngine {
    // Creates a new instance of KernelEngine with all components initialized.
    pub fn new(panic_tx: mpsc::Sender<String>) -> Self {
        let dispatcher = Arc::new(Dispatcher::new());
        let context = Arc::new(Mutex::new(KernelContext::new()));
        let sessions = Arc::new(Mutex::new(Vec::new()));
        let luws = Arc::new(Mutex::new(Vec::new()));
        let transaction_registry = Arc::new(TransactionRegistry::new());
        let commit_pipeline = Arc::new(CommitPipeline::new());
        let lock_manager = Arc::new(LockManager::new());
        let storage_engine = Arc::new(StorageEngine::new());
        let module_registry = Arc::new(ModuleRegistry::new());
        let shared_memory = Arc::new(SharedMemory::new());
        let audit_engine = Arc::new(AuditEngine::new());
        let authorization = Arc::new(Authorization::new());

        KernelEngine {
            dispatcher,
            context,
            sessions,
            luws,
            transaction_registry,
            commit_pipeline,
            lock_manager,
            storage_engine,
            module_registry,
            shared_memory,
            audit_engine,
            authorization,
            panic_tx,
        }
    }

    // Sets up the kernel panic handler to capture and log panics.
    pub fn set_panic_hook(&self) {
        let panic_tx = self.panic_tx.clone();
        panic::set_hook(Box::new(move |panic_info| {
            let message = format!("Kernel panic: {:?}", panic_info);
            panic_tx.try_send(message).ok();
        }));
    }

    // Hashes input data using SHA256 for security purposes.
    pub fn hash_data(&self, data: &[u8]) -> Vec<u8> {
        let mut context = DigestContext::new(&SHA256);
        context.update(data);
        context.finish().as_ref().to_vec()
    }

    // Validates if a transaction code exists in the registry.
    pub fn validate_tcode(&self, tcode: &TransactionCode) -> Result<(), KernelError> {
        if self.transaction_registry.exists(tcode) {
            Ok(())
        } else {
            Err(KernelError::InvalidTransactionCode("Transaction code does not exist".to_string()))
        }
    }
}

// Implementation of KernelService for KernelEngine.
#[async_trait]
impl KernelService for KernelEngine {
    // Handles the gRPC setup request, configuring the kernel context with validation.
    async fn setup(&self, request: Request<SetupRequest>) -> Result<Response<SetupResponse>, Status> {
        let inner = request.into_inner();
        let config = inner.config;
        let auth_hash = inner.auth_hash;
        if self.hash_data(b"setup_key") != auth_hash {
            return Err(Status::unauthenticated("Invalid auth hash"));
        }
        let mut ctx = self.context.lock().unwrap();
        ctx.configure(&config);
        Ok(Response::new(SetupResponse { success: true, message: "Setup complete".to_string() }))
    }

    // Handles the gRPC execute transaction request, validating and processing modular transactions.
    async fn execute_transaction(&self, request: Request<ExecuteTransactionRequest>) -> Result<Response<ExecuteTransactionResponse>, Status> {
        let inner = request.into_inner();
        let tcode_str = inner.tcode;
        let session_hash = inner.session_hash;
        let tcode = TransactionCode::from_string(&tcode_str).map_err(|e| Status::invalid_argument(e.to_string()))?;
        self.validate_tcode(&tcode).map_err(|e| Status::not_found(e.to_string()))?;
        let session = Session::from_hash(session_hash);
        let mut sessions_guard = self.sessions.lock().unwrap();
        sessions_guard.push(session);
        let luw = LogicalUnitOfWork::new();
        let mut luws_guard = self.luws.lock().unwrap();
        luws_guard.push(luw);
        self.dispatcher.dispatch(tcode.clone()).map_err(|e| Status::internal(e.to_string()))?;
        let id = self.transaction_registry.register(crate::kernel::transaction::transaction::Transaction::new(tcode));
        self.audit_engine.log(&format!("Executed transaction ID: {:?}", id));
        Ok(Response::new(ExecuteTransactionResponse { success: true, result: "Transaction executed".to_string() }))
    }
}

pub const CLASS_INFO: ClassInfo = KERNEL_CLASS_INFO;