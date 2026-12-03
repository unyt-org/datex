use binrw::{
    BinRead, BinWrite,
    io::{Cursor, Seek, SeekFrom},
};
use serde::Serialize;
use datex_core::{
    global::{
        protocol_structures::{
            block_header::BlockHeader,
            encrypted_header::{self, EncryptedHeader},
            routing_header::RoutingHeader,
            serializable::Serializable,
        },
    },
    values::core_values::endpoint::{Endpoint, EndpointInstance, EndpointType},
};
use datex_core::global::{
    dxb_block::{
        dxb_builder::DXBBlockBuilder, dxb_parsed::ParsedDXBBlock,
        dxb_raw::RawDXBBlock,
    },
    protocol_structures::{block_header::BlockId, routing_header::Receivers},
};
use datex_core::global::protocol_structures::routing_header::{EndpointReceivers, EndpointWithWrappedSymmetricKey, WrappedSymmetricKey};

#[test]
pub fn parse_encrypted_header() {
    let endpoint = Endpoint {
        ty: EndpointType::Person,
        identifier: [1; 18],
        instance: EndpointInstance::Any,
    };
    let encrypted_header = EncryptedHeader {
        on_behalf_of: Some(endpoint.clone()),
        flags: encrypted_header::EncryptedFlags::new().with_has_on_behalf_of(true),
    };
    let mut writer = Cursor::new(Vec::new());
    encrypted_header.write(&mut writer).unwrap();

    let mut reader = writer;
    reader.seek(SeekFrom::Start(0)).unwrap();

    let header_result = EncryptedHeader::read(&mut reader).unwrap();
    assert!(header_result.flags.has_on_behalf_of());
    assert_eq!(header_result.clone().on_behalf_of.unwrap(), endpoint);
    assert_eq!(header_result.to_bytes(), encrypted_header.to_bytes());
}

#[test]
pub fn parse_block_header() {
    let block_header = BlockHeader::default();
    let mut writer = Cursor::new(Vec::new());
    block_header.write(&mut writer).unwrap();

    let mut reader = writer;
    reader.seek(SeekFrom::Start(0)).unwrap();

    let header_result = BlockHeader::read(&mut reader).unwrap();
    assert_eq!(header_result.to_bytes(), block_header.to_bytes());
}

#[test]
pub fn parse_routing_header() {
    let routing_header = RoutingHeader::default()
        .with_sender(Endpoint {
            ty: EndpointType::Person,
            identifier: [0; 18],
            instance: EndpointInstance::Any,
        })
        .to_owned();

    let mut writer = Cursor::new(Vec::new());
    routing_header.write(&mut writer).unwrap();

    let mut reader = writer;
    reader.seek(SeekFrom::Start(0)).unwrap();

    let header_result = RoutingHeader::read(&mut reader).unwrap();
    assert_eq!(header_result.to_bytes(), routing_header.to_bytes());
}



/// Builds the block and addresses it to the given receivers,
/// returning the final bytes as they would go over the wire.
async fn build_bytes(builder: DXBBlockBuilder<'_>, receivers: Receivers) -> Vec<u8> {
    let (block, _) = builder.build().await;
    block.build_addressed_block(receivers, 0)
}

/// Parses bytes back into a block, like a block arriving over the wire.
async fn parse_bytes(bytes: &[u8]) -> ParsedDXBBlock {
    RawDXBBlock::try_from_bytes(bytes)
        .unwrap()
        .to_parsed_block_unchecked()
        .await
}

fn block_id(block_number: u16) -> BlockId {
    BlockId {
        context_id: 0,
        section_index: 0,
        block_number,
    }
}

#[tokio::test]
pub async fn parse_dxb_block() {
    let sender = Endpoint::default();
    let bytes = build_bytes(
        DXBBlockBuilder::new(sender.clone(), block_id(0))
            .with_raw_body(&[1, 2, 3]),
        Receivers::None,
    )
        .await;

    let parsed = parse_bytes(&bytes).await;

    // round trip must keep the header values and the body
    assert_eq!(parsed.block_header.block_id, block_id(0));
    assert_eq!(parsed.routing_header.sender, sender);
    assert_eq!(parsed.body, vec![1, 2, 3]);
}

#[cfg(feature = "std")]
async fn create_dxb_block_artifacts(
    builder: DXBBlockBuilder<'_>,
    receivers: Receivers,
    name: &str,
) {
    use serde_json::ser::PrettyFormatter;
    use std::{fs, path::Path};

    let dir_path = Path::new("tests").join("structs").join(name);
    fs::create_dir_all(&dir_path).unwrap();
    let bin_path = dir_path.join("block.bin");
    let json_path = dir_path.join("block.json");

    // the addressed bytes already have all lengths/offsets filled in,
    // so no recalculate_struct step is needed anymore
    let bytes = build_bytes(builder, receivers).await;
    fs::write(&bin_path, &bytes).unwrap();

    // the JSON is written from the parsed block, so it shows exactly what is in block.bin
    let parsed = parse_bytes(&bytes).await;

    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(
        &mut buf,
        PrettyFormatter::with_indent(b"    "),
    );
    parsed.serialize(&mut ser).unwrap();

    let output = String::from_utf8(buf).unwrap();
    fs::write(&json_path, format!("{}\n", output)).unwrap();
}

#[tokio::test]
#[cfg(feature = "std")]
#[ignore = "Only run to create artifacts"]
pub async fn dxb_blocks() {
    use core::str::FromStr;
    use datex_core::{
        global::protocol_structures::{
            block_header::BlockType, routing_header::EncryptionType,
        },
        shared_values::PointerAddress,
    };

    let sender = Endpoint::from_str("@sender").unwrap();

    {
        const NAME: &str = "simple";
        let builder = DXBBlockBuilder::new(Endpoint::default(), block_id(0))
            .with_encryption();
        create_dxb_block_artifacts(builder, Receivers::None, NAME).await;
    }

    {
        const NAME: &str = "receivers";
        let builder = DXBBlockBuilder::new(Endpoint::default(), block_id(42))
            .with_block_type(BlockType::Hello)
            .with_has_only_data(true);
        let receivers = vec![
            Endpoint::from_str("@jonas").unwrap(),
            Endpoint::from_str("@ben").unwrap(),
        ]
            .into();
        create_dxb_block_artifacts(builder, receivers, NAME).await;
    }

    {
        const NAME: &str = "receivers_with_keys";
        let builder = DXBBlockBuilder::new(Endpoint::default(), block_id(43))
            .with_block_type(BlockType::TraceBack)
            .with_has_only_data(true);
        let receivers = EndpointReceivers::EndpointsWithKeys(vec![
            EndpointWithWrappedSymmetricKey::new(
                Endpoint::from_str("@jonas").unwrap(),
                WrappedSymmetricKey {
                    wrapped_key: [1u8; 40],
                    eph_pub_key: [1u8; 32],
                },
            ),
            EndpointWithWrappedSymmetricKey::new(
                Endpoint::from_str("@ben").unwrap(),
                WrappedSymmetricKey {
                    wrapped_key: [2u8; 40],
                    eph_pub_key: [2u8; 32],
                },
            ),
        ])
            .into();
        create_dxb_block_artifacts(builder, receivers, NAME).await;
    }

    {
        const NAME: &str = "single_receiver_request";
        let builder = DXBBlockBuilder::new(sender.clone(), block_id(44))
            .with_block_type(BlockType::Request)
            .with_has_only_data(true);
        let receivers = vec![Endpoint::from_str("@jonas").unwrap()].into();
        create_dxb_block_artifacts(builder, receivers, NAME).await;
    }

    {
        const NAME: &str = "no_receivers";
        let builder = DXBBlockBuilder::new(sender.clone(), block_id(45))
            .with_block_type(BlockType::Hello)
            .with_has_only_data(true);
        create_dxb_block_artifacts(builder, Receivers::None, NAME).await;
    }

    {
        const NAME: &str = "with_payload";
        let builder = DXBBlockBuilder::new(sender.clone(), block_id(46))
            .with_block_type(BlockType::Response)
            .with_has_only_data(true)
            .with_raw_body(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let receivers = vec![Endpoint::from_str("@jonas").unwrap()].into();
        create_dxb_block_artifacts(builder, receivers, NAME).await;
    }

    {
        const NAME: &str = "receiver_pointer_id";
        let builder = DXBBlockBuilder::new(sender.clone(), block_id(47))
            .with_block_type(BlockType::Request)
            .with_has_only_data(true);
        let endpoint =
            hex::encode(Endpoint::from_str("@jonas").unwrap().to_slice());
        let receivers =
            match PointerAddress::try_from(format!("${}FFFFFFFFFF", endpoint))
                .unwrap()
            {
                PointerAddress::Remote(remote) => remote.into(),
                _ => unreachable!(),
            };
        create_dxb_block_artifacts(builder, receivers, NAME).await;
    }
}
