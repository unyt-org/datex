#[cfg(feature = "compiler")]
use crate::compiler::scope::CompilationScope;
use crate::{
    global::dxb_block::incoming_section::OutgoingContextId,
    prelude::*,
    runtime::{
        Runtime,
        execution::context::{ExecutionContext, ExecutionMode},
    },
    values::core_values::endpoint::Endpoint,
};
use core::cell::RefCell;
use crate::global::protocol_structures::block_header::BlockId;
use crate::network::block_handler::BlockHandler;

#[derive(Debug, Clone)]
pub struct RemoteExecutionContext {
    #[cfg(feature = "compiler")]
    pub compile_scope: CompilationScope,
    pub target: RemoteExecutionTarget,
    pub execution_mode: ExecutionMode,
    pub runtime: Runtime,
}

#[derive(Debug, Clone)]
pub struct RemoteExecutionTarget {
    endpoints: Vec<Endpoint>,
    pub context_id: Rc<RefCell<Option<OutgoingContextId>>>,
    pub next_block_number: RefCell<u16>,
    pub next_section_index: RefCell<u16>,
}

impl RemoteExecutionTarget {
    pub fn new(endpoints: Vec<Endpoint>) -> Self {
        RemoteExecutionTarget {
            endpoints,
            context_id: Rc::new(RefCell::new(None)),
            next_block_number: RefCell::new(0),
            next_section_index: RefCell::new(0),
        }
    }
    pub fn endpoints(&self) -> &[Endpoint] {
        &self.endpoints
    }

    /// Generates the next block ID for the remote execution context.
    /// Uses the existing context ID if available, otherwise generates a new one.
    /// Increments the block number and section index for each call, wrapping around on overflow.
    pub fn get_next_block_id(&self, block_handler: &BlockHandler) -> BlockId {
        let context_id = {
            let mut context_ref =
                self.context_id.borrow_mut();
            context_ref.unwrap_or_else(|| {
                let id = block_handler.get_new_context_id();
                // if the context_id is not set, we create a new one
                *context_ref = Some(id);
                id
            })
        };

        let mut block_number = self.next_block_number.borrow_mut();
        let mut section_index = self.next_section_index.borrow_mut();
        let id = BlockId {
            context_id,
            section_index: *section_index,
            block_number: *block_number,
        };
        *block_number = block_number.wrapping_add(1);
        *section_index = section_index.wrapping_add(1);
        id
    }
}

impl RemoteExecutionContext {
    /// Creates a new remote execution context with the given endpoint.
    pub fn new(
        endpoints: Vec<Endpoint>,
        execution_mode: ExecutionMode,
        runtime: Runtime,
    ) -> Self {
        RemoteExecutionContext {
            #[cfg(feature = "compiler")]
            compile_scope: CompilationScope::new(execution_mode),
            target: RemoteExecutionTarget::new(endpoints),
            execution_mode,
            runtime,
        }
    }

    /// Adds an endpoint to the remote execution context if it doesn't already exist.
    pub fn add_endpoint(&mut self, endpoint: Endpoint) {
        if self.endpoints().contains(&endpoint) {
            return;
        }
        self.endpoints_mut().push(endpoint);
    }

    pub fn endpoints(&self) -> &[Endpoint] {
        &self.target.endpoints
    }
    pub fn endpoints_mut(&mut self) -> &mut Vec<Endpoint> {
        &mut self.target.endpoints
    }

    /// Sets the endpoints for the remote execution context.
    /// # Safety
    /// The caller must ensure that the endpoints vector is not empty.
    pub unsafe fn set_endpoints(&mut self, endpoints: Vec<Endpoint>) {
        if endpoints.is_empty() {
            panic!("RemoteExecutionContext: endpoints cannot be empty");
        } else {
            self.target.endpoints = endpoints;
        }
    }
}

impl ExecutionContext {
    pub fn remote(endpoints: Vec<Endpoint>, runtime: Runtime) -> Self {
        ExecutionContext::Remote(RemoteExecutionContext::new(
            endpoints,
            ExecutionMode::Static,
            runtime,
        ))
    }

    pub fn remote_unbounded(
        endpoints: Vec<Endpoint>,
        runtime: Runtime,
    ) -> Self {
        ExecutionContext::Remote(RemoteExecutionContext::new(
            endpoints,
            ExecutionMode::unbounded(),
            runtime,
        ))
    }
}
