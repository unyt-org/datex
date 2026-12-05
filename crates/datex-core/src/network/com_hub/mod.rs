//! This module contains the implementation of the Communication Hub (ComHub) for DATEX, which is responsible for managing network communication.
use crate::{
    channel::mpsc::UnboundedSender,
    collections::HashMap,
    global::protocol_structures::{
        block_header::BlockType, serializable::Serializable,
    },
    network::com_hub::{
        errors::{
            ComHubError, SignatureValidationError,
            SocketEndpointRegistrationError,
        },
        managers::com_interface_manager::ComInterfaceManager,
        network_response::{
            Response, ResponseError, ResponseOptions,
            ResponseResolutionStrategy,
        },
        options::ComHubOptions,
    },
    task,
};

use crate::prelude::*;

pub mod managers;

pub mod metadata;
use crate::network::com_hub::managers::socket_manager::{
    ComInterfaceSocketManager, SocketCloseReceiver, SocketData,
};

pub mod errors;
pub mod network_response;

pub mod network_tracing;
use crate::network::com_interfaces::com_interface::socket::ComInterfaceSocketUUID;
use core::{
    cell::{RefCell, UnsafeCell},
    cmp::PartialEq,
    fmt::{Debug, Formatter},
    panic,
    result::Result,
};
use itertools::Itertools;
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};

pub mod options;
use crate::{
    network::{
        block_handler::{BlockHandler, BlockHistoryData},
        com_hub::network_tracing::{
            NetworkTraceHop, NetworkTraceHopDirection, NetworkTraceHopSocket,
        },
    },
    values::core_values::endpoint::Endpoint,
};
pub mod com_hub_interface;
mod com_hub_socket;
pub mod key_manager;
#[cfg(test)]
pub mod test_utils;

use strum_macros::Display;

use crate::{
    collections::HashSet,
    global::{
        dxb_block::{
            dxb_builder::DXBBlockBuilder, dxb_parsed::ParsedDXBBlock,
            dxb_raw::RawDXBBlock, error::DXBBlockParseError,
            global_block_id::GlobalBlockId, incoming_section::IncomingSection,
            keys::PeerPublicSignatureKey,
            unaddressed_dxb_block::UnaddressedDXBBlock,
        },
        protocol_structures::{
            block_header::{BlockHeader, BlockId},
            routing_header::{EndpointReceivers, Receivers},
        },
    },
    network::{
        block_handler::IncomingSectionSender,
        com_hub::{
            key_manager::{KeyManager, own_endpoint_keys::OwnEndpointKeys},
            managers::com_interface_manager::{
                InterfaceCloseInfo, InterfaceCloseReceiver, InterfaceInfo,
            },
        },
        com_interfaces::{
            block_collector::BlockCollector,
            com_interface::{
                ComInterfaceUUID,
                factory::{
                    CloseAsyncCallback, ComInterfaceConfiguration,
                    SendCallback, SendFailure, SendSuccess, SocketDataIterator,
                    SocketProperties,
                },
                properties::InterfaceDirection,
            },
        },
    },
    runtime::Runtime,
    task::sleep,
    utils::{
        async_iterators::async_next_pin_box,
        semaphore::{Semaphore, SemaphorePermit},
        task_manager::TaskManager,
        uuid::UUID,
    },
    values::value::Value,
};
use async_select::select;
use datex_macros_internal::Datex;
use futures::channel::{oneshot, oneshot::Sender};
use futures_util::FutureExt;

/// Represents the direction of a block, either incoming or outgoing, used in the block interceptor callback.
#[derive(Datex, Debug, Clone, Copy, Display)]
#[datex(structural)]
pub enum BlockDirection {
    Incoming,
    Outgoing,
}

/// Represents a captured block along with its associated socket UUID and direction (incoming or outgoing).
#[derive(Debug, Clone)]
pub struct CapturedBlock<'a> {
    pub block: &'a [u8],
    pub socket_uuid: &'a ComInterfaceSocketUUID,
    pub direction: BlockDirection,
}

pub struct BlockInterceptor {
    callback: Box<RefCell<dyn FnMut(CapturedBlock) + 'static>>,
    include_debug_blocks: bool,
}

impl BlockInterceptor {
    pub fn new<F>(callback: F, include_debug_blocks: bool) -> Self
    where
        F: FnMut(CapturedBlock) + 'static,
    {
        BlockInterceptor {
            callback: Box::new(RefCell::new(callback)),
            include_debug_blocks,
        }
    }

    /// Captures a block and invokes the interceptor's callback if the block is not a debug block or if debug blocks are included.
    pub fn capture_block(
        &self,
        block: &[u8],
        block_header: &BlockHeader,
        socket_uuid: &ComInterfaceSocketUUID,
        direction: BlockDirection,
    ) {
        if !self.include_debug_blocks
            && block_header.flags_and_timestamp.is_debug_block()
        {
            return;
        }
        (self.callback.borrow_mut())(CapturedBlock {
            block,
            socket_uuid,
            direction,
        });
    }
}

#[derive(Debug, Clone)]
pub enum ComInterfaceReconnectRequest {
    /// Request removing a currently registered interface and trying to reconnect
    RegisteredInterface { uuid: ComInterfaceUUID },
    /// Request reconnection loop for a new interface
    NewInterface {
        interface_type: String,
        setup_data: Box<Value>,
        priority: InterfacePriority,
    },
}
impl ComInterfaceReconnectRequest {
    pub fn new(
        interface_type: String,
        setup_data: Value,
        priority: InterfacePriority,
    ) -> Self {
        ComInterfaceReconnectRequest::NewInterface {
            interface_type,
            setup_data: Box::new(setup_data),
            priority,
        }
    }
    pub fn new_registered(uuid: ComInterfaceUUID) -> Self {
        ComInterfaceReconnectRequest::RegisteredInterface { uuid }
    }
}

pub struct ComHub {
    /// the runtime endpoint of the hub (@me)
    pub endpoint: UnsafeCell<Endpoint>,

    /// ComHub configuration options
    pub options: ComHubOptions,

    socket_manager: ComInterfaceSocketManager,
    interfaces_manager: ComInterfaceManager,

    pub block_handler: BlockHandler,

    block_interceptors: RefCell<HashMap<UUID, BlockInterceptor>>,

    /// Limits how many received blocks are processed concurrently, see
    /// [ComHubOptions::max_concurrent_incoming_blocks]
    incoming_block_permits: Rc<Semaphore>,

    /// Sender that requests reconnect task to be spawned on this [ComHub] - requests are spawned externally with by calling [Self::try_reconnect_interface] with an [Rc<ComHub>]
    pub reconnect_interface_sender:
        RefCell<UnboundedSender<ComInterfaceReconnectRequest>>,

    /// List of interfaces that are currently being reconnected, only used for debugging purposes
    reconnecting_interfaces: RefCell<HashMap<ComInterfaceUUID, InterfaceInfo>>,

    pub task_manager: TaskManager,

    /// Optional runtime for the ComHub, required for network tracing. TODO: find a better solution, comhub should not need to reference runtime
    pub(crate) runtime: RefCell<Option<Runtime>>,

    /// Key manager for handling and storing cryptographic keys and signatures
    pub key_manager: KeyManager,

    /// Endpoints for which there is an open WhoAreYou request
    /// Used to send only one WhoAreYou request per endpoint at a time.
    pending_key_requests:
        RefCell<HashMap<Endpoint, Vec<Sender<Result<(), ()>>>>>,
}

/// Removes the pending key request for an endpoint when dropped and notifies all waiters
struct PendingKeyRequestGuard<'a> {
    com_hub: &'a ComHub,
    endpoint: Endpoint,
    result: Result<(), ()>,
}

impl Drop for PendingKeyRequestGuard<'_> {
    fn drop(&mut self) {
        let waiters = self
            .com_hub
            .pending_key_requests
            .borrow_mut()
            .remove(&self.endpoint)
            .unwrap_or_default();
        for waiter in waiters {
            let _ = waiter.send(self.result);
        }
    }
}

impl Debug for ComHub {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ComHub")
            .field("endpoint", &self.endpoint)
            .field("options", &self.options)
            .finish()
    }
}

#[derive(
    Datex,
    Debug,
    Clone,
    Copy,
    Ord,
    PartialOrd,
    Eq,
    PartialEq,
    Serialize,
    Deserialize,
)]
#[datex(structural)]
/// The priority of an interface, which determines the order in which interfaces are used for routing fallback logic.
pub enum InterfacePriority {
    /// The interface will not be used for fallback routing if no other interface is available
    /// This is useful for interfaces which cannot communicate with the outside world or are not
    /// capable of redirecting large amounts of data
    None,
    /// The interface will be used for fallback routing if no other interface is available,
    /// depending on the defined priority
    /// A higher number means a higher priority
    Priority(u16),
}

impl From<Option<u16>> for InterfacePriority {
    fn from(value: Option<u16>) -> Self {
        match value {
            Some(priority) => InterfacePriority::Priority(priority),
            None => InterfacePriority::default(),
        }
    }
}

impl Default for InterfacePriority {
    fn default() -> Self {
        InterfacePriority::Priority(0)
    }
}

pub struct ReceiveBlockPreprocessResult {
    relayed_block: Option<RawDXBBlock>,
    own_received_block: Option<ParsedDXBBlock>,
    block_id_for_history: Option<GlobalBlockId>,
    is_for_own: bool,
}

#[derive(Debug)]
pub enum ReceiveBlockError {
    SignatureValidationError(SignatureValidationError),
    BlockParseError(DXBBlockParseError),
}

impl From<SignatureValidationError> for ReceiveBlockError {
    fn from(value: SignatureValidationError) -> Self {
        ReceiveBlockError::SignatureValidationError(value)
    }
}
impl From<DXBBlockParseError> for ReceiveBlockError {
    fn from(value: DXBBlockParseError) -> Self {
        ReceiveBlockError::BlockParseError(value)
    }
}

pub type ReceiveBlockResult = Result<Option<ParsedDXBBlock>, ReceiveBlockError>;

impl ComHub {
    pub fn create(
        endpoint: impl Into<Endpoint>,
        keys: OwnEndpointKeys,
        incoming_sections_sender: IncomingSectionSender,
        com_interface_reconnect_request_sender: UnboundedSender<
            ComInterfaceReconnectRequest,
        >,
        block_history_capacity: usize,
    ) -> (Rc<ComHub>, impl Future<Output = ()> + 'static) {
        let (task_manager, task_future) = TaskManager::create();

        let block_handler = BlockHandler::init(
            incoming_sections_sender,
            block_history_capacity,
        );

        let options = ComHubOptions::default();
        let incoming_block_permits =
            Rc::new(Semaphore::new(options.max_concurrent_incoming_blocks));
        let com_hub = Rc::new(ComHub {
            endpoint: UnsafeCell::new(endpoint.into()),
            options,
            incoming_block_permits,
            block_handler,
            socket_manager: ComInterfaceSocketManager::new(),
            interfaces_manager: ComInterfaceManager::default(),
            block_interceptors: RefCell::new(HashMap::new()),
            reconnect_interface_sender: RefCell::new(
                com_interface_reconnect_request_sender,
            ),
            reconnecting_interfaces: RefCell::new(HashMap::new()),
            task_manager,
            runtime: RefCell::new(None),
            key_manager: KeyManager::new(keys),
            pending_key_requests: RefCell::new(HashMap::new()),
        });

        (com_hub, task_future)
    }

    /// Registers the handle_sockets_task for the given ComInterfaceConfiguration
    pub(crate) fn register_com_interface_handler(
        self: Rc<Self>,
        com_interface_configuration: ComInterfaceConfiguration,
        priority: InterfacePriority,
        close_receiver: InterfaceCloseReceiver,
    ) -> Option<impl Future<Output = Result<(), ()>>> {
        let (socket_ready_senders, socket_ready_fut) =
            if com_interface_configuration.has_single_socket {
                let (r, f) = ComHub::get_ready_senders();
                (Some(r), Some(f))
            } else {
                (None, None)
            };

        self.task_manager
            .register_task(self.clone().handle_sockets_task(
                com_interface_configuration,
                priority,
                close_receiver,
                socket_ready_senders,
            ));
        socket_ready_fut
    }

    pub fn endpoint(&self) -> &Endpoint {
        unsafe { &*self.endpoint.get() }
    }

    /// Sets up two oneshot receivers:
    /// The first one should resolve once the socket is fully connected, meaning the peer endpoint of the socket is known
    /// The second one should resolve once the local endpoint has sent a Hello block
    /// Returns a future that resolves once both oneshot receivers have resolved
    fn get_ready_senders() -> (
        (Sender<Result<(), ()>>, Sender<Result<(), ()>>),
        impl Future<Output = Result<(), ()>>,
    ) {
        let (socket_ready_sender, socket_ready_receiver) = oneshot::channel();
        let (socket_hello_sent_sender, socket_hello_sent_receiver) =
            oneshot::channel();
        let fut = async move {
            match socket_ready_receiver.await {
                Ok(Ok(())) => match socket_hello_sent_receiver.await {
                    Ok(Ok(())) => Ok(()),
                    Ok(Err(())) => Err(()),
                    Err(_) => Err(()),
                },
                Ok(Err(())) => Err(()),
                Err(_) => Err(()),
            }
        };
        ((socket_ready_sender, socket_hello_sent_sender), fut)
    }

    /// Iterates over the given NewSocketsIterator for an interface and handles each socket
    async fn handle_sockets_task(
        self: Rc<Self>,
        com_interface_configuration: ComInterfaceConfiguration,
        interface_priority: InterfacePriority,
        interface_close_receiver: InterfaceCloseReceiver,
        ready_senders: Option<(Sender<Result<(), ()>>, Sender<Result<(), ()>>)>,
    ) {
        let com_interface_uuid = com_interface_configuration.uuid();
        let mut iterator = com_interface_configuration.new_sockets_iterator;
        let com_interface_properties =
            com_interface_configuration.properties.clone();
        let cleanup_callback = com_interface_configuration.close_async_callback;

        let (mut socket_ready_sender, mut hello_sent_sender) =
            match ready_senders {
                Some((x, y)) => (Some(x), Some(y)),
                None => (None, None),
            };

        let close_info = select!(
            _ = async {
                while let Some(socket) = async_next_pin_box(&mut iterator).await {

                    if !self.interfaces_manager.has_interface(&com_interface_uuid) {
                        info!("Interface {} was removed while waiting for new socket connections, stopping socket handler task", com_interface_uuid);
                        break;
                    }

                    match socket {
                        Ok(socket_configuration) => {
                            let socket_iterator = socket_configuration.iterator;
                            let send_callback = socket_configuration.send_callback;
                            let cleanup_callback = socket_configuration.close_async_callback;
                            let socket_properties = socket_configuration.properties;
                            let _socket_uuid = socket_properties.uuid();
                            let _socket_direction = socket_properties.direction.clone();
                            let (socket_close_sender, socket_close_receiver) = oneshot::channel();

                            // store socket info
                            let _res = self.socket_manager.register_socket(
                                SocketData {
                                    socket_properties: socket_properties.clone(),
                                    interface_uuid: com_interface_uuid.clone(),
                                    interface_properties: com_interface_properties
                                        .clone(),
                                    send_callback,
                                    endpoints: HashSet::new(),
                                    close_sender: Some(socket_close_sender),
                                    socket_ready_sender: socket_ready_sender.take(),
                                    interface_has_single_socket: com_interface_configuration.has_single_socket,
                                },
                                interface_priority,
                            );
                            // TODO #729: handle error

                            let self_clone = self.clone();
                            if let Some(socket_iterator) = socket_iterator {
                                self_clone.task_manager.register_task(
                                    self_clone.clone().handle_socket_task(
                                        socket_properties,
                                        socket_iterator,
                                        com_interface_uuid.clone(),
                                        com_interface_properties.auto_identify,
                                        socket_close_receiver,
                                        cleanup_callback,
                                        hello_sent_sender.take()
                                    ),
                                );
                            }
                        }
                        Err(e) => {
                            error!("Error creating socket from iterator: {:?}", e);
                            break;
                        }
                    }
                }
            } => {
                None
            },
            sender = interface_close_receiver => {
                Some(sender.unwrap())
            }
        );

        // call cleanup callback for interface if defined
        if let Some(cleanup_callback) = cleanup_callback {
            cleanup_callback().await;
        }

        // only if interface still exists
        if self.interfaces_manager.has_interface(&com_interface_uuid) {
            // indicate that interface is no longer waiting for new socket connections (e.g. for single socket interfaces)
            self.interfaces_manager
                .set_interface_waiting_for_socket_connections(
                    &com_interface_uuid,
                    false,
                );

            // if interface has no sockets, it can be destroyed
            if !self
                .socket_manager
                .are_sockets_registered_for_interface(&com_interface_uuid)
            {
                self.interfaces_manager
                    .cleanup_interface(&com_interface_uuid)
                    .unwrap();
                info!(
                    "Destroyed interface {} as it has no sockets registered",
                    com_interface_uuid
                );
            }
        }

        if let Some(InterfaceCloseInfo { closed_sender }) = close_info {
            let _ = closed_sender.send(()); // ignore if close receiver was dropped
        }

        // if socket_ready_sender is still Some, socket was never connected, send Error
        if let Some(socket_ready_sender) = socket_ready_sender {
            let _ = socket_ready_sender.send(Err(()));
        }
        // if hello_sent_sender is still Some, hello was never sent, send Error
        if let Some(hello_sent_sender) = hello_sent_sender {
            let _ = hello_sent_sender.send(Err(()));
        }
    }

    /// Sends a hello block via the given socket if the socket direction allows sending and auto_identify is enabled for the interface
    async fn send_socket_hello(
        self: Rc<Self>,
        socket_uuid: ComInterfaceSocketUUID,
        socket_direction: InterfaceDirection,
        auto_identify: bool,
        hello_sent_sender: Option<Sender<Result<(), ()>>>,
    ) {
        let send_hello = socket_direction.can_send() && auto_identify; // Only send hello if auto_identify is enabled

        if send_hello {
            info!("Saying hello to {}", socket_uuid);
            if let Err(err) = self.send_hello_block(socket_uuid).await {
                error!("Failed to send hello block: {:?}", err);
                hello_sent_sender.map(|sender| sender.send(Err(())));
            } else {
                hello_sent_sender.map(|sender| sender.send(Ok(())));
            }
        } else {
            hello_sent_sender.map(|sender| sender.send(Ok(())));
        }
    }

    /// Handles incoming data from the given SocketDataIterator
    async fn handle_socket_task(
        self: Rc<Self>,
        socket_properties: SocketProperties,
        mut socket_iterator: SocketDataIterator,
        com_interface_uuid: ComInterfaceUUID,
        auto_identify: bool,
        close_receiver: SocketCloseReceiver,
        cleanup_callback: Option<CloseAsyncCallback>,
        hello_sent_sender: Option<Sender<Result<(), ()>>>,
    ) {
        // send hello block in background task
        self.task_manager
            .register_task(self.clone().send_socket_hello(
                socket_properties.uuid(),
                socket_properties.direction.clone(),
                auto_identify,
                hello_sent_sender,
            ));

        let (mut bytes_sender, block_iterator) = BlockCollector::create();
        let mut block_iterator = Box::pin(block_iterator);

        let closed_sender = select!(
            _ = async {
                loop {
                    select! {
                        // receive new block data from socket
                        data = async_next_pin_box(&mut socket_iterator).fuse() => {
                            match data {

                                // next data block
                                Some(Ok(data)) => {
                                    // send data to block collector
                                    if let Err(e) = bytes_sender.start_send(data) {
                                        error!("Error sending data to BlockCollector: {:?}", e);
                                        break;
                                    }
                                }

                                // got error
                                Some(Err(_)) => {
                                    error!("Socket {} closed, removing socket", socket_properties.uuid());
                                    break;
                                }

                                // no more data, gracefull exit
                                None => {
                                    error!("Socket {} closed (iterator finished), removing socket", socket_properties.uuid());
                                    break;
                                }
                            }
                        },
                        // receive new blocks from block collector
                        Some(block) = async_next_pin_box(&mut block_iterator).fuse() => {
                            // wait for a free slot first (backpressure to network)
                            let permit = self.incoming_block_permits.acquire().await;
                            // must be spawned in a separate task to allow continuing to receive blocks from the socket while processing the block
                            self.task_manager.register_task(self.clone().handle_incoming_block_async(block, socket_properties.uuid(), permit));
                        },

                        complete => break,
                    }
                }
            } => None,
            closed_sender = close_receiver => {
                info!("received socket close signal for socket removing socket");
                Some(closed_sender.unwrap())
            }
        );

        // call cleanup callback for socket if defined
        if let Some(cleanup_callback) = cleanup_callback {
            cleanup_callback().await;
        }

        // socket closed, remove
        self.socket_manager
            .cleanup_socket(&socket_properties.uuid());

        // only if interface still exists
        if self.interfaces_manager.has_interface(&com_interface_uuid)
            && !self
                .interfaces_manager
                .is_interface_waiting_for_socket_connections(
                    &com_interface_uuid,
                )
        {
            // try to reconnect if single socket interface
            if let Some(InterfaceInfo {
                is_waiting_for_socket_connections: false,
                ..
            }) = &self
                .interfaces_manager
                .try_get_interface_info_by_uuid(&com_interface_uuid)
            {
                info!("Closing interface {}", com_interface_uuid);
                self.reconnect_interface_sender
                    .borrow_mut()
                    .start_send(ComInterfaceReconnectRequest::new_registered(
                        com_interface_uuid.clone(),
                    ))
                    .unwrap();
            }
            // this should normally not happen, but in case a multi socket ("server") interface is stopped here, just remove it
            else {
                self.interfaces_manager
                    .cleanup_interface(&com_interface_uuid)
                    .unwrap();
                info!(
                    "Destroyed interface {} as it is no longer waiting for socket connections",
                    com_interface_uuid
                );
            }
        }

        if let Some(closed_sender) = closed_sender {
            closed_sender.send(()).unwrap();
        }
    }

    /// Handles an incoming block from a socket (async)
    async fn handle_incoming_block_async(
        self: Rc<Self>,
        block: RawDXBBlock,
        socket_uuid: ComInterfaceSocketUUID,
        permit: SemaphorePermit,
    ) {
        // release permit early in case there's not endpoint key yet, which leads to an additional
        // ItsAMe block to be received - so this ensures a permit is still available
        let _permit = if self
            .key_manager
            .get_endpoint_pub_sig_key(block.sender())
            .is_none()
        {
            drop(permit);
            None
        } else {
            Some(permit)
        };
        // handle incoming block
        let receive_block_result = self
            .clone()
            .receive_block(block, socket_uuid)
            .into_future()
            .await;

        let own_received_block = match receive_block_result {
            Ok(own_received_block) => own_received_block,
            Err(e) => {
                error!("Failed to validate block signature: {:?}", e);
                return;
            }
        };

        // handle own block if some
        if let Some(own_received_block) = own_received_block {
            self.block_handler.handle_incoming_block(own_received_block);
        }
    }

    /// Checks if the given endpoint is the local endpoint, matching instances as well
    pub fn is_local_endpoint_exact(&self, endpoint: &Endpoint) -> bool {
        endpoint.is_local_or_equals_endpoint(self.endpoint())
    }

    /// Register a block interceptor for incoming and outgoing blocks.
    /// Returns the UUID of the registered interceptor, which can be used to unregister it later.
    pub fn register_block_interceptor(
        &self,
        interceptor: BlockInterceptor,
    ) -> UUID {
        let uuid = UUID::new();
        self.block_interceptors
            .borrow_mut()
            .insert(uuid.clone(), interceptor);
        uuid
    }

    /// Unregisters a block interceptor by its UUID, returning the removed interceptor if it existed
    pub fn unregister_block_interceptor(
        &self,
        uuid: &UUID,
    ) -> Option<BlockInterceptor> {
        self.block_interceptors.borrow_mut().remove(uuid)
    }

    /// Decrypts and validates a received block, returning the parsed block if successful
    pub async fn decrypt_and_validate_block(
        self: Rc<Self>,
        block: RawDXBBlock,
    ) -> Result<ParsedDXBBlock, DXBBlockParseError> {
        let sender = block.sender().clone();
        let peer_pub_key = match self
            .key_manager
            .get_endpoint_pub_sig_key(&sender)
        {
            Some(key) => key,
            None => {
                if self.request_endpoint_key(sender.clone()).await.is_err() {
                    warn!(
                        "{}: Could not get public key of {}, dropping block",
                        self.endpoint(),
                        sender
                    );
                    return Err(DXBBlockParseError::MissingSignature);
                }

                self.key_manager
                    .get_endpoint_pub_sig_key(&sender)
                    .ok_or(DXBBlockParseError::MissingSignature)?
            }
        };

        let pri_enc_key = self.key_manager.pri_enc_key().clone();

        block
            .decrypt_and_validate(self.endpoint(), peer_pub_key, pri_enc_key)
            .await
    }

    /// Receives a block from a socket and handles it accordingly
    // FIXME #732: this seams to generate a very big future which causes heap allocation to fail on embedded targets (!?)
    pub(crate) async fn receive_block(
        self: Rc<Self>,
        block: RawDXBBlock,
        socket_uuid: ComInterfaceSocketUUID,
    ) -> ReceiveBlockResult {
        // preprocess the block and get relay receivers and own received block if any
        // also validates the signature
        let preprocess_result = self
            .clone()
            .receive_block_preprocess(&socket_uuid, block)
            .await?;

        let trace_block = if let Some(own_block) =
            &preprocess_result.own_received_block
            && own_block.block_type().is_tracing_block()
        {
            Some(own_block)
        } else {
            None
        };

        if preprocess_result.relayed_block.is_some() || trace_block.is_some() {
            let self_clone = self.clone();
            self_clone
                .receive_block_async(
                    trace_block.cloned(),
                    preprocess_result.relayed_block,
                    preprocess_result.block_id_for_history,
                    socket_uuid,
                    preprocess_result.is_for_own,
                )
                .await;
        }

        Ok(preprocess_result.own_received_block)
    }

    /// Preprocesses a received block and returns relay receivers and own received block if any.
    async fn receive_block_preprocess(
        self: Rc<Self>,
        socket_uuid: &ComInterfaceSocketUUID,
        block: RawDXBBlock,
    ) -> Result<ReceiveBlockPreprocessResult, DXBBlockParseError> {
        info!("{} received block: {}", self.endpoint(), block);

        if !self.block_interceptors.borrow().is_empty() {
            let bytes = block.to_bytes();
            for interceptor in self.block_interceptors.borrow().values() {
                interceptor.capture_block(
                    &bytes,
                    &block.block_header,
                    socket_uuid,
                    BlockDirection::Incoming,
                );
            }
        }

        let block_type = block.block_header.flags_and_timestamp.block_type();

        // register in block history
        let is_new_block = !self.block_handler.is_block_in_history(&block);

        // assign endpoint to socket if none is assigned
        // only if a new block and the sender in not the local endpoint
        let block_id = block.block_id();
        if is_new_block
            && !self.is_local_endpoint_exact(&block.routing_header.sender)
        {
            self.register_socket_endpoint_from_incoming_block(
                socket_uuid.clone(),
                &block,
            );
        }

        let all_receivers =
            block.routing_header.receivers().into_endpoint_receivers();
        let (relayed_block, own_received_block, is_for_own) = if !all_receivers
            .is_empty()
        {
            let is_for_own = all_receivers.iter().any(|(e, _)| {
                self.is_local_endpoint_exact(e)
                    || e == &Endpoint::ANY
                    || e == &Endpoint::ANY_ALL_INSTANCES
            });

            // TODO #177: handle this via TTL, not explicitly for Hello blocks
            let relay_receivers = {
                let should_relay =
                    // don't relay "Hello" blocks sent to own endpoint
                    !(
                        is_for_own && block_type == BlockType::Hello
                    );

                // relay the block to other endpoints
                if should_relay {
                    let relay_receivers = if is_for_own {
                        // get all receivers that the block must be relayed to
                        self.get_remote_receivers(&all_receivers)
                    } else {
                        all_receivers
                    };
                    if relay_receivers.is_empty() {
                        None
                    } else {
                        Some(relay_receivers)
                    }
                } else {
                    None
                }
            };

            let relayed_block = relay_receivers.map(|receivers| {
                block.clone_with_new_receivers(receivers.into())
            });
            // handle blocks for own endpoint
            let own_received_block = if is_for_own {
                // extract keys from e.g. Hello blocks
                self.clone().handle_special_key_exchange_blocks(&block)?;

                match block_type {
                    // fully handled by the com hub, must not reach the block handler / runtime
                    BlockType::Hello | BlockType::WhoAreYou => None,
                    _ => Some(self.decrypt_and_validate_block(block).await?),
                }
            } else {
                None
            };

            (relayed_block, own_received_block, is_for_own)
        } else {
            (None, None, false)
        };

        // add to block history
        let block_id_for_history =
            if is_new_block { Some(block_id) } else { None };

        Ok(ReceiveBlockPreprocessResult {
            relayed_block,
            own_received_block,
            block_id_for_history,
            is_for_own,
        })
    }

    /// Handles special key exchange blocks (WhoAreYou, Hello, ItsAMe) and registers the sender's public key if applicable
    fn handle_special_key_exchange_blocks(
        self: Rc<Self>,
        block: &RawDXBBlock,
    ) -> Result<(), SignatureValidationError> {
        match block.block_type() {
            // send back an ItsAMe block with own public key if a WhoAreYou block is received
            BlockType::WhoAreYou => {
                let sender = block.sender().clone();
                let context_id = block.block_header.block_id.context_id;
                let section_index = block.block_header.block_id.section_index;
                let self_clone = self.clone();
                self.task_manager.register_task(async move {
                    if self_clone
                        .send_its_a_me_block(
                            sender.clone(),
                            context_id,
                            section_index,
                        )
                        .await
                        .is_err()
                    {
                        warn!(
                            "{}: Failed to send ItsAMe block to {}",
                            self_clone.endpoint(),
                            sender
                        );
                    }
                });

                self.store_peer_key_from_block(block)
            }
            // register the public key of the sender endpoint if a Hello/ItsAme block is received
            BlockType::Hello | BlockType::ItsAMe => {
                self.store_peer_key_from_block(block)
            }
            _ => Ok(()),
        }
    }

    /// Stores the peer's public signature key from a WhoAreYou, Hello or ItsAMe block
    /// Returns an error if the block is encrypted or the body is not a valid public key
    fn store_peer_key_from_block(
        &self,
        block: &RawDXBBlock,
    ) -> Result<(), SignatureValidationError> {
        let peer_pub_sig_key = block
            .get_body()
            .ok_or(SignatureValidationError::SignatureParseError)?;
        let peer_pub_sig_key = PeerPublicSignatureKey(
            peer_pub_sig_key
                .try_into()
                .map_err(|_| SignatureValidationError::InvalidSignature)?,
        );

        self.key_manager
            .register_endpoint_key(block.sender().clone(), peer_pub_sig_key)
            .map_err(|_| SignatureValidationError::InvalidSignature)
    }

    /// Handles async logic for received blocks (trace blocks, redirects to other endpoints)
    pub(crate) async fn receive_block_async(
        self: Rc<Self>,
        trace_block: Option<ParsedDXBBlock>,
        relayed_block: Option<RawDXBBlock>,
        block_id_for_history: Option<GlobalBlockId>,
        socket_uuid: ComInterfaceSocketUUID,
        is_for_own: bool,
    ) {
        // handle trace block asynchronously
        if let Some(block) = trace_block {
            info!("Handling trace block asynchronously");

            match block.block_type() {
                BlockType::Trace => {
                    self.handle_trace_block(&block, socket_uuid.clone()).await;
                }
                BlockType::TraceBack => {
                    self.handle_trace_back_block(&block, socket_uuid.clone());
                }
                _ => unreachable!(), // not a trace block, should never happen
            }
        }

        // redirect block to other endpoints
        if let Some(block) = relayed_block {
            match block.block_type() {
                BlockType::Trace | BlockType::TraceBack => {
                    self.redirect_trace_block(
                        block,
                        socket_uuid.clone(),
                        is_for_own,
                    )
                    .await;
                }
                _ => {
                    if let Err(e) = self
                        .redirect_block(block, socket_uuid.clone(), is_for_own)
                        .await
                    {
                        error!("Failed to redirect block to endpoints {:?}", e);
                        // TODO #734: handle error
                    }
                }
            }
        }

        // add to block history
        if let Some(block_id) = block_id_for_history {
            self.block_handler
                .add_block_id_to_history(block_id, Some(socket_uuid));
        }
    }

    /// Filters the given [EndpointReceivers] and returns new [EndpointReceivers] containing only the endpoints that are not local to this hub.
    fn get_remote_receivers(
        &self,
        receiver_endpoints: &EndpointReceivers,
    ) -> EndpointReceivers {
        receiver_endpoints
            .iter()
            .filter(|(e, _)| !self.is_local_endpoint_exact(e))
            .map(|(e, key)| (e.clone(), key.cloned()))
            .collect()
    }

    /// Registers the socket endpoint from an incoming block
    /// if the endpoint is not already registered for the socket
    fn register_socket_endpoint_from_incoming_block(
        &self,
        socket_uuid: ComInterfaceSocketUUID,
        block: &RawDXBBlock,
    ) {
        let mut socket =
            self.socket_manager.get_socket_by_uuid_mut(&socket_uuid);

        let distance = block.routing_header.distance;
        let sender = block.routing_header.sender.clone();

        // set as direct endpoint if distance = 0
        if socket.socket_properties.direct_endpoint.is_none() && distance == 1 {
            info!(
                "Setting direct endpoint for socket {}: {}",
                socket.socket_properties.uuid(),
                sender
            );
            socket.socket_properties.direct_endpoint = Some(sender.clone());
        }
        let uuid = socket.socket_properties.uuid().clone();

        drop(socket);

        match self.socket_manager.register_socket_endpoint(
            uuid,
            sender.clone(),
            distance,
        ) {
            Err(SocketEndpointRegistrationError::SocketEndpointAlreadyRegistered) => {
                debug!(
                    "Socket already registered for endpoint {sender}",
                );
            }
            Ok(_) => { }
        }
    }

    /// Prepares a block and relays it to the given receivers.
    /// The routing distance is incremented by 1.
    #[allow(clippy::await_holding_refcell_ref)]
    pub(crate) async fn redirect_block(
        &self,
        mut block: RawDXBBlock,
        incoming_socket: ComInterfaceSocketUUID,
        // only for debugging traces
        forked: bool,
    ) -> Result<(), EndpointReceivers> {
        let receivers = block.routing_header.receivers();
        let receiver_endpoints = receivers.endpoints();

        // check if block has already passed this endpoint (-> bounced back block)
        // and add to blacklist for all receiver endpoints
        let history_block_data =
            self.block_handler.get_block_data_from_history(&block);
        if history_block_data.is_some() {
            for receiver in &receiver_endpoints {
                if !self.is_local_endpoint_exact(receiver) {
                    info!(
                        "{}: Adding socket {} to blacklist for receiver {}",
                        self.endpoint(),
                        incoming_socket,
                        receiver
                    );
                    self.socket_manager.add_to_endpoint_blocklist(
                        receiver.clone(),
                        &incoming_socket,
                    );
                }
            }
        }

        // increment distance for next hop
        block.routing_header.distance += 1;

        // ensure ttl is >= 1
        // decrease TTL by 1
        if block.routing_header.ttl > 1 {
            block.routing_header.ttl -= 1;
        }
        // if ttl becomes 0 after decrement drop the block
        else if block.routing_header.ttl == 1 {
            block.routing_header.ttl -= 1;
            warn!("Block TTL expired. Dropping block...");
            return Ok(());
        // else ttl must be zero
        } else {
            warn!("Block TTL expired. Dropping block...");
            return Ok(());
        }

        let sender = block.routing_header.sender.clone();
        let is_bounce_back = block.is_bounce_back();
        let unaddressed_block = block.to_unaddressed_block();

        let mut prefer_incoming_socket_for_bounce_back = false;
        // if we are the original sender of the block, don't send again (prevent loop) and send
        // bounce back block with all receivers
        let res = {
            if self.is_local_endpoint_exact(&sender) {
                // if not bounce back block, directly send back to incoming socket (prevent loop)
                prefer_incoming_socket_for_bounce_back = !is_bounce_back;
                Err(receivers.clone().into_endpoint_receivers())
            } else {
                let mut excluded_sockets = vec![incoming_socket.clone()];
                if let Some(BlockHistoryData {
                    original_socket_uuid: Some(original_socket_uuid),
                }) = &history_block_data
                {
                    excluded_sockets.push(original_socket_uuid.clone())
                }
                self.send_block(
                    &unaddressed_block,
                    receivers.clone(),
                    excluded_sockets,
                    forked,
                )
                .await
                .map(|_| ()) // TODO: handle
            }
        };

        // send block for unreachable endpoints back to the sender
        let res = if let Err(unreachable_receivers) = res {
            // try to send back to original socket
            // if already in history, get original socket from history
            // otherwise, directly send back to the incoming socket
            let send_back_socket = if !prefer_incoming_socket_for_bounce_back
                && let Some(history_block_data) = history_block_data
            {
                history_block_data.original_socket_uuid
            } else {
                Some(incoming_socket.clone())
            };

            // If a send_back_socket is set, the original block is not from this endpoint,
            // so we can send it back to the original socket
            if let Some(send_back_socket_uuid) = send_back_socket {
                // never send a bounce back block back again to the incoming socket
                if is_bounce_back && send_back_socket_uuid == incoming_socket {
                    warn!(
                        "{}: Tried to send bounce back block back to incoming socket, but this is not allowed",
                        self.endpoint()
                    );
                    Ok(())
                } else if let Some(socket) = self
                    .socket_manager
                    .get_socket_by_uuid(&send_back_socket_uuid)
                    && socket.socket_properties.direction.can_send()
                {
                    drop(socket);
                    info!(
                        "Sending undeliverable block for receivers {:?} back to original incoming socket {}",
                        unreachable_receivers, send_back_socket_uuid
                    );
                    self
                        .send_block_to_endpoints_via_socket(
                            &unaddressed_block,
                            send_back_socket_uuid.clone(),
                            unreachable_receivers.clone().into(),
                            true,
                            if forked { Some(0) } else { None },
                        )
                        .await
                        .map(|_| ())
                        .map_err(|e| {
                            error!("{}: Failed to send bounce back block to socket: {:?}", self.endpoint(), e);
                            unreachable_receivers
                        })
                } else {
                    error!(
                        "Tried to send bounce back block, but cannot send back to incoming socket"
                    );
                    Err(unreachable_receivers)
                }
            }
            // Otherwise, the block originated from this endpoint, we can just call send again
            // and try to send it via other remaining sockets that are not on the blacklist for the
            // block receiver
            else {
                self.send_block(&unaddressed_block, receivers, vec![], forked)
                    .await
                    .map(|_| ())
                    .map_err(|e| {
                        error!("{}: Failed to send bounce back block to socket: {:?}", self.endpoint(), e);
                        unreachable_receivers
                    })
            }
        } else {
            Ok(())
        };

        // clear socket from endpoint blacklists again
        for receiver in &receiver_endpoints {
            if !self.is_local_endpoint_exact(receiver) {
                self.socket_manager.remove_socket_from_endpoint_blocklist(
                    receiver,
                    &incoming_socket,
                );
            }
        }

        res
    }

    /// Public method to send an outgoing block from this endpoint. Called by the runtime.
    pub async fn send_own_block_async(
        &self,
        block: &UnaddressedDXBBlock,
        receivers: impl Into<Receivers>,
    ) -> Result<(), EndpointReceivers> {
        // add own outgoing block to history
        self.block_handler.add_block_id_to_history(
            GlobalBlockId::new(
                block.routing_header().sender().clone(),
                block.block_header(),
            ),
            None,
        );
        self.send_block(block, receivers.into(), vec![], false)
            .await
            .map(|_| ()) // TODO: handle
    }

    /// Sends a block and wait for a response block.
    /// Fix number of exact endpoints -> Expected responses are known at send time.
    /// TODO #189: make sure that mutating blocks are always send to specific endpoint instances (@jonas/0001), not generic endpoints like @jonas.
    /// @jonas -> response comes from a specific instance of @jonas/0001
    pub async fn send_own_block_await_response<'a>(
        &self,
        block: &UnaddressedDXBBlock,
        receivers: Receivers,
        options: ResponseOptions,
    ) -> Vec<Result<Response, ResponseError>> {
        let context_id = block.block_id().context_id;
        let section_index = block.block_id().section_index;

        let mut rx = self
            .block_handler
            .register_incoming_block_observer(context_id, section_index);

        let has_exact_receiver_count = receivers.has_exact_receiver_count();

        let receiver_endpoints = receivers.endpoints();

        let res = self.send_own_block_async(block, receivers).await;
        let failed_receivers = res.err().unwrap_or_default();

        let timeout = options
            .timeout
            .unwrap_or_default(self.options.default_receive_timeout);

        // return fixed number of responses
        if has_exact_receiver_count {
            // if resolution strategy is ReturnOnAnyError or ReturnOnFirstResult, directly return if any endpoint failed
            if (options.resolution_strategy
                == ResponseResolutionStrategy::ReturnOnAnyError
                || options.resolution_strategy
                    == ResponseResolutionStrategy::ReturnOnFirstResult)
                && !failed_receivers.is_empty()
            {
                // for each failed endpoint, set NotReachable error, for all others EarlyAbort
                return receiver_endpoints
                    .iter()
                    .map(|receiver| {
                        if failed_receivers.contains_endpoint(receiver) {
                            Err(ResponseError::NotReachable(receiver.clone()))
                        } else {
                            Err(ResponseError::EarlyAbort(receiver.clone()))
                        }
                    })
                    .collect::<Vec<_>>();
            }

            // store received responses in map for all receivers
            let mut responses = HashMap::new();
            let mut missing_response_count = receiver_endpoints.len();
            for receiver in &receiver_endpoints {
                responses.insert(
                    receiver.clone(),
                    if failed_receivers.contains_endpoint(receiver) {
                        Err(ResponseError::NotReachable(receiver.clone()))
                    } else {
                        Err(ResponseError::NoResponseAfterTimeout(
                            receiver.clone(),
                            timeout,
                        ))
                    },
                );
            }
            // directly subtract number of already failed endpoints from missing responses
            missing_response_count -= failed_receivers.len();

            info!(
                "Waiting for responses from receivers {}",
                receiver_endpoints
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            );

            let res = task::timeout(timeout, async {
                while let Some(section) = rx.next().await {
                    let mut received_response = false;
                    // get sender
                    let mut sender = section.get_sender();
                    // add to response for exactly matching endpoint instance
                    if let Some(response) = responses.get_mut(&sender) {
                        // check if the receiver is already set (= current set response is Err)
                        if response.is_err() {
                            *response = Ok(Response::ExactResponse(sender.clone(), section));
                            missing_response_count -= 1;
                            info!("Received expected response from {sender}");
                            received_response = true;
                        }
                        // already received a response from this exact sender - this should not happen
                        else {
                            error!("Received multiple responses from the same sender: {sender}");
                        }
                    }
                    // add to response for matching endpoint
                    else if let Some(matches_endpoint) = self.try_match_sender(&mut responses, &sender) {
                        let response = responses.get_mut(&matches_endpoint).unwrap();
                        info!("Received resolved response from {} -> {}", sender, sender.any_instance());
                        sender = sender.any_instance();
                        // check if the receiver is already set (= current set response is Err)
                        if response.is_err() {
                            *response = Ok(Response::ResolvedResponse(sender.clone(), section));
                            missing_response_count -= 1;
                            received_response = true;
                        }
                        // already received a response from a matching endpoint - ignore
                        else {
                            info!("Received multiple resolved responses from the {}", sender);
                        }
                    }
                    // response from unexpected sender
                    else {
                        error!("Received response from unexpected sender: {}", sender);
                    }

                    // if resolution strategy is ReturnOnFirstResult, break if any response is received
                    if received_response && options.resolution_strategy == ResponseResolutionStrategy::ReturnOnFirstResult {
                        // set all other responses to EarlyAbort
                        for (receiver, response) in responses.iter_mut() {
                            if receiver != &sender {
                                *response = Err(ResponseError::EarlyAbort(receiver.clone()));
                            }
                        }
                        break;
                    }

                    // if all responses are received, break
                    if missing_response_count == 0 {
                        break;
                    }
                }
            }).await;

            if res.is_err() {
                error!("Timeout waiting for responses");
            }

            // return responses as vector
            responses.into_values().collect::<Vec<_>>()
        }
        // return all received responses
        else {
            let mut responses = vec![];

            let res = task::timeout(timeout, async {
                let mut rx =
                    self.block_handler.register_incoming_block_observer(
                        context_id,
                        section_index,
                    );
                while let Some(section) = rx.next().await {
                    // get sender
                    let sender = section.get_sender();
                    info!("Received response from {sender}");
                    // add to response for exactly matching endpoint instance
                    responses.push(Ok(Response::UnspecifiedResponse(section)));

                    // if resolution strategy is ReturnOnFirstResult, break if any response is received
                    if options.resolution_strategy
                        == ResponseResolutionStrategy::ReturnOnFirstResult
                    {
                        break;
                    }
                }
            })
            .await;

            if res.is_err() {
                info!("Timeout waiting for responses");
            }

            responses
        }
    }

    /// Tries to match the sender endpoint to a more generic endpoint in the responses map (e.g., @jonas/0001 -> @jonas or @@local/0001 -> @xyz) and returns the matching endpoint if found.
    fn try_match_sender(
        &self,
        responses: &mut HashMap<Endpoint, Result<Response, ResponseError>>,
        sender: &Endpoint,
    ) -> Option<Endpoint> {
        let matches = gen {
            // match sender but with any wildcard instance
            yield sender.any_instance();
            // match @@local if endpoint is local endpoint
            if self.is_local_endpoint_exact(sender) {
                yield Endpoint::LOCAL;
                yield Endpoint::LOCAL_ALL_INSTANCES;
            }
        }
        .collect::<Vec<Endpoint>>();
        for try_match_sender in matches {
            let res = responses.get(&try_match_sender);
            if let Some(_response) = res {
                return Some(try_match_sender);
            }
        }
        None
    }

    /// Sends a block to all endpoints specified in the block header.
    /// The routing algorithm decides which sockets are used to send the block, based on the endpoint.
    /// A block can be sent to multiple endpoints at the same time over a socket or to multiple sockets for each endpoint.
    /// The original_socket parameter is used to prevent sending the block back to the sender.
    /// When this method is called, the block is queued in the send queue.
    /// Returns a SyncOrAsyncResult:
    ///  - if all blocks were sent via sync interfaces, returns Sync with Ok containing an optional vector of received blocks (if any), or Err with a list of unreachable endpoints
    ///  - if any block was sent via an async interface, returns Async with a Future that resolves to Ok(()) or Err with a list of unreachable endpoints
    pub async fn send_block(
        &self,
        block: &UnaddressedDXBBlock,
        receivers: Receivers,
        exclude_sockets: Vec<ComInterfaceSocketUUID>,
        forked: bool,
    ) -> Result<Option<Vec<Vec<u8>>>, EndpointReceivers> {
        let endpoint_receivers = receivers.into_endpoint_receivers();
        let outbound_receiver_groups =
            self.socket_manager.get_outbound_receiver_groups(
                self.endpoint(),
                &endpoint_receivers,
                exclude_sockets,
            );

        if outbound_receiver_groups.is_none() {
            error!("No outbound receiver groups found for block");
            return Err(EndpointReceivers::none());
        }

        let outbound_receiver_groups = outbound_receiver_groups.unwrap();
        // if one receiver has keys, assert that all receivers have keys
        let receivers_have_keys = outbound_receiver_groups
            .iter()
            .any(|(_, e)| matches!(e, EndpointReceivers::EndpointsWithKeys(_)));

        let mut unreachable_endpoints = if receivers_have_keys {
            EndpointReceivers::EndpointsWithKeys(vec![])
        } else {
            EndpointReceivers::Endpoints(vec![])
        };

        // currently only used for trace debugging (TODO: put behind debug flag)
        // if more than one addressed block is sent, the block is forked, thus the fork count is set to 0
        // for each forked block, the fork count is incremented
        // if only one block is sent, the block is just moved and not forked
        let mut fork_count = if forked || outbound_receiver_groups.len() > 1 {
            Some(0)
        } else {
            None
        };

        let mut results = Vec::new();

        for (receiver_socket, endpoints) in outbound_receiver_groups {
            if let Some(socket_uuid) = receiver_socket {
                results.push((
                    endpoints.clone(),
                    self.send_block_to_endpoints_via_socket(
                        block,
                        socket_uuid,
                        endpoints.into(),
                        false,
                        fork_count,
                    ),
                ));
            } else {
                error!(
                    "{}: cannot send block, no receiver sockets found for endpoints {:?}",
                    self.endpoint(),
                    endpoints
                        .iter()
                        .map(|(e, _)| e.to_string())
                        .collect::<Vec<_>>()
                );
                unreachable_endpoints.extend(endpoints);
            }
            // increment fork_count if Some
            if let Some(count) = fork_count {
                fork_count = Some(count + 1);
            }
        }

        // return error if any unreachable endpoints
        if !unreachable_endpoints.is_empty() {
            return Err(unreachable_endpoints);
        }

        let futures = results.into_iter().map(|(endpoints, res)| async move {
            res.await.map(|_data| ()).map_err(|_| endpoints)
        });

        let res = futures::future::join_all(futures).await;
        // merge all unreachable endpoints and return err if any
        let all_unreachable_endpoints = EndpointReceivers::flatten(
            res.into_iter().filter_map(|r| r.err()).collect::<Vec<_>>(),
        );
        if !all_unreachable_endpoints.is_empty() {
            Err(all_unreachable_endpoints)
        } else {
            Ok(None)
        }
    }

    /// Sends a block via a socket to a list of endpoints.
    /// Before the block is sent, it is modified to include the list of endpoints as receivers.
    async fn send_block_to_endpoints_via_socket(
        &self,
        block: &UnaddressedDXBBlock,
        socket_uuid: ComInterfaceSocketUUID,
        receivers: Receivers,
        is_bounce_back: bool,
        // currently only used for trace debugging (TODO: put behind debug flag)
        fork_count: Option<usize>,
    ) -> Result<Option<Vec<u8>>, SendFailure> {
        let set_bounce_back = block.is_bounce_back() || is_bounce_back;

        let (addressed_block, send_callback) = {
            let socket_data = match self
                .socket_manager
                .get_socket_by_uuid(&socket_uuid)
            {
                Some(socket_data) => socket_data,
                None => {
                    return Err(SendFailure::new(block.build_addressed_block(
                        receivers,
                        0,
                        set_bounce_back,
                    )));
                }
            };

            // assuming the distance was already increment during redirect, we
            // effectively decrement the block distance by 1 if it is a bounce back
            let distance_change = if block.is_bounce_back() || is_bounce_back {
                2
            } else {
                0
            };

            let receiver_endpoints = receivers.endpoints();

            // if type is Trace or TraceBack, add the outgoing socket to the hops
            // NOTE: the block body is modified here for trace blocks, which would invalidate any signature
            // generated for the block. However, trace blocks are only used for debugging purposes and not expected to be signed (or encrypted)
            let addressed_block = if block
                .block_header()
                .block_type()
                .is_tracing_block()
            {
                let distance = block.routing_header().distance();
                let new_fork_nr = self
                    .calculate_fork_nr(block.get_body().unwrap(), fork_count);
                let bounce_back = block.is_bounce_back();

                let mut cloned_block = block.clone();
                cloned_block
                    .set_body(&self.add_hop_to_block_trace_data(
                        block.get_body().unwrap(),
                        NetworkTraceHop {
                            endpoint: self.endpoint().clone(),
                            distance,
                            socket: NetworkTraceHopSocket::new(
                                &socket_data.interface_properties,
                                socket_uuid.clone(),
                            ),
                            direction: NetworkTraceHopDirection::Outgoing,
                            fork_nr: new_fork_nr,
                            bounce_back,
                        },
                    ))
                    .expect("trace block should be unsigned and unencrypted");
                cloned_block.build_addressed_block(
                    receivers,
                    distance_change,
                    set_bounce_back,
                )
            } else {
                block.build_addressed_block(
                    receivers,
                    distance_change,
                    set_bounce_back,
                )
            };

            let is_broadcast = receiver_endpoints.iter().any(|e| {
                e == &Endpoint::ANY_ALL_INSTANCES || e == &Endpoint::ANY
            });

            // Break loop and don't relay broadcast blocks back to socket with direct endpoint set to self
            if is_broadcast
                && let Some(direct_endpoint) =
                    &socket_data.socket_properties.direct_endpoint
                && self.is_local_endpoint_exact(direct_endpoint)
            {
                return Ok(None);
            }
            for interceptor in self.block_interceptors.borrow().values() {
                interceptor.capture_block(
                    &addressed_block,
                    block.block_header(),
                    &socket_uuid,
                    BlockDirection::Outgoing,
                );
            }
            info!(
                "Sending block to socket {} ({})",
                socket_uuid,
                receiver_endpoints.iter().map(|e| e.to_string()).join(", ")
            );

            (addressed_block, socket_data.send_callback.clone())
        };

        // TODO #190: resend block if socket failed to send
        if let Some(send_callback) = send_callback {
            let res = match send_callback {
                SendCallback::Sync(callback)
                | SendCallback::SyncOnce(callback) => callback(addressed_block)
                    .map(|send_success| match send_success {
                        SendSuccess::SentWithNewIncomingData(data) => {
                            Some(data)
                        }
                        _ => None,
                    }),
                SendCallback::Async(callback) => {
                    callback.call(addressed_block).await.map(|_| None)
                }
            };
            if res.is_err() {
                self.handle_socket_send_failure(&socket_uuid);
            }
            res
        } else {
            panic!("No send callback registered for socket {}", socket_uuid);
        }
    }

    /// Creates a new default block builder for the com hub, with the sender and keys of the com hub's endpoint.
    pub fn new_default_block_builder(&self) -> DXBBlockBuilder<'_> {
        DXBBlockBuilder::new(
            self.endpoint().clone(),
            self.block_handler.get_new_block_id(),
        )
        .enable_signature(self.key_manager.pri_sig_key().clone())
        .with_is_end_of_section(true)
        .with_is_end_of_context(true)
        // TODO: encryption keys
    }

    pub fn new_default_unencrypted_block_builder(&self) -> DXBBlockBuilder<'_> {
        DXBBlockBuilder::new(
            self.endpoint().clone(),
            self.block_handler.get_new_block_id(),
        )
        .with_is_end_of_section(true)
        .with_is_end_of_context(true)
    }

    // if socket interface is single socket interface, close the interface (with potential reconnect)
    fn handle_socket_send_failure(&self, socket_uuid: &ComInterfaceSocketUUID) {
        if let Some(SocketData {
            interface_uuid,
            interface_has_single_socket: true,
            ..
        }) = &self.socket_manager.get_socket_by_uuid(socket_uuid)
        {
            info!(
                "Closing interface {} because of send failure on single socket",
                interface_uuid
            );
            self.reconnect_interface_sender
                .borrow_mut()
                .start_send(ComInterfaceReconnectRequest::new_registered(
                    interface_uuid.clone(),
                ))
                .unwrap();
        }
    }

    /// Completely removes an existing interface and tries to reconnect
    pub async fn try_reconnect_interface(
        self: Rc<ComHub>,
        reconnect_request: ComInterfaceReconnectRequest,
    ) {
        let interface_info = match reconnect_request {
            ComInterfaceReconnectRequest::RegisteredInterface { uuid } => {
                // TODO handle the case, where the interface might not exist or has already been removed
                self.remove_interface(&uuid).await.unwrap()
            }
            ComInterfaceReconnectRequest::NewInterface {
                interface_type,
                setup_data,
                priority,
            } => {
                let default_properties = self
                    .interfaces_manager
                    .get_interface_default_properties(&interface_type)
                    .unwrap();
                InterfaceInfo {
                    properties: Rc::new(default_properties),
                    priority,
                    is_waiting_for_socket_connections: false,
                    original_setup_data: Some(*setup_data),
                    close_sender: None,
                }
            }
        };

        let reconnection_config = self
            .interfaces_manager
            .get_reconnection_config(&interface_info.properties.interface_type);

        // generate new temp uuid
        let temp_uuid = ComInterfaceUUID::new();

        if let Some(reconnect_attempts) =
            reconnection_config.get_reconnect_attempts()
        {
            let setup_data = interface_info.original_setup_data.clone();
            let interface_type =
                interface_info.properties.interface_type.clone();
            let priority = interface_info.priority;

            // only for debugging purposes: store in reconnecting_interfaces
            self.reconnecting_interfaces
                .borrow_mut()
                .insert(temp_uuid.clone(), interface_info);

            let mut attempts = 0;

            if let Some(setup_data) = setup_data {
                info!("Trying to reconnect to {}", interface_type);
                loop {
                    sleep(reconnect_attempts.interval).await;
                    // abort when max attempts reached
                    if let Some(max_reconnect_attempts) =
                        reconnect_attempts.max_attempts
                        && attempts > max_reconnect_attempts
                    {
                        warn!(
                            "Max reconnect attempts of {} reached for interface {}, aborting reconnect",
                            max_reconnect_attempts, interface_type
                        );
                        break;
                    }

                    let res = self
                        .clone()
                        .create_interface(
                            &interface_type,
                            setup_data.clone(),
                            priority,
                        )
                        .await;
                    match res {
                        Err(err) => {
                            error!(
                                "Failed to reconnect to \"{}\": {}",
                                interface_type, err
                            );
                            attempts += 1;
                        }
                        Ok((_, ready_receiver)) => {
                            if let Some(ready_receiver) = ready_receiver {
                                let _ = ready_receiver.await;
                            }
                            break;
                        }
                    }
                }
            } else {
                info!(
                    "Closed interface {}, cannot reconnect because of missing setup data",
                    interface_type
                );
            }

            self.reconnecting_interfaces.borrow_mut().remove(&temp_uuid);
        }
    }

    /// Sends a hello block via the specified socket.
    /// Returns Ok(()) if the block was sent successfully, or Err(SendFailure) if sending failed.
    pub async fn send_hello_block(
        &self,
        socket_uuid: ComInterfaceSocketUUID,
    ) -> Result<(), SendFailure> {
        // TODO #182 include fingerprint of the own public key into body
        let sig_key = self.key_manager.pub_sig_key().0;
        let (block, _) = self
            .new_default_unencrypted_block_builder()
            .with_block_type(BlockType::Hello)
            // append the endpoints pub sig key to the body
            .with_body(&sig_key)
            .build()
            .await;

        self.send_block_to_endpoints_via_socket(
            &block,
            socket_uuid.clone(),
            EndpointReceivers::Endpoints(vec![Endpoint::ANY]).into(),
            false,
            None,
        )
        .into_future()
        .await
        .map(|_| ())
    }

    /// Requests the public key of an endpoint with a WhoAreYou block.
    /// Returns an error if the endpoint did not answer after timeout
    pub async fn request_endpoint_key(
        &self,
        endpoint: Endpoint,
    ) -> Result<(), ()> {
        // use existing requests if exists
        let waiter = {
            let mut pending_requests = self.pending_key_requests.borrow_mut();
            match pending_requests.get_mut(&endpoint) {
                Some(waiters) => {
                    let (sender, receiver) = oneshot::channel();
                    waiters.push(sender);
                    Some(receiver)
                }
                None => {
                    pending_requests.insert(endpoint.clone(), Vec::new());
                    None
                }
            }
        };
        if let Some(waiter) = waiter {
            return waiter.await.unwrap_or(Err(()));
        }

        let mut guard = PendingKeyRequestGuard {
            com_hub: self,
            endpoint: endpoint.clone(),
            result: Err(()),
        };
        guard.result = self.send_who_are_you_block(endpoint).await;
        guard.result
    }

    /// Sends a WhoAreYou block to the specified endpoint and waits for a [BlockType::ItsAMe] response.
    /// Returns an error if sending fails, if no response is received within
    /// [ComHubOptions::default_receive_timeout] or if the response is not an ItsAMe block.
    pub async fn send_who_are_you_block(
        &self,
        endpoint: Endpoint,
    ) -> Result<(), ()> {
        info!("Sending WhoAreYou block to {}", endpoint);

        let sig_key = self.key_manager.pub_sig_key().0;
        let (block, receivers) = self
            .new_default_unencrypted_block_builder()
            .with_block_type(BlockType::WhoAreYou)
            // append the endpoints pub sig key to the body
            .with_body(&sig_key)
            .build_for_receivers(core::slice::from_ref(&endpoint))
            .await;

        let context_id = block.block_id().context_id;
        let section_index = block.block_id().section_index;

        let mut incoming_receiver = self
            .block_handler
            .register_incoming_block_observer(context_id, section_index);

        self.send_own_block_async(&block, receivers)
            .await
            .map_err(|_| ())?;

        // await its a me response
        let response = match task::timeout(
            self.options.default_receive_timeout,
            incoming_receiver.next(),
        )
        .await
        {
            Ok(Some(response)) => response,
            Ok(None) => {
                warn!(
                    "WhoAreYou observer for {} was closed before a response was received",
                    endpoint
                );
                return Err(());
            }
            Err(_) => {
                warn!(
                    "No response to WhoAreYou block from {} after {:?}",
                    endpoint, self.options.default_receive_timeout
                );
                return Err(());
            }
        };

        // IncomingSection must be a SingleBlock
        match response {
            IncomingSection::SingleBlock((Some(block), _))
                if block.block_type() == BlockType::ItsAMe =>
            {
                info!("Received response to WhoAreYou block from {}", endpoint);
                Ok(())
            }
            _ => {
                warn!(
                    "Expected a SingleBlock section with type ItsAMe as response to WhoAreYou block from {}",
                    endpoint
                );
                Err(())
            }
        }
    }

    /// Sends a [BlockType::ItsAMe] block to the specified endpoint.
    pub async fn send_its_a_me_block(
        &self,
        endpoint: Endpoint,
        context_id: u32,
        section_index: u16,
    ) -> Result<(), ()> {
        info!("Sending ItsAMe block to {}", endpoint);
        let sig_key = self.key_manager.pub_sig_key().0;
        let (block, receivers) = DXBBlockBuilder::new(
            self.endpoint().clone(),
            BlockId {
                context_id,
                section_index,
                block_number: 0,
            },
        )
        .with_is_end_of_context(true)
        .with_is_end_of_section(true)
        .with_block_type(BlockType::ItsAMe)
        // append the endpoints pub sig key to the body
        .with_body(&sig_key)
        .build_for_receivers(core::slice::from_ref(&endpoint))
        .await;

        self.send_own_block_async(&block, receivers)
            .await
            .map_err(|_| ())
    }

    pub fn clear_endpoint_blacklist(&self) {
        self.socket_manager
            .endpoint_sockets_blacklist
            .borrow_mut()
            .clear();
    }

    pub fn interfaces_manager(&self) -> &ComInterfaceManager {
        &self.interfaces_manager
    }

    pub fn socket_manager(&self) -> &ComInterfaceSocketManager {
        &self.socket_manager
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        channel::mpsc::{
            UnboundedReceiver, UnboundedSender, create_unbounded_channel,
        },
        global::{
            dxb_block::{
                dxb_builder::DXBBlockBuilder, dxb_parsed::ParsedDXBBlock,
                dxb_raw::RawDXBBlock, incoming_section::IncomingSection,
                keys::PeerPublicSignatureKey,
                unaddressed_dxb_block::UnaddressedDXBBlock,
            },
            protocol_structures::{
                block_header::BlockId, routing_header::EndpointReceivers,
            },
        },
        network::{
            block_handler::{
                BlockHandler, IncomingSectionReceiver,
                create_incoming_sections_channel,
            },
            com_hub::{
                ComHub, ComInterfaceReconnectRequest, InterfacePriority,
                errors::ComInterfaceCreateError,
                key_manager::own_endpoint_keys::OwnEndpointKeys,
                managers::com_interface_manager::{
                    ComInterfaceAsyncFactoryResult, ComInterfaceManager,
                },
                test_utils::{
                    TEST_ENDPOINT_A, TEST_ENDPOINT_B, TEST_ENDPOINT_C,
                    get_endpoints_from_com_hub_metadata,
                    run_with_coupled_com_hubs,
                },
            },
            com_interfaces::com_interface::{
                factory::{
                    ComInterfaceAsyncFactory, ComInterfaceConfiguration,
                    ComInterfaceSyncFactory, SendCallback, SendSuccess,
                    SocketConfiguration, SocketProperties,
                },
                properties::{ComInterfaceProperties, InterfaceDirection},
            },
        },
        prelude::*,
        std_sync::Mutex,
        values::core_values::endpoint::Endpoint,
    };
    use alloc::rc::Rc;
    use async_select::select;
    use datex_macros_internal::Datex;
    use futures_util::FutureExt;
    use log::info;

    /// Creates a mock ComHub for testing without a connected channel
    async fn run_with_com_hub<AppReturn, AppFuture>(
        app_logic: impl FnOnce(
            Rc<ComHub>,
            IncomingSectionReceiver,
            UnboundedReceiver<ComInterfaceReconnectRequest>,
        ) -> AppFuture,
    ) -> AppReturn
    where
        AppFuture: Future<Output = AppReturn>,
    {
        let (incoming_section_sender, incoming_section_receiver) =
            create_incoming_sections_channel();
        let (
            com_interface_reconnect_request_sender,
            com_interface_reconnect_request_receiver,
        ) = create_unbounded_channel();
        let (com_hub, com_hub_future) = ComHub::create(
            TEST_ENDPOINT_A.clone(),
            OwnEndpointKeys::new().await,
            incoming_section_sender,
            com_interface_reconnect_request_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        select! {
            app_result = app_logic(com_hub, incoming_section_receiver, com_interface_reconnect_request_receiver).fuse() => app_result,
            _ = com_hub_future.fuse() => panic!("ComHub future should not complete during the test"),
        }
    }

    async fn add_proxy_interface_to_com_hub(
        com_hub: Rc<ComHub>,
        endpoint: Endpoint,
    ) -> (UnboundedSender<Vec<u8>>, UnboundedReceiver<Vec<u8>>) {
        let (outgoing_block_sender, outgoing_block_receiver) =
            create_unbounded_channel();
        let (incoming_data_sender, mut incoming_data_receiver) =
            create_unbounded_channel::<Vec<u8>>();
        let outgoing_block_sender = Rc::new(Mutex::new(outgoing_block_sender));

        let proxy_interface_configuration =
            ComInterfaceConfiguration::new_single_socket(
                ComInterfaceProperties {
                    interface_type: "proxy".to_string(),
                    channel: "proxy".to_string(),
                    name: Some("proxy".to_string()),
                    ..Default::default()
                },
                SocketConfiguration::new_in_out(
                    SocketProperties::new_with_direct_endpoint(
                        InterfaceDirection::InOut,
                        1,
                        endpoint,
                    ),
                    async gen move {
                        while let Some(block) =
                            incoming_data_receiver.next().await
                        {
                            yield Ok(block)
                        }
                    },
                    SendCallback::new_sync(move |block| {
                        outgoing_block_sender
                            .try_lock()
                            .unwrap()
                            .start_send(block)
                            .unwrap();
                        Ok(SendSuccess::Sent)
                    }),
                ),
            );
        com_hub
            .clone()
            .add_interface_from_configuration(
                proxy_interface_configuration,
                InterfacePriority::None,
            )
            .unwrap()
            .unwrap()
            .await
            .unwrap();

        (incoming_data_sender, outgoing_block_receiver)
    }

    async fn run_with_com_hub_and_proxy_interface<AppReturn, AppFuture>(
        app_logic: impl FnOnce(
            Rc<ComHub>,
            UnboundedSender<Vec<u8>>,
            UnboundedReceiver<Vec<u8>>,
            IncomingSectionReceiver,
            UnboundedReceiver<ComInterfaceReconnectRequest>,
        ) -> AppFuture,
    ) -> AppReturn
    where
        AppFuture: Future<Output = AppReturn>,
    {
        run_with_com_hub(
            |com_hub,
             incoming_sections_receiver,
             com_interface_reconnect_request_receiver| async move {
                let (incoming_data_sender, outgoing_block_receiver) =
                    add_proxy_interface_to_com_hub(
                        com_hub.clone(),
                        TEST_ENDPOINT_B.clone(),
                    )
                    .await;
                app_logic(
                    com_hub,
                    incoming_data_sender,
                    outgoing_block_receiver,
                    incoming_sections_receiver,
                    com_interface_reconnect_request_receiver,
                )
                .await
            },
        )
        .await
    }

    async fn send_blocks_to_endpoint(
        incoming_data_sender: &mut UnboundedSender<Vec<u8>>,
        endpoint: Endpoint,
        blocks: &[UnaddressedDXBBlock],
    ) {
        for block in blocks {
            let block_bytes = block.build_addressed_block(
                EndpointReceivers::new(vec![endpoint.clone()]),
                0,
                false,
            );
            incoming_data_sender
                .start_send(block_bytes.as_slice().to_vec())
                .unwrap();
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
    pub enum CollectedBlockType {
        #[default]
        All,
        SingleBocks,
        BlockStream,
    }

    impl CollectedBlockType {
        pub fn matches_section(&self, section: &IncomingSection) -> bool {
            match self {
                CollectedBlockType::SingleBocks => {
                    matches!(section, IncomingSection::SingleBlock(_))
                }
                CollectedBlockType::BlockStream => {
                    matches!(section, IncomingSection::BlockStream(_))
                }
                CollectedBlockType::All => true,
            }
        }
    }

    pub async fn get_collected_received_blocks_from_receiver(
        sections_receiver: &mut IncomingSectionReceiver,
        collected_type: CollectedBlockType,
        count: usize,
    ) -> Vec<ParsedDXBBlock> {
        let mut blocks = vec![];

        let mut received_count = 0;

        while let Some(section) = sections_receiver.next().await {
            if !collected_type.matches_section(&section) {
                panic!(
                    "Received section does not match collected block type {:?}",
                    collected_type
                );
            }

            match section {
                IncomingSection::SingleBlock((Some(block), ..)) => {
                    blocks.push(block.clone());
                    received_count += 1;
                    info!("Received single block");
                }
                IncomingSection::BlockStream((Some(mut block_stream), ..)) => {
                    info!("[START] block stream");
                    while let Some(block) = block_stream.next().await {
                        received_count += 1;
                        blocks.push(block.clone());
                        info!("Received block from stream");

                        if received_count >= count {
                            break;
                        }
                    }
                    info!("[END] receiving block stream");
                }
                _ => {
                    panic!("Received section does not contain a block");
                }
            }

            if received_count >= count {
                break;
            }
        }

        if blocks.len() != count {
            panic!(
                "Expected to receive {} blocks, but got {}",
                count,
                blocks.len()
            );
        }

        blocks
    }

    #[derive(Datex, Debug, Clone)]
    #[datex(structural)]
    struct MockupInterfaceSetupData {
        pub name: String,
    }
    impl MockupInterfaceSetupData {
        pub fn new(name: &str) -> Self {
            Self {
                name: name.to_string(),
            }
        }
    }

    impl ComInterfaceSyncFactory for MockupInterfaceSetupData {
        fn create_interface(
            self,
        ) -> Result<ComInterfaceConfiguration, ComInterfaceCreateError>
        {
            Ok(ComInterfaceConfiguration::new_single_socket(
                ComInterfaceProperties::default(),
                SocketConfiguration::new_in_out(
                    SocketProperties::new(InterfaceDirection::InOut, 1),
                    async gen move {
                        loop {
                            yield Ok(vec![]);
                        }
                    },
                    SendCallback::new_sync(|_| Ok(SendSuccess::Sent)),
                ),
            ))
        }

        fn get_default_properties() -> ComInterfaceProperties {
            ComInterfaceProperties {
                name: Some("mockup".to_string()),
                ..Default::default()
            }
        }
    }

    impl ComInterfaceAsyncFactory for MockupInterfaceSetupData {
        fn create_interface(self) -> ComInterfaceAsyncFactoryResult {
            Box::pin(
                async move { ComInterfaceSyncFactory::create_interface(self) },
            )
        }
        fn get_default_properties() -> ComInterfaceProperties {
            <MockupInterfaceSetupData as ComInterfaceSyncFactory>::get_default_properties()
        }
    }

    #[tokio::test]
    pub async fn create_from_sync_factory() {
        run_with_com_hub(|com_hub, _, _| async move {
            let interface_configuration =
                ComInterfaceManager::create_interface_sync_from_setup_data(
                    MockupInterfaceSetupData::new("test"),
                )
                .unwrap();
            let uuid = interface_configuration.uuid().clone();

            com_hub
                .clone()
                .add_interface_from_configuration(
                    interface_configuration,
                    InterfacePriority::default(),
                )
                .unwrap();

            assert!(com_hub.remove_interface(&uuid).await.is_ok());
        })
        .await;
    }

    #[tokio::test]
    pub async fn create_from_async_factory() {
        run_with_com_hub(|com_hub, _, _| async move {
            let interface_configuration =
                ComInterfaceManager::create_interface_async_from_setup_data(
                    MockupInterfaceSetupData::new("test"),
                )
                .await
                .unwrap();
            let uuid = interface_configuration.uuid().clone();

            com_hub
                .clone()
                .add_interface_from_configuration(
                    interface_configuration,
                    InterfacePriority::default(),
                )
                .unwrap();

            assert!(com_hub.remove_interface(&uuid).await.is_ok());
        })
        .await;
    }

    #[tokio::test]
    async fn create_hello_connection() {
        run_with_coupled_com_hubs(async |a, b| {
            let com_hub_a_sockets =
                get_endpoints_from_com_hub_metadata(a.com_hub.get_metadata());
            assert!(
                com_hub_a_sockets
                    .contains(&(Some(TEST_ENDPOINT_B.clone()), Some(1)))
            );

            let com_hub_b_sockets =
                get_endpoints_from_com_hub_metadata(b.com_hub.get_metadata());
            assert!(
                com_hub_b_sockets
                    .contains(&(Some(TEST_ENDPOINT_A.clone()), Some(1)))
            );
        })
        .await;
    }

    #[tokio::test]
    pub async fn send() {
        run_with_com_hub_and_proxy_interface(
            async move |com_hub, _, mut outgoing_block_receiver, _, _| {
                // send block via com hub to proxy interface
                let (block, _) = com_hub
                    .new_default_block_builder()
                    .with_body(b"Hello world!")
                    .build()
                    .await;
                com_hub
                    .send_own_block_async(
                        &block,
                        EndpointReceivers::new(vec![TEST_ENDPOINT_B.clone()]),
                    )
                    .await
                    .unwrap();

                // hello block, skip
                outgoing_block_receiver.next().await.unwrap();

                // get next outgoing block that was sent via the proxy interface
                let outgoing_block =
                    outgoing_block_receiver.next().await.unwrap();
                let raw_block =
                    RawDXBBlock::try_from_slice(&outgoing_block).unwrap();
                let parsed_block = raw_block.to_parsed_block_unchecked().await;
                assert_eq!(parsed_block.body(), b"Hello world!");
            },
        )
        .await;
    }

    #[tokio::test]
    pub async fn send_between_com_hubs() {
        run_with_coupled_com_hubs(async |a, mut b| {
            // send block via com hub to proxy interface
            let (block, _) = a
                .com_hub
                .new_default_block_builder()
                .with_body(b"Hello world!")
                .build()
                .await;
            a.com_hub
                .send_own_block_async(
                    &block,
                    EndpointReceivers::new(vec![TEST_ENDPOINT_B.clone()]),
                )
                .await
                .unwrap();

            // get received single block on com hub b
            let next_block = b.incoming_sections_receiver.next().await.unwrap();
            if let IncomingSection::SingleBlock((Some(block), _)) = next_block {
                assert_eq!(block.body(), b"Hello world!");
            } else {
                panic!("Expected single block section");
            }
        })
        .await;
    }

    #[tokio::test]
    pub async fn send_block_to_invalid_receiver() {
        run_with_com_hub_and_proxy_interface(
            async move |com_hub, _, _, _, _| {
                let (block, _) = com_hub
                    .new_default_block_builder()
                    .with_body(b"Hello world!")
                    .build()
                    .await;
                // cannot send to endpoint c, since only interface is not a fallback interface and only knows endpoint b

                let res = com_hub
                    .send_own_block_async(
                        &block,
                        EndpointReceivers::new(vec![TEST_ENDPOINT_C.clone()]),
                    )
                    .await;
                assert!(res.is_err());
            },
        )
        .await;
    }

    #[tokio::test]
    pub async fn send_block_via_multiple_interfaces() {
        run_with_com_hub(|com_hub, _, _| async move {
            let (_sender_b, mut outgoing_block_receiver_b) =
                add_proxy_interface_to_com_hub(
                    com_hub.clone(),
                    TEST_ENDPOINT_B.clone(),
                )
                .await;
            let (_sender_c, mut outgoing_block_receiver_c) =
                add_proxy_interface_to_com_hub(
                    com_hub.clone(),
                    TEST_ENDPOINT_C.clone(),
                )
                .await;
            com_hub.print_metadata();

            let (block, _) = com_hub
                .new_default_block_builder()
                .with_body(b"Hello world!")
                .build()
                .await;

            com_hub
                .send_own_block_async(
                    &block,
                    EndpointReceivers::new(vec![
                        TEST_ENDPOINT_B.clone(),
                        TEST_ENDPOINT_C.clone(),
                    ]),
                )
                .await
                .unwrap();

            // skip hello blocks
            outgoing_block_receiver_b.next().await.unwrap();
            outgoing_block_receiver_c.next().await.unwrap();

            // block should be sent via both interfaces
            let outgoing_block_b =
                outgoing_block_receiver_b.next().await.unwrap();
            let outgoing_block_b_raw =
                RawDXBBlock::try_from_slice(&outgoing_block_b).unwrap();
            let parsed_block_b =
                outgoing_block_b_raw.to_parsed_block_unchecked().await;

            let outgoing_block_c =
                outgoing_block_receiver_c.next().await.unwrap();
            let outgoing_block_c_raw =
                RawDXBBlock::try_from_slice(&outgoing_block_c).unwrap();
            let parsed_block_c =
                outgoing_block_c_raw.to_parsed_block_unchecked().await;

            assert_eq!(parsed_block_b.body(), b"Hello world!");
            assert_eq!(parsed_block_c.body(), b"Hello world!");
        })
        .await
    }

    #[tokio::test]
    pub async fn receive() {
        flexi_logger::init();
        run_with_com_hub_and_proxy_interface(
            async move |com_hub,
                        mut incoming_data_sender,
                        _,
                        mut incoming_sections_receiver,
                        _| {
                // ensure keys of endpoint b are known (can't request)
                com_hub
                    .key_manager
                    .register_endpoint_key(
                        TEST_ENDPOINT_B.clone(),
                        PeerPublicSignatureKey::default(),
                    )
                    .unwrap();

                // create block and send it via the incoming data sender to the com hub
                let (block, _) = DXBBlockBuilder::new(
                    TEST_ENDPOINT_B.clone(),
                    BlockId::default(),
                )
                .with_body(b"Hello world!")
                .with_is_end_of_section(true)
                .with_is_end_of_context(true)
                .build()
                .await;
                let block_bytes = block.build_addressed_block(
                    EndpointReceivers::new(vec![TEST_ENDPOINT_A.clone()]),
                    0,
                    false,
                );
                incoming_data_sender
                    .start_send(block_bytes.to_vec())
                    .unwrap();

                let incoming_section =
                    incoming_sections_receiver.next().await.unwrap();
                if let IncomingSection::SingleBlock((Some(block), _)) =
                    incoming_section
                {
                    assert_eq!(block.body(), b"Hello world!");
                } else {
                    panic!("Expected single block section");
                }
            },
        )
        .await;
    }

    #[tokio::test]
    pub async fn receive_multiple_blocks_single_section() {
        run_with_com_hub_and_proxy_interface(
            async move |com_hub,
                        mut incoming_data_sender,
                        _,
                        mut incoming_sections_receiver,
                        _| {
                // ensure keys of endpoint b are known (can't request)
                com_hub
                    .key_manager
                    .register_endpoint_key(
                        TEST_ENDPOINT_B.clone(),
                        PeerPublicSignatureKey::default(),
                    )
                    .unwrap();

                let blocks = vec![
                    DXBBlockBuilder::new(
                        TEST_ENDPOINT_B.clone(),
                        BlockId {
                            context_id: 0,
                            section_index: 0,
                            block_number: 0,
                        },
                    )
                    .with_body(b"a")
                    .build()
                    .await
                    .0,
                    DXBBlockBuilder::new(
                        TEST_ENDPOINT_B.clone(),
                        BlockId {
                            context_id: 0,
                            section_index: 0,
                            block_number: 1,
                        },
                    )
                    .with_body(b"b")
                    .build()
                    .await
                    .0,
                    DXBBlockBuilder::new(
                        TEST_ENDPOINT_B.clone(),
                        BlockId {
                            context_id: 0,
                            section_index: 0,
                            block_number: 2,
                        },
                    )
                    .with_body(b"c")
                    .with_is_end_of_context(true)
                    .with_is_end_of_section(true)
                    .build()
                    .await
                    .0,
                ];
                let blocks_count = blocks.len();

                send_blocks_to_endpoint(
                    &mut incoming_data_sender,
                    TEST_ENDPOINT_A.clone(),
                    &blocks,
                )
                .await;

                let incoming_blocks =
                    get_collected_received_blocks_from_receiver(
                        &mut incoming_sections_receiver,
                        CollectedBlockType::BlockStream,
                        blocks_count,
                    )
                    .await;

                for (incoming_block, block) in
                    incoming_blocks.iter().zip(blocks.iter())
                {
                    assert_eq!(
                        incoming_block.body(),
                        block.get_body().unwrap()
                    );
                }
            },
        )
        .await;
    }

    #[tokio::test]
    pub async fn receive_multiple_separate_blocks() {
        run_with_com_hub_and_proxy_interface(
            async move |com_hub,
                        mut incoming_data_sender,
                        _,
                        mut incoming_sections_receiver,
                        _| {
                // ensure keys of endpoint b are known (can't request)
                com_hub
                    .key_manager
                    .register_endpoint_key(
                        TEST_ENDPOINT_B.clone(),
                        PeerPublicSignatureKey::default(),
                    )
                    .unwrap();

                let blocks = vec![
                    DXBBlockBuilder::new(
                        TEST_ENDPOINT_B.clone(),
                        BlockId {
                            context_id: 0,
                            section_index: 1,
                            block_number: 0,
                        },
                    )
                    .with_is_end_of_context(true)
                    .with_is_end_of_section(true)
                    .with_body(b"a")
                    .build()
                    .await
                    .0,
                    DXBBlockBuilder::new(
                        TEST_ENDPOINT_B.clone(),
                        BlockId {
                            context_id: 0,
                            section_index: 2,
                            block_number: 0,
                        },
                    )
                    .with_is_end_of_context(true)
                    .with_is_end_of_section(true)
                    .with_body(b"b")
                    .build()
                    .await
                    .0,
                    DXBBlockBuilder::new(
                        TEST_ENDPOINT_B.clone(),
                        BlockId {
                            context_id: 0,
                            section_index: 3,
                            block_number: 0,
                        },
                    )
                    .with_body(b"c")
                    .with_is_end_of_context(true)
                    .with_is_end_of_section(true)
                    .build()
                    .await
                    .0,
                ];

                let blocks_count = blocks.len();

                send_blocks_to_endpoint(
                    &mut incoming_data_sender,
                    TEST_ENDPOINT_A.clone(),
                    &blocks,
                )
                .await;

                let incoming_blocks =
                    get_collected_received_blocks_from_receiver(
                        &mut incoming_sections_receiver,
                        CollectedBlockType::SingleBocks,
                        blocks_count,
                    )
                    .await;

                for (incoming_block, block) in
                    incoming_blocks.iter().zip(blocks.iter())
                {
                    assert_eq!(
                        incoming_block.body(),
                        block.get_body().unwrap()
                    );
                }
            },
        )
        .await;
    }

    // #[async_test]
    // pub async fn reconnect() {
    //     let com_hub = create_mock_com_hub();
    //
    //     // TODO #738: refactor using proxy
    //
    //     // create a new interface, open it and add it to the com_hub
    //     let (base_interface, interface_with_receivers) =
    //         ComInterfaceProxy::create_interface(ComInterfaceProperties::default());
    //
    //     // add base_interface to com_hub
    //     com_hub
    //         ._register_com_interface(
    //             interface_with_receivers,
    //             InterfacePriority::default(),
    //         )
    //         .unwrap();
    //
    //     // check that the interface is connected
    //     assert_eq!(
    //         base_interface.state.lock().unwrap().get(),
    //         ComInterfaceState::Connected
    //     );
    //
    //     // check that the interface is in the com_hub
    //     assert_eq!(com_hub.interface_manager().borrow().interfaces.len(), 2); // loopback + base_interface
    //     assert!(com_hub.has_interface(&base_interface.uuid));
    //
    //     // simulate a disconnection by closing the interface
    //     // This action is normally done by the interface itself
    //     // but we do it manually here to test the reconnection
    //     // TODO #739: reconnect
    //     // // check that the interface is not connected
    //     // // and that the close_timestamp is set
    //     // assert_eq!(
    //     //     base_interface.state.lock().unwrap().get(),
    //     //     ComInterfaceState::NotConnected
    //     // );
    //     //
    //     // assert!(
    //     //     base_interface
    //     //         .com_interface
    //     //         .properties()
    //     //         .close_timestamp
    //     //         .is_some()
    //     // );
    //     //
    //     // // the interface should not be reconnected yet
    //     // yield_now().await;
    //     //
    //     // assert_eq!(
    //     //     base_interface.com_interface.current_state(),
    //     //     ComInterfaceState::NotConnected
    //     // );
    //     //
    //     // // wait for the reconnection to happen
    //     // tokio::time::sleep(Duration::from_secs(1)).await;
    //     //
    //     // // check that the interface is connected again
    //     // // and that the close_timestamp is reset
    //     // yield_now().await;
    //     //
    //     // assert_eq!(
    //     //     base_interface.com_interface.current_state(),
    //     //     ComInterfaceState::Connected
    //     // );
    // }

    fn count_outgoing_who_are_you_blocks(
        com_hub: &ComHub,
    ) -> Rc<core::cell::Cell<usize>> {
        let count = Rc::new(core::cell::Cell::new(0));
        let count_clone = count.clone();
        com_hub.register_block_interceptor(super::BlockInterceptor::new(
            move |captured| {
                if matches!(captured.direction, super::BlockDirection::Outgoing)
                    && let Ok(block) = RawDXBBlock::try_from_slice(captured.block)
                    && block.block_type()
                        == crate::global::protocol_structures::block_header::BlockType::WhoAreYou
                {
                    count_clone.set(count_clone.get() + 1);
                }
            },
            false,
        ));
        count
    }

    #[tokio::test]
    pub async fn concurrent_key_requests_send_single_who_are_you() {
        run_with_coupled_com_hubs(async |a, _b| {
            let who_are_you_count =
                count_outgoing_who_are_you_blocks(&a.com_hub);

            let (first, second) = futures::future::join(
                a.com_hub.request_endpoint_key(TEST_ENDPOINT_B.clone()),
                a.com_hub.request_endpoint_key(TEST_ENDPOINT_B.clone()),
            )
            .await;

            assert_eq!(first, Ok(()));
            assert_eq!(second, Ok(()));
            assert_eq!(who_are_you_count.get(), 1);
            // no pending request is left behind
            assert!(a.com_hub.pending_key_requests.borrow().is_empty());

            // a new request afterwars sends a new WhoAreYou block
            assert_eq!(
                a.com_hub
                    .request_endpoint_key(TEST_ENDPOINT_B.clone())
                    .await,
                Ok(())
            );
            assert_eq!(who_are_you_count.get(), 2);
        })
        .await;
    }

    #[tokio::test]
    pub async fn key_request_to_unresponsive_endpoint_fails() {
        run_with_coupled_com_hubs(async |a, _b| {
            let unknown_endpoint = Endpoint::new("@unknown_endpoint");
            let result = crate::task::timeout(
                a.com_hub.options.default_receive_timeout
                    + core::time::Duration::from_secs(2),
                a.com_hub.request_endpoint_key(unknown_endpoint),
            )
            .await;

            // the request must finis and return err
            assert_eq!(result, Ok(Err(())));
            assert!(a.com_hub.pending_key_requests.borrow().is_empty());
        })
        .await;
    }
}
