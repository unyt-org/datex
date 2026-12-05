use crate::{
    channel::mpsc::{
        UnboundedReceiver, UnboundedSender, create_unbounded_channel,
    },
    global::dxb_block::error::DXBHeaderParsingError,
};

use crate::{global::dxb_block::dxb_raw::RawDXBBlock, prelude::*};
use core::async_iter::AsyncIterator;
use log::{error, info};

#[derive(Debug)]
pub struct BlockCollector {
    // The current block being received.
    current_partial_block: Vec<u8>,

    // The specified length of the current block being received, if known.
    current_block_specified_length: Option<u16>,
}

/// Implements the logic to collect DXB blocks from incoming byte slices.
impl BlockCollector {
    /// Appends received bytes to the internal buffer.
    /// Call [BlockCollector::next_block] afterwards to extract
    /// the complete blocks that are now available.
    fn push(&mut self, slice: &[u8]) {
        self.current_partial_block.extend_from_slice(slice);
    }

    /// Extracts the next complete block from the internal buffer, if any.
    /// Returns `None` if the buffer is empty or only contains an incomplete
    /// block.
    /// A single pushed slice can contain multiple blocks, so this should be
    /// called until it returns `None`.
    fn next_block(&mut self) -> Option<RawDXBBlock> {
        while !self.current_partial_block.is_empty() {
            // Extract the block length from the header if it is not already known.
            if self.current_block_specified_length.is_none() {
                let length_result = RawDXBBlock::extract_dxb_block_length(
                    &self.current_partial_block,
                );

                match length_result {
                    Ok(length) => {
                        self.current_block_specified_length = Some(length);
                        // reserve the missing bytes for this block
                        let missing = (length as usize)
                            .saturating_sub(self.current_partial_block.len());
                        self.current_partial_block.reserve_exact(missing);
                    }
                    Err(DXBHeaderParsingError::InsufficientLength) => {
                        break;
                    }
                    Err(DXBHeaderParsingError::InvalidMagicNumber) => {
                        error!(
                            "Received invalid block header: Invalid Magic Number"
                        );
                        self.current_partial_block.clear();
                        self.current_block_specified_length = None;
                    }
                }
            }

            // If the block length is specified and the current block is long enough, extract the block.
            if let Some(specified_length) = self.current_block_specified_length
            {
                if self.current_partial_block.len() >= specified_length as usize
                {
                    let remaining = self
                        .current_partial_block
                        .split_off(specified_length as usize);
                    let block_bytes = core::mem::replace(
                        &mut self.current_partial_block,
                        remaining,
                    );

                    let block_result = RawDXBBlock::try_from_vec(block_bytes);

                    match block_result {
                        Ok(block) => {
                            self.current_block_specified_length = None;
                            return Some(block);
                        }
                        Err(err) => {
                            error!("Received invalid block header: {err:?}");
                            self.current_partial_block.clear();
                            self.current_block_specified_length = None;
                        }
                    }
                } else {
                    break;
                }
            }
            // otherwise, wait for more data
            else {
                break;
            }
        }
        None
    }

    /// Returns a sender that accepts incoming byte slices and
    /// an async iterator that yields DXB blocks collected from incoming byte slices.
    pub fn create() -> (
        UnboundedSender<Vec<u8>>,
        impl AsyncIterator<Item = RawDXBBlock>,
    ) {
        let (bytes_in_sender, bytes_in_receiver) = create_unbounded_channel();
        let block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };

        (
            bytes_in_sender,
            run_block_collector_task(block_collector, bytes_in_receiver),
        )
    }
}

pub fn run_block_collector_task(
    mut block_collector: BlockCollector,
    mut bytes_in_receiver: UnboundedReceiver<Vec<u8>>,
) -> impl AsyncIterator<Item = RawDXBBlock> {
    async gen move {
        info!("BlockCollector task started");
        while let Some(slice) = bytes_in_receiver.next().await {
            block_collector.push(&slice);
            // yielded all completed blocks (can be multiple)
            while let Some(block) = block_collector.next_block() {
                yield block;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        global::{
            dxb_block::dxb_builder::DXBBlockBuilder,
            protocol_structures::{
                block_header::BlockId,
                routing_header::{Receivers, SignatureType},
            },
        },
        values::core_values::endpoint::Endpoint,
    };

    #[test]
    fn receive_complete_block() {
        let mut block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };

        let block_bytes =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"TestBody")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let raw_block = RawDXBBlock::try_from_bytes(&block_bytes).unwrap();

        block_collector.push(&block_bytes);
        let received_block = block_collector.next_block();
        assert!(received_block.is_some());
        assert_eq!(received_block.unwrap(), raw_block);
    }

    #[test]
    fn receive_block_in_slices() {
        let mut block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };

        let block_bytes =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"TestBody")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let raw_block = RawDXBBlock::try_from_bytes(&block_bytes).unwrap();
        let part1 = &block_bytes[0..5]; // contains full magic number and block length
        let part2 = &block_bytes[5..];

        block_collector.push(part1);
        assert!(block_collector.next_block().is_none());

        assert_eq!(block_collector.current_partial_block.len(), part1.len());
        assert_eq!(
            block_collector.current_block_specified_length,
            Some(block_bytes.len() as u16)
        );

        block_collector.push(part2);
        let received_block = block_collector.next_block();
        assert!(received_block.is_some());
        assert_eq!(received_block.unwrap(), raw_block);
    }

    #[test]
    fn receive_block_in_slices_first_smaller_than_header() {
        let mut block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };

        let block_bytes =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"TestBody")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let raw_block = RawDXBBlock::try_from_bytes(&block_bytes).unwrap();

        let part1 = &block_bytes[0..2]; // smaller than header
        let part2 = &block_bytes[2..];

        block_collector.push(part1);
        assert!(block_collector.next_block().is_none());

        assert_eq!(block_collector.current_partial_block.len(), part1.len());
        assert_eq!(block_collector.current_block_specified_length, None);

        block_collector.push(part2);
        let received_block = block_collector.next_block();
        assert!(received_block.is_some());
        assert_eq!(received_block.unwrap(), raw_block);
    }

    #[test]
    fn receive_invalid_block() {
        let mut block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };
        let invalid_block_bytes = vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF]; // Invalid magic number
        block_collector.push(&invalid_block_bytes);
        let received_block = block_collector.next_block();
        assert!(received_block.is_none());
        assert!(block_collector.current_partial_block.is_empty());
        assert!(block_collector.current_block_specified_length.is_none());

        let valid_block_bytes =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"TestBody")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let raw_block =
            RawDXBBlock::try_from_bytes(&valid_block_bytes).unwrap();

        block_collector.push(&valid_block_bytes);
        let received_block = block_collector.next_block();
        assert!(received_block.is_some());
        assert_eq!(received_block.unwrap(), raw_block);
    }

    #[test]
    fn next_block_returns_all_buffered_blocks() {
        let mut block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };

        let block_bytes_a =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"A")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let block_bytes_b =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"BB")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let raw_block_a = RawDXBBlock::try_from_bytes(&block_bytes_a).unwrap();
        let raw_block_b = RawDXBBlock::try_from_bytes(&block_bytes_b).unwrap();

        // block a + first 3 bytes of block b
        let mut slice = block_bytes_a.clone();
        slice.extend_from_slice(&block_bytes_b[..3]);
        block_collector.push(&slice);

        assert_eq!(block_collector.next_block(), Some(raw_block_a));
        // incomplete block b stays buffered
        assert_eq!(block_collector.next_block(), None);
        assert_eq!(block_collector.current_partial_block.len(), 3);

        block_collector.push(&block_bytes_b[3..]);
        assert_eq!(block_collector.next_block(), Some(raw_block_b));
        assert_eq!(block_collector.next_block(), None);
        assert!(block_collector.current_partial_block.is_empty());
    }

    #[tokio::test]
    async fn receive_multiple_blocks_in_one_slice() {
        let block_collector = BlockCollector {
            current_partial_block: Vec::new(),
            current_block_specified_length: None,
        };

        let block_bytes_a =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"A")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let block_bytes_b =
            DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
                .with_body(b"BB")
                .build_unencrypted()
                .build_addressed_block(Receivers::None, 0, false);
        let raw_block_a = RawDXBBlock::try_from_bytes(&block_bytes_a).unwrap();
        let raw_block_b = RawDXBBlock::try_from_bytes(&block_bytes_b).unwrap();

        // put both blocks in a single slice
        let mut combined = block_bytes_a.clone();
        combined.extend_from_slice(&block_bytes_b);

        let (mut bytes_sender, bytes_receiver) = create_unbounded_channel();
        let mut block_iterator =
            Box::pin(run_block_collector_task(block_collector, bytes_receiver));
        bytes_sender.start_send(combined).unwrap();
        drop(bytes_sender);

        let mut received_blocks = vec![];
        while let Some(block) =
            core::future::poll_fn(|cx| block_iterator.as_mut().poll_next(cx))
                .await
        {
            received_blocks.push(block);
        }
        assert_eq!(received_blocks, vec![raw_block_a, raw_block_b]);
    }
}
