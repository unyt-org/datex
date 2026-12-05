use super::serializable::Serializable;
use crate::values::core_values::endpoint::Endpoint;
use binrw::{BinRead, BinWrite};

use modular_bitfield::{Specifier, bitfield, prelude::B43};
use strum_macros::Display;

// 4 bit
#[derive(
    Debug,
    Display,
    PartialEq,
    Clone,
    Copy,
    Default,
    Specifier,
    serde::Serialize,
    serde::Deserialize,
)]
#[bits = 4]
pub enum BlockType {
    #[default]
    /// A normal request block that might have side effects and might contain executable instructions.
    /// Normally expects a response block in return.
    Request = 0,
    /// A response block that is sent in response to a request block, containing the result of the request execution, if any.
    Response = 1,
    /// A block that is sent to an endpoint whose public keys are not known. Contains the senders own public keys in the body.
    WhoAreYou = 2,
    /// A block that is sent as a response to a WhoAreYou block, containing the senders public keys in the body.
    ItsAMe = 3,
    /// A block that is sent to an endpoint announcing the senders public keys.
    Hello = 4,
    /// A block used to trace network routing, sent from the endpoint that wants to record a trace.
    Trace = 5,
    /// A block used to trace network routing, sent back from a traced endpoint.
    TraceBack = 6,
}

impl BlockType {
    pub fn is_response(&self) -> bool {
        matches!(
            self,
            BlockType::Response | BlockType::TraceBack | BlockType::ItsAMe
        )
    }

    pub fn is_tracing_block(&self) -> bool {
        matches!(self, BlockType::Trace | BlockType::TraceBack)
    }

    /// Whether the block type is a block that contains endpoint keys in the body (WhoAreYou or Hello)
    pub fn is_block_with_endpoint_keys(&self) -> bool {
        matches!(
            self,
            BlockType::WhoAreYou | BlockType::Hello | BlockType::ItsAMe
        )
    }
}

// 21 bit + 43 bit = 64 bit
/// has_side_effects: If set, the block can have side effects that change external state. Default is true
/// has_only_data: If set, the block does only contain data and no executable instructions. Default is false
#[bitfield]
#[derive(BinWrite, BinRead, Clone, Copy, Debug, PartialEq, Eq)]
#[bw(map = |&x| Self::into_bytes(x))]
#[br(map = Self::from_bytes)]
#[brw(little)]
pub struct FlagsAndTimestamp {
    /// The base type of the block, e.g. request, response, hello, ...
    pub block_type: BlockType,
    /// Indicates if the block can have side effects that change external state.
    pub has_side_effects: bool,
    /// Indicates if the block only contains data and no executable instructions.
    pub has_only_data: bool,
    /// Indicates if the block is the last block of a section.
    pub is_end_of_section: bool,
    /// Indicates if the block is the last block of a context. Any cached state of the context can be discarded after this block.
    pub is_end_of_context: bool,
    /// Indicates if the block has a lifetime field. If set, the block will be discarded after the lifetime expires.
    pub has_lifetime: bool,
    /// Indicates if the block has a represented_by field. If set, the block is represented by another endpoint.
    pub has_represented_by: bool,
    /// Indicates if the block has an initialization vector (IV) for encryption.
    pub has_iv: bool,
    /// Indicates if the block is compressed. If set, the block body is compressed and needs to be decompressed before processing.
    pub is_compressed: bool,
    /// Indicates if the block has a signature in the last subblock. If set, the block does not have a signature in the header, but in the last subblock of the current section.
    pub is_signature_in_last_subblock: bool,
    /// Indicates if the block has a skip_after_block field.
    pub has_skip_after_block: bool,
    /// Indicates if the block is a debug block. Debug blocks should be hidden e.g. in the Inspector
    pub is_debug_block: bool,
    #[allow(unused)]
    unused_2: bool,
    #[allow(unused)]
    unused_3: bool,
    #[allow(unused)]
    unused_4: bool,
    #[allow(unused)]
    unused_5: bool,
    #[allow(unused)]
    unused_6: bool,
    #[allow(unused)]
    unused_7: bool,

    pub creation_timestamp: B43,
}

mod flags_and_timestamp_serde {
    use super::*;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    struct FlagsHelper {
        block_type: BlockType,
        has_side_effects: bool,
        has_only_data: bool,
        is_end_of_section: bool,
        is_end_of_context: bool,
        has_lifetime: bool,
        has_represented_by: bool,
        has_iv: bool,
        is_compressed: bool,
        is_signature_in_last_subblock: bool,
        has_skip_after_block: bool,
        is_debug_block: bool,
        creation_timestamp: u64,
    }

    impl Serialize for FlagsAndTimestamp {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let helper = FlagsHelper {
                block_type: self.block_type(),
                has_side_effects: self.has_side_effects(),
                has_only_data: self.has_only_data(),
                is_end_of_section: self.is_end_of_section(),
                is_end_of_context: self.is_end_of_context(),
                has_lifetime: self.has_lifetime(),
                has_represented_by: self.has_represented_by(),
                has_iv: self.has_iv(),
                is_compressed: self.is_compressed(),
                is_signature_in_last_subblock: self
                    .is_signature_in_last_subblock(),
                creation_timestamp: self.creation_timestamp(),
                has_skip_after_block: self.has_skip_after_block(),
                is_debug_block: self.is_debug_block(),
            };
            helper.serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for FlagsAndTimestamp {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let helper = FlagsHelper::deserialize(deserializer)?;
            Ok(FlagsAndTimestamp::new()
                .with_block_type(helper.block_type)
                .with_has_side_effects(helper.has_side_effects)
                .with_has_only_data(helper.has_only_data)
                .with_is_end_of_section(helper.is_end_of_section)
                .with_is_end_of_context(helper.is_end_of_context)
                .with_has_lifetime(helper.has_lifetime)
                .with_has_represented_by(helper.has_represented_by)
                .with_has_iv(helper.has_iv)
                .with_is_compressed(helper.is_compressed)
                .with_has_skip_after_block(helper.has_skip_after_block)
                .with_is_debug_block(helper.is_debug_block)
                .with_is_signature_in_last_subblock(
                    helper.is_signature_in_last_subblock,
                )
                .with_creation_timestamp(helper.creation_timestamp))
        }
    }
}

impl Default for FlagsAndTimestamp {
    fn default() -> Self {
        FlagsAndTimestamp::new()
            .with_block_type(BlockType::Request)
            .with_has_side_effects(true)
            .with_has_only_data(false)
            .with_is_end_of_section(true)
            .with_is_end_of_context(true)
            .with_has_lifetime(false)
            .with_has_represented_by(false)
            .with_has_iv(false)
            .with_is_compressed(false)
            .with_has_skip_after_block(false)
            .with_is_debug_block(false)
            .with_is_signature_in_last_subblock(false)
    }
}

/// An id that uniquely identifies a block for a given endpoint.
/// It is not globally unique, as multiple endpoints can create blocks with the same block id.
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Debug,
    Clone,
    Default,
    BinWrite,
    BinRead,
    PartialEq,
    Eq,
)]
#[brw(little)]
pub struct BlockId {
    /// A unique id that defines the context in which this block lives
    /// A context has a persistent state that can e.g. contain DATEX variables
    pub context_id: u32,
    /// A section is a collection of multiple sequential blocks inside the same context
    /// (each with an incrementing block number)
    /// When a new section starts, the block number is not reset but continues to increment
    pub section_index: u16,
    /// A unique number that identifies a block inside a block context
    /// The context_id combined with the block_number define a unique block from a specific endpoint
    /// the block id (endpoint, context_id, block_number) defines a globally unique block
    /// Note: blocks ids are not completely unique, when the block_number or section_index overflows,
    /// it starts from 0 again, leading to duplicate block ids after a while
    pub block_number: u16,
}

// min: 16 byte
// max 8 + 8 byte + 4 byte + 21 byte + 16 byte = 57 byte
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Debug,
    Clone,
    Default,
    BinWrite,
    BinRead,
    PartialEq,
    Eq,
)]
#[brw(little)]
pub struct BlockHeader {
    pub block_id: BlockId,

    pub flags_and_timestamp: FlagsAndTimestamp,

    /// When set, this indicates that all blocks between [skip_after_block] and the current [block_number]
    /// should be skipped and don't need to be awaited
    /// TODO: improve this
    #[brw(if(flags_and_timestamp.has_skip_after_block()))]
    pub skip_after_block: Option<u16>,

    #[brw(if(flags_and_timestamp.has_lifetime()))]
    pub lifetime: Option<u32>,

    #[brw(if(flags_and_timestamp.has_represented_by()))]
    pub represented_by: Option<Endpoint>,

    #[brw(if(flags_and_timestamp.has_iv()))]
    pub iv: Option<[u8; 16]>,
}

impl Serializable for BlockHeader {}

impl BlockHeader {
    pub fn block_type(&self) -> BlockType {
        self.flags_and_timestamp.block_type()
    }
}
