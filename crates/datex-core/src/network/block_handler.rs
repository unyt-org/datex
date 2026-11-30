use crate::{
    channel::mpsc::{
        UnboundedReceiver, UnboundedSender, create_unbounded_channel,
    },
    collections::HashMap,
    global::dxb_block::{
        DXBBlock,
        global_block_id::GlobalBlockId,
        incoming_section::{
            IncomingBlockNumber, IncomingContextId, IncomingEndpointContextId,
            IncomingEndpointContextSectionId, IncomingSection,
            IncomingSectionIndex, OutgoingContextId, OutgoingSectionIndex,
        },
    },
    network::com_interfaces::com_interface::socket::ComInterfaceSocketUUID,
    random::RandomState,
};
use alloc::rc::Weak;

use crate::{disassembler::print_disassembled, prelude::*};
use core::{cell::RefCell, fmt::Debug};
use log::{info, warn};
use ringmap::RingMap;
use crate::global::dxb_block::dxb_common::DXBCommon;
use crate::global::dxb_block::dxb_parsed::ParsedDXBBlock;
use crate::global::dxb_block::dxb_raw::RawDXBBlock;

// TODO #170: store scope memory
#[derive(Debug)]
pub struct ScopeContext {
    pub next_section_index: IncomingSectionIndex,
    pub next_block_number: IncomingBlockNumber,
    /// timestamp of the last keep alive block
    /// when a specific time has passed since the timestamp, the scope context is disposed
    /// TODO #171: implement dispose of scope context
    pub keep_alive_timestamp: u64,
    // a reference to the sender for the current section
    pub current_queue_sender: Option<UnboundedSender<ParsedDXBBlock>>,
    // a cache for all blocks indexed by their block number
    pub cached_blocks: BTreeMap<IncomingBlockNumber, ParsedDXBBlock>,
}

/// A scope context storing scopes of incoming DXB blocks
impl Default for ScopeContext {
    fn default() -> Self {
        ScopeContext {
            next_section_index: 0,
            next_block_number: 0,
            keep_alive_timestamp: crate::time::now_ms(),
            current_queue_sender: None,
            cached_blocks: BTreeMap::new(),
        }
    }
}

// fn that gets a scope context as callback
type SectionObserver = Box<dyn FnMut(IncomingSection)>;

// FIXME: handle backpressure for incoming sections in block handler with optional bounded senders/receivers

// pub type IncomingSectionSender = Sender<IncomingSection>;
// pub type IncomingSectionReceiver = Receiver<IncomingSection>;
//
// const INCOMING_SECTIONS_CHANNEL_CAPACITY: usize = 2;
//
// pub fn create_incoming_sections_channel() -> (IncomingSectionSender, IncomingSectionReceiver) {
//     create_bounded_channel(INCOMING_SECTIONS_CHANNEL_CAPACITY)
// }

pub type IncomingSectionSender = UnboundedSender<IncomingSection>;
pub type IncomingSectionReceiver = UnboundedReceiver<IncomingSection>;
pub fn create_incoming_sections_channel()
-> (IncomingSectionSender, IncomingSectionReceiver) {
    create_unbounded_channel()
}

/// A wrapper for the incoming section receiver that removes the observer from the block handler when dropped
pub struct IncomingSectionReceiverWrapper {
    rx: IncomingSectionReceiver,
    key: (OutgoingContextId, OutgoingSectionIndex),
    observers: Weak<
        RefCell<
            HashMap<
                (OutgoingContextId, OutgoingSectionIndex),
                Box<dyn FnMut(IncomingSection)>,
            >,
        >,
    >,
}

impl IncomingSectionReceiverWrapper {
    pub async fn next(&mut self) -> Option<IncomingSection> {
        self.rx.next().await
    }
}

impl Drop for IncomingSectionReceiverWrapper {
    fn drop(&mut self) {
        if let Some(observers) = self.observers.upgrade() {
            observers.borrow_mut().remove(&self.key);
        }
    }
}

#[derive(Clone, Debug)]
pub struct BlockHistoryData {
    /// if block originated from local endpoint, the socket uuid is None,
    /// otherwise it is the uuid of the incoming socket
    pub original_socket_uuid: Option<ComInterfaceSocketUUID>,
}

pub struct BlockHandler {
    pub current_context_id: RefCell<OutgoingContextId>,

    /// a map of active request scopes for incoming blocks
    pub block_cache: RefCell<HashMap<IncomingEndpointContextId, ScopeContext>>,

    /// a queue of incoming request scopes
    /// the scopes can be retrieved from the request_scopes map
    pub incoming_sections_sender: RefCell<IncomingSectionSender>,

    /// a map of observers for incoming response blocks (by context_id + block_index)
    /// contains an observer callback and an optional queue of blocks if the response block is a multi-block stream
    pub section_observers: Rc<
        RefCell<
            HashMap<(IncomingContextId, IncomingSectionIndex), SectionObserver>,
        >,
    >,

    /// history of all incoming blocks
    pub incoming_blocks_history:
        RefCell<RingMap<GlobalBlockId, BlockHistoryData, RandomState>>,
}

impl Debug for BlockHandler {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("BlockHandler")
            .field("current_context_id", &self.current_context_id)
            // .field("block_cache", &self.block_cache)
            .field("incoming_blocks_history", &self.incoming_blocks_history)
            .finish()
    }
}

impl BlockHandler {
    pub const DEFAULT_HISTORY_CAPACITY: usize = 200; // TODO: adjust for different targets;

    pub fn init(
        incoming_sections_sender: IncomingSectionSender,
        history_capacity: usize,
    ) -> BlockHandler {
        BlockHandler {
            current_context_id: RefCell::new(0),
            block_cache: RefCell::new(HashMap::new()),
            incoming_sections_sender: RefCell::new(incoming_sections_sender),
            section_observers: Rc::new(RefCell::new(HashMap::new())),
            incoming_blocks_history: RefCell::new(
                RingMap::with_capacity_and_hasher(
                    history_capacity,
                    RandomState::default(),
                ),
            ),
        }
    }

    /// Adds a block to the history of incoming blocks
    /// if the block is not already in the history
    /// returns true if the block was added and not already in the history
    pub fn add_block_id_to_history(
        &self,
        block_id: GlobalBlockId,
        original_socket_uuid: Option<ComInterfaceSocketUUID>,
    ) {
        let mut history = self.incoming_blocks_history.borrow_mut();
        // only add if original block
        if !history.contains_key(&block_id) {
            let block_data = BlockHistoryData {
                original_socket_uuid,
            };
            history.insert(block_id, block_data);
        }
    }

    /// Checks if a block is already in the history
    pub fn is_block_in_history(&self, block: &RawDXBBlock) -> bool {
        let history = self.incoming_blocks_history.borrow();
        let block_id = block.get_block_id();
        history.contains_key(&block_id)
    }

    pub fn get_block_data_from_history(
        &self,
        block: &RawDXBBlock,
    ) -> Option<BlockHistoryData> {
        let history = self.incoming_blocks_history.borrow();
        let block_id = block.get_block_id();
        history.get(&block_id).cloned()
    }

    /// Handles an incoming block by either putting it into the request queue
    /// or calling the observer for the block if it is a response block
    pub fn handle_incoming_block(&self, block: ParsedDXBBlock) {
        info!("Handling incoming block...");
        let context_id = block.block_header.block_id.context_id;
        let section_index = block.block_header.block_id.section_index;
        let block_number = block.block_header.block_id.block_number;
        let is_response = block
            .block_header
            .flags_and_timestamp
            .block_type()
            .is_response();

        info!(
            "Received block (context={context_id}, section={section_index}, block_nr={block_number})"
        );
        print_disassembled(&block.body);

        // handle observers if response block
        if is_response {
            self.handle_incoming_response_block(block);
        } else {
            self.handle_incoming_request_block(block);
        }
    }

    // Handles incoming request blocks by putting them into the request queue
    fn handle_incoming_request_block(&self, block: ParsedDXBBlock) {
        let new_sections =
            self.extract_complete_sections_with_new_incoming_block(block);
        // put into request queue
        let sender = &self.incoming_sections_sender;
        for section in new_sections {
            sender.borrow_mut().start_send(section).unwrap();
        }
    }

    /// Handles incoming response blocks by calling the observer if an observer is registered
    /// Returns true when the observer has consumed all blocks and should be removed
    fn handle_incoming_response_block(&self, block: ParsedDXBBlock) {
        let context_id = block.block_header.block_id.context_id;
        let endpoint_context_id = IncomingEndpointContextId {
            sender: block.routing_header.sender.clone(),
            context_id,
        };
        let new_sections =
            self.extract_complete_sections_with_new_incoming_block(block);
        // try to call (and remove) the observer for the incoming response block
        for section in new_sections {
            let section_index = section.get_section_index();

            if let Some(mut observer) = self
                .section_observers
                .borrow_mut()
                .remove(&(context_id, section_index))
            {
                // call the observer with the new section
                observer(section);
            } else {
                // no observer for this scope id + block index
                log::warn!(
                    "No observer for incoming response block (scope={endpoint_context_id:?}, block={section_index}), dropping block"
                );
            };
        }
    }

    /// Takes a new incoming block and returns a vector of all new available incoming sections
    /// for the block's scope
    fn extract_complete_sections_with_new_incoming_block(
        &self,
        block: ParsedDXBBlock,
    ) -> Vec<IncomingSection> {
        let section_index = block.block_header.block_id.section_index;
        let block_number = block.block_header.block_id.block_number;
        let skip_after_block = block.block_header.skip_after_block;
        let is_end_of_section =
            block.block_header.flags_and_timestamp.is_end_of_section();
        let is_end_of_context =
            block.block_header.flags_and_timestamp.is_end_of_context();
        let endpoint_context_id = IncomingEndpointContextId {
            sender: block.routing_header.sender.clone(),
            context_id: block.block_header.block_id.context_id,
        };
        let section_context_id = IncomingEndpointContextSectionId::new(
            endpoint_context_id.clone(),
            section_index,
        );

        // get scope context if it already exists
        let has_scope_context =
            { self.block_cache.borrow().contains_key(&endpoint_context_id) };

        // Case 1: shortcut if no scope context exists and the block is a single block
        if !has_scope_context
            && block_number == 0
            && (is_end_of_section || is_end_of_context)
        {
            return vec![IncomingSection::SingleBlock((
                Some(block),
                section_context_id.clone(),
            ))];
        }

        // make sure a scope context exists from here on
        let mut request_scopes = self.block_cache.borrow_mut();
        let scope_context = request_scopes
            .entry(endpoint_context_id.clone())
            .or_default();

        // TODO #172: what happens if the endpoint has not received all blocks starting with block_number 0?
        // we should still potentially process those blocks

        // special handling of skipped blocks:
        if let Some(skip_after_block) = skip_after_block {
            // if skip_after_block is set and is next_block_number is skip_after_block + 1
            // set next_block_number to current block (skip all blocks up to the current block)
            if scope_context.next_block_number == skip_after_block + 1 {
                scope_context.next_block_number = block_number;
            }
            // if skip_after_block is set and next_block_number is less than or
            // equal to skip_after_block, we still need to wait for some blocks
            else if scope_context.next_block_number <= skip_after_block {
                todo!()
            }
            // if skip_after_block is set and next_block_number is greater than skip_after_block + 1,
            // we accidentally already received and handled blocks that should have been skipped.
            else {
                log::warn!(
                    "Received block with skip_after_block={} but next_block_number is {}.",
                    skip_after_block,
                    scope_context.next_block_number
                );
                scope_context.next_block_number = block_number;
            }
        }

        // Case 2: if the block is the next expected block in the current section, put it into the
        // section block queue and try to drain blocks from the cache
        if block_number == scope_context.next_block_number {
            // list of IncomingSections that is returned at the end
            let mut new_blocks = vec![];

            // initial values for loop variables from input block
            let mut is_end_of_context = is_end_of_context;
            let mut is_end_of_section = is_end_of_section;
            let mut next_block = block;
            let mut section_index = section_index;

            // loop over the input block and potential blocks from the cache until the next block cannot be found
            // or the end of the scope is reached
            loop {
                if let Some(sender) = &mut scope_context.current_queue_sender {
                    // send the next block to the section queue receiver
                    sender.start_send(next_block).expect(
                        "Failed to send block to current section queue",
                    );
                } else {
                    // create a new block queue for the current section
                    let (mut sender, receiver) = create_unbounded_channel();

                    // add the first block to the queue
                    new_blocks.push(IncomingSection::BlockStream((
                        Some(receiver),
                        IncomingEndpointContextSectionId::new(
                            endpoint_context_id.clone(),
                            section_index,
                        ),
                    )));

                    // send the next block to the section queue receiver
                    sender.start_send(next_block).expect(
                        "Failed to send first block to current section queue",
                    );

                    scope_context.current_queue_sender = Some(sender);
                }

                // cleanup / prepare for next block =======================
                // increment next block number
                scope_context.next_block_number += 1;

                // if end of scope, remove the scope context
                if is_end_of_context {
                    request_scopes.remove(&endpoint_context_id);
                    break;
                }
                // cleanup if section is finished
                else if is_end_of_section {
                    // increment section index
                    scope_context.next_section_index += 1;
                    // close and remove the current section queue sender
                    if let Some(sender) =
                        scope_context.current_queue_sender.take()
                    {
                        sender.close_channel();
                    }
                }
                // ========================================================

                // check if next block is in cache for next iteration
                if let Some(next_cached_block) = scope_context
                    .cached_blocks
                    .remove(&scope_context.next_block_number)
                {
                    // check if block is end of section
                    is_end_of_section = next_cached_block
                        .block_header
                        .flags_and_timestamp
                        .is_end_of_section();
                    // check if block is end of scope
                    is_end_of_context = next_cached_block
                        .block_header
                        .flags_and_timestamp
                        .is_end_of_context();
                    // set next block
                    next_block = next_cached_block;

                    // update section index from next block
                    section_index = next_block.block_header.block_id.section_index;
                }
                // no more blocks in cache, break
                else {
                    break;
                }
            }

            new_blocks
        }
        // Case 3: if the block is not the next expected block in the current section,
        // put it into the block cache
        else {
            // check if block is already in cache
            // TODO #173: this should not happen, we should make sure duplicate blocks are dropped before
            if scope_context.cached_blocks.contains_key(&block_number) {
                log::warn!(
                    "Block {block_number} already in cache, dropping block"
                );
            }

            // add block to cache
            scope_context.cached_blocks.insert(block_number, block);

            vec![]
        }
    }

    pub fn get_new_context_id(&self) -> OutgoingContextId {
        *self.current_context_id.borrow_mut() += 1;
        *self.current_context_id.borrow()
    }

    /// Adds a new observer for incoming blocks with a specific scope id and block index
    /// Returns a receiver that can be awaited to get the incoming sections
    pub fn register_incoming_block_observer(
        &self,
        context_id: OutgoingContextId,
        section_index: OutgoingSectionIndex,
    ) -> IncomingSectionReceiverWrapper {
        let (tx, rx) = create_incoming_sections_channel();
        let tx = Rc::new(RefCell::new(tx));

        // create observer callback for scope id + block index
        let observer = move |blocks: IncomingSection| {
            if let Err(_e) = tx.borrow_mut().start_send(blocks) {
                warn!(
                    "Failed to send incoming section to observer, receiver was dropped"
                );
            }
        };

        // TODO: are multiple observers allowed?
        if self
            .section_observers
            .borrow()
            .contains_key(&(context_id, section_index))
        {
            panic!(
                "Observer for incoming response block (scope={context_id}, block={section_index}) already exists"
            );
        }

        // add new scope observer
        self.section_observers
            .borrow_mut()
            .insert((context_id, section_index), Box::new(observer));

        IncomingSectionReceiverWrapper {
            rx,
            key: (context_id, section_index),
            observers: Rc::downgrade(&self.section_observers),
        }
    }

    /// Waits for incoming response block with a specific scope id and block index
    pub async fn wait_for_incoming_response_block(
        &self,
        context_id: OutgoingContextId,
        section_index: OutgoingSectionIndex,
    ) -> Option<IncomingSection> {
        let _rx =
            self.register_incoming_block_observer(context_id, section_index);
        // Await the result from the callback
        // FIXME #174
        None
        // rx.next().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        global::{
            dxb_block::{DXBBlock, incoming_section::IncomingSection},
            protocol_structures::{
                block_header::{BlockHeader, FlagsAndTimestamp},
                routing_header::{Receivers, RoutingHeader},
            },
        },
        values::core_values::endpoint::Endpoint,
    };
    use core::str::FromStr;
    #[cfg(feature = "std")]
    use ntest_timeout::timeout;
    use crate::global::protocol_structures::block_header::BlockId;

    lazy_static::lazy_static! {
        pub static ref TEST_ENDPOINT_ORIGIN: Endpoint = Endpoint::from_str("@origin").unwrap();
        pub static ref TEST_ENDPOINT_A: Endpoint = Endpoint::from_str("@test-a").unwrap();
        pub static ref TEST_ENDPOINT_B: Endpoint = Endpoint::from_str("@test-b").unwrap();
    }

    #[tokio::test]
    async fn receive_single_block() {
        let (incoming_sections_sender, mut incoming_sections_receiver) =
            create_incoming_sections_channel();

        let block_handler = BlockHandler::init(
            incoming_sections_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );
        let context_id = block_handler.get_new_context_id();

        // Create a single DXB block
        let block = DXBBlock {
            block_header: BlockHeader {
                block_id: BlockId {
                    context_id,
                    section_index: 0,
                    block_number: 0,
                },
                flags_and_timestamp: FlagsAndTimestamp::new()
                    .with_is_end_of_section(true)
                    .with_is_end_of_context(true),
                ..BlockHeader::default()
            },
            routing_header: RoutingHeader::default()
                .with_sender(TEST_ENDPOINT_A.clone())
                .with_receivers(Receivers::Endpoints(vec![
                    TEST_ENDPOINT_ORIGIN.clone(),
                ]))
                .to_owned(),
            ..DXBBlock::default()
        };
        let block_endpoint_context_id = block.get_endpoint_context_id();

        // Send incoming block to block handler
        block_handler.handle_incoming_block(block);

        // block must be in incoming_sections_receiver
        let incoming_block = incoming_sections_receiver.next().await.unwrap();
        match &incoming_block {
            IncomingSection::SingleBlock((Some(received_block), ..)) => {
                assert_eq!(
                    received_block.get_endpoint_context_id(),
                    block_endpoint_context_id
                );
            }
            _ => panic!("Expected a SingleBlock section"),
        }
    }

    #[tokio::test]
    async fn receive_multiple_blocks() {
        let (incoming_sections_sender, mut incoming_sections_receiver) =
            create_incoming_sections_channel();

        let block_handler = BlockHandler::init(
            incoming_sections_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        let context_id = block_handler.get_new_context_id();
        let section_index = 42;

        // Create multiple DXB blocks for the same context and section
        let mut blocks = gen move {
            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index,
                    block_number: 0,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(false)
                        .with_is_end_of_context(false),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };

            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index,
                    block_number: 1,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(true)
                        .with_is_end_of_context(true),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };
        };

        // 1. Send first block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        info!("Checking incoming sections...");

        // block must be in incoming_sections_queue
        let mut section = incoming_sections_receiver.next().await.unwrap();
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index,
                    section_index
                );

                // blocks queue must contain the first block
                assert!(section.next().await.is_some());
            }
            _ => panic!("Expected a BlockStream section"),
        }

        // 2. Send second block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // no new incoming sections, old section receives new blocks
        // block must be a block stream
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index,
                    section_index
                );
                // blocks queue length must be 2 (was not yet drained)
                assert_eq!(section.drain().await.len(), 1);
            }
            _ => panic!("Expected a BlockStream section"),
        }
    }

    #[tokio::test]
    async fn receive_multiple_blocks_wrong_order() {
        let (incoming_sections_sender, mut incoming_sections_receiver) =
            create_unbounded_channel::<IncomingSection>();

        let block_handler = BlockHandler::init(
            incoming_sections_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        let context_id = block_handler.get_new_context_id();
        let section_index = 42;

        // Create multiple DXB blocks for the same context and section in wrong order
        let mut blocks = gen move {
            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index,
                    block_number: 1,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(true)
                        .with_is_end_of_context(true),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };

            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index,
                    block_number: 0,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(false)
                        .with_is_end_of_context(false),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };
        };

        // 1. Send first block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // 2. Send second block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // block must be in incoming_sections_queue
        let mut section = incoming_sections_receiver.next().await.unwrap();
        // block must be a block stream
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index.clone(),
                    section_index
                );
                // blocks queue length must be 2
                let blocks = section.drain().await;
                assert_eq!(blocks.len(), 2);

                // check order:
                // first block must have block number 0
                let block = blocks.first().unwrap();
                assert_eq!(block.block_header.block_number, 0);
                // second block must have block number 1
                let block = blocks.get(1).unwrap();
                assert_eq!(block.block_header.block_number, 1);
            }
            _ => panic!("Expected a BlockStream section"),
        }
    }

    #[tokio::test]
    async fn receive_multiple_sections() {
        let (incoming_sections_sender, mut incoming_sections_receiver) =
            create_incoming_sections_channel();

        let block_handler = BlockHandler::init(
            incoming_sections_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        let context_id = block_handler.get_new_context_id();
        let section_index_1 = 42;
        let section_index_2 = 43;

        // Create multiple DXB blocks for two sections
        let mut blocks = gen move {
            // first section
            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index: section_index_1,
                    block_number: 0,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(false)
                        .with_is_end_of_context(false),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };

            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index: section_index_1,
                    block_number: 1,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(true)
                        .with_is_end_of_context(false),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };

            // second section, end of context
            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index: section_index_2,
                    block_number: 2,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(false)
                        .with_is_end_of_context(false),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };

            yield DXBBlock {
                block_header: BlockHeader {
                    context_id,
                    section_index: section_index_2,
                    block_number: 3,
                    flags_and_timestamp: FlagsAndTimestamp::new()
                        .with_is_end_of_section(true)
                        .with_is_end_of_context(true),
                    ..BlockHeader::default()
                },
                routing_header: RoutingHeader::default()
                    .with_sender(TEST_ENDPOINT_A.clone())
                    .with_receivers(Receivers::Endpoints(vec![
                        TEST_ENDPOINT_ORIGIN.clone(),
                    ]))
                    .to_owned(),
                ..DXBBlock::default()
            };
        };

        // 1. Send first block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // block must be in incoming_sections_queue
        let mut section = incoming_sections_receiver.next().await.unwrap();
        // block must be a block stream
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index,
                    section_index_1
                );
                // block queue must contain the first block
                assert!(section.next().await.is_some());
            }
            _ => panic!("Expected a BlockStream section"),
        }

        // 2. Send second block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // block must be a block stream
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index,
                    section_index_1
                );

                // blocks queue length must be 1
                assert_eq!(section.drain().await.len(), 1);
            }
            _ => panic!("Expected a BlockStream section"),
        }

        // 3. Send third block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // block must be in incoming_sections_queue
        let mut section = incoming_sections_receiver.next().await.unwrap();
        // block must be a block stream
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index,
                    section_index_2
                );
                // block queue must contain the first block
                assert!(section.next().await.is_some());
            }
            _ => panic!("Expected a BlockStream section"),
        }

        // 4. Send fourth block
        block_handler.handle_incoming_block(blocks.next().unwrap());

        // block must not be in incoming_sections_queue
        // block must be a block stream
        match &section {
            IncomingSection::BlockStream((
                Some(_),
                incoming_context_section_id,
            )) => {
                // section must match
                assert_eq!(
                    incoming_context_section_id.section_index,
                    section_index_2
                );
                // blocks queue length must be 1
                assert_eq!(section.drain().await.len(), 1);
            }
            _ => panic!("Expected a BlockStream section"),
        }
    }

    #[tokio::test]
    #[timeout(2000)]
    #[cfg(feature = "std")]
    async fn await_response_block() {
        use crate::global::protocol_structures::block_header::BlockType;
        let (incoming_sections_sender, _incoming_sections_receiver) =
            create_incoming_sections_channel();

        let block_handler = BlockHandler::init(
            incoming_sections_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        let context_id = block_handler.get_new_context_id();
        let section_index = 42;

        // Create a single DXB block
        let block = DXBBlock {
            block_header: BlockHeader {
                context_id,
                section_index,
                flags_and_timestamp: FlagsAndTimestamp::new()
                    .with_block_type(BlockType::Response)
                    .with_is_end_of_section(true)
                    .with_is_end_of_context(true),
                ..BlockHeader::default()
            },
            routing_header: RoutingHeader::default()
                .with_sender(TEST_ENDPOINT_A.clone())
                .with_receivers(Receivers::Endpoints(vec![
                    TEST_ENDPOINT_ORIGIN.clone(),
                ]))
                .to_owned(),
            ..DXBBlock::default()
        };

        // set observer for the block
        let mut rx = block_handler
            .register_incoming_block_observer(context_id, section_index);

        // Put into incoming queue of mock interface
        block_handler.handle_incoming_block(block);

        // await receiver
        let response = rx.next().await.unwrap();

        // IncomingSection must be a SingleBlock
        match response {
            IncomingSection::SingleBlock((Some(block), _)) => {
                info!("section: {block:?}");
                assert_eq!(block.block_header.context_id, context_id);
                assert_eq!(block.block_header.section_index, section_index);
            }
            _ => panic!("Expected a SingleBlock section"),
        }
    }
}
