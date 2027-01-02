use crate::channel::mpsc::UnboundedReceiver;
use crate::core_compiler::core_compilation_context::CompileInput;
use crate::core_compiler::panic::Panic;
use crate::global::dxb_block::incoming_section::{IncomingSection, OutgoingContextId};
use crate::global::protocol_structures::block_header::BlockType;
use crate::network::block_handler::IncomingSectionReceiver;
use crate::network::com_hub::ComInterfaceReconnectRequest;
use crate::runtime::RuntimeInternal;
use crate::runtime::execution::ExecutionError;
use crate::values::core_values::endpoint::Endpoint;
use crate::values::value_container::ValueContainer;

use crate::core_compiler::value_compiler::compile_value_container;
use crate::global::dxb_block::dxb_builder::DXBBlockBuilder;
use crate::global::dxb_block::incoming_section::OutgoingSectionIndex;
use crate::global::protocol_structures::block_header::BlockId;
use crate::global::protocol_structures::routing_header::EndpointReceivers;
use crate::prelude::*;
use core::result::Result;
use log::{debug, info};

impl RuntimeInternal {
    pub(crate) async fn handle_incoming_sections_task(
        self: Rc<RuntimeInternal>,
        mut sections_receiver: IncomingSectionReceiver,
    ) {
        while let Some(section) = sections_receiver.next().await {
            let queued = &self.com_hub().block_handler.queued_sections;
            queued.update(|count| count.saturating_sub(1));
            let self_clone = self.clone();
            // for embassy, run all sections in the same task to avoid spawning
            // too many tasks
            #[cfg(feature = "embassy_runtime")]
            {
                self_clone.handle_incoming_section_task(section).await;
            }
            // otherwise, run each section in its own task
            #[cfg(not(feature = "embassy_runtime"))]
            {
                // TODO #741: task
                self.task_manager()
                    .register_task(self_clone.handle_incoming_section_task(section));
            }
        }
    }

    pub(crate) async fn handle_reconnect_requests_task(
        self: Rc<RuntimeInternal>,
        mut receiver: UnboundedReceiver<ComInterfaceReconnectRequest>,
    ) {
        while let Some(reconnect_request) = receiver.next().await {
            // for embassy, run all sections in the same task to avoid spawning
            // too many tasks
            #[cfg(feature = "embassy_runtime")]
            {
                self.com_hub().clone().try_reconnect_interface(reconnect_request).await;
            }
            // otherwise, run each section in its own task
            #[cfg(not(feature = "embassy_runtime"))]
            {
                // TODO #741: task
                self.task_manager()
                    .register_task(self.com_hub().clone().try_reconnect_interface(reconnect_request));
            }
        }
    }

    async fn handle_incoming_section_task(self: Rc<RuntimeInternal>, section: IncomingSection) {
        let (result, endpoint, context_id, section_index, mark_debug, expects_no_response) =
            RuntimeInternal::execute_incoming_section(self.clone(), section, None).await;
        match &result {
            Ok(Some(result)) => log::debug!(
                "[{}] Successful Execution result (from {}): {}",
                self.endpoint(),
                endpoint,
                result
            ),
            Ok(None) => log::debug!(
                "[{}] Successful Execution result (from {}): None",
                self.endpoint(),
                endpoint
            ),
            Err(e) => log::warn!("[{}] Execution error (from {}): {e}", self.endpoint(), endpoint),
        }

        if expects_no_response {
            return;
        }

        // send response back to the sender
        let _res =
            RuntimeInternal::send_response_block(self.clone(), result, endpoint, context_id, section_index, mark_debug)
                .await;
        // TODO #231: handle errors in sending response
    }

    #[allow(clippy::await_holding_refcell_ref)]
    async fn send_response_block(
        self: Rc<RuntimeInternal>,
        result: Result<Option<ValueContainer>, ExecutionError>,
        receiver_endpoint: Endpoint,
        context_id: OutgoingContextId,
        section_index: OutgoingSectionIndex,
        mark_debug: bool,
    ) -> Result<(), EndpointReceivers> {
        debug!("send response, context_id: {context_id:?}, receiver: {receiver_endpoint}");

        let (block, receivers) = {
            let lookup = self.pointer_availability_lookup();
            let receivers = vec![receiver_endpoint.clone()];
            let compile_input = CompileInput::new(&lookup, &receivers);

            let dxb = match result {
                Ok(value) => {
                    // info!("Sending result value {:?}", value);
                    if let Some(value) = &value {
                        let mut cache = self.shared_references_cache_mut();
                        let res = compile_value_container(value, compile_input, &mut cache);
                        drop(lookup);
                        drop(cache);

                        self.clone()
                            .register_shared_containers_for_single_endpoint(&receiver_endpoint, res.shared_values);

                        res.dxb
                    } else {
                        vec![]
                    }
                }
                Err(e) => {
                    info!("Execution error (on {}): {}", self.endpoint(), e);
                    let mut cache = self.shared_references_cache_mut();
                    Panic::new(e.to_string()).to_bytes(compile_input, &mut cache)
                }
            };

            let block_id = BlockId {
                context_id,
                section_index,
                block_number: 0,
            };

            DXBBlockBuilder::new(self.endpoint().clone(), block_id)
                .with_block_type(BlockType::Response)
                .with_is_end_of_context(true)
                .with_is_end_of_section(true)
                .with_is_debug_block(mark_debug)
                .with_body(&dxb)
                .build_for_receivers(core::slice::from_ref(&receiver_endpoint))
                .await
        };

        self.com_hub().send_own_block_async(&block, receivers).await
    }
}
