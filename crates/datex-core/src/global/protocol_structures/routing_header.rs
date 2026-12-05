use super::serializable::Serializable;
use crate::values::core_values::endpoint::Endpoint;

use crate::{
    global::dxb_block::keys::{
        PeerPublicEncryptionKey, SymmetricEncryptionKey,
    },
    prelude::*,
    shared_values::RemotePointerAddress,
};
use binrw::{BinRead, BinWrite};
use core::fmt::Display;
use futures_util::future::join_all;
use itertools::Itertools;
use modular_bitfield::prelude::*;
use serde::{Deserialize, Serialize};

// 2 bit
#[derive(
    serde::Serialize, serde::Deserialize, Debug, PartialEq, Clone, Specifier,
)]
#[bits = 1]
pub enum SignatureType {
    None = 0b0,
    Signed = 0b1,
}

#[allow(clippy::derivable_impls)]
impl Default for SignatureType {
    fn default() -> Self {
        SignatureType::Signed
    }
}

// 1 bit
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Debug,
    PartialEq,
    Clone,
    Default,
    Specifier,
)]
pub enum EncryptionType {
    #[default]
    None = 0b0,
    Encrypted = 0b1,
}

// 1 bit + 1 bit + 2 bit + 1 bit + 1 bit + 1 bit = 1 byte
#[bitfield]
#[derive(BinWrite, BinRead, Clone, Copy, Debug, PartialEq, Eq)]
#[bw(map = |&x| Self::into_bytes(x))]
#[br(map = Self::from_bytes)]
pub struct RoutingHeaderFlags {
    pub signature_type: SignatureType,   // 1 bit
    pub encryption_type: EncryptionType, // 1 bit
    pub receiver_type: ReceiverType,     // 2 bit
    pub is_bounce_back: bool,            // 1 bit
    pub has_checksum: bool,              // 1 bit

    #[allow(unused)]
    unused_1: bool,
    #[allow(unused)]
    unused_2: bool,
}

impl Default for RoutingHeaderFlags {
    fn default() -> Self {
        RoutingHeaderFlags::new()
            .with_signature_type(SignatureType::default())
            .with_encryption_type(EncryptionType::default())
            .with_receiver_type(ReceiverType::default())
            .with_is_bounce_back(false)
            .with_has_checksum(false)
    }
}

mod flags_serde {
    use super::*;
    use crate::global::protocol_structures::routing_header::RoutingHeaderFlags;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    #[derive(Serialize, Deserialize)]
    struct FlagsHelper {
        signature_type: SignatureType,
        encryption_type: EncryptionType,
        receiver_type: ReceiverType,
        is_bounce_back: bool,
        has_checksum: bool,
    }

    impl Serialize for RoutingHeaderFlags {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let helper = FlagsHelper {
                signature_type: self.signature_type(),
                encryption_type: self.encryption_type(),
                receiver_type: self.receiver_type(),
                is_bounce_back: self.is_bounce_back(),
                has_checksum: self.has_checksum(),
            };
            helper.serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for RoutingHeaderFlags {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let helper = FlagsHelper::deserialize(deserializer)?;
            Ok(RoutingHeaderFlags::new()
                .with_signature_type(helper.signature_type)
                .with_encryption_type(helper.encryption_type)
                .with_receiver_type(helper.receiver_type)
                .with_is_bounce_back(helper.is_bounce_back)
                .with_has_checksum(helper.has_checksum))
        }
    }
}

// 2 bit
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Debug,
    PartialEq,
    Clone,
    Default,
    Specifier,
)]
#[bits = 2]
pub enum ReceiverType {
    #[default]
    None = 0b00,
    Pointer = 0b01,
    Receivers = 0b10,
    ReceiversWithKeys = 0b11,
}

// <count>: 1 byte + (21 byte * count)
// min: 2 bytes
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
pub struct ReceiverEndpoints {
    #[serde(rename = "number_of_receivers")]
    pub count: u8,
    #[br(count = count)]
    #[serde(rename = "receivers")]
    pub endpoints: Vec<Endpoint>,
}

impl ReceiverEndpoints {
    pub fn new(endpoints: Vec<Endpoint>) -> Self {
        let count = endpoints.len() as u8;
        ReceiverEndpoints { count, endpoints }
    }
}

// <count>: 1 byte + (21 byte * count) + (512 byte * count)
// min: 2 bytes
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
pub struct ReceiverEndpointsWithKeys {
    #[serde(rename = "number_of_receivers")]
    count: u8,
    #[br(count = count)]
    #[serde(rename = "receivers_with_keys")]
    pub endpoints_with_keys: Vec<EndpointWithWrappedSymmetricKey>,
}

#[derive(Debug, Clone, BinWrite, BinRead, PartialEq, Eq)]
pub struct WrappedSymmetricKey {
    pub wrapped_key: [u8; 40],
    pub eph_pub_key: [u8; 32],
}

impl Serialize for WrappedSymmetricKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_bytes(
            vec![&self.wrapped_key[..], &self.eph_pub_key[..]]
                .concat()
                .as_slice(),
        )
    }
}
impl<'de> Deserialize<'de> for WrappedSymmetricKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let bytes: &[u8] = serde::Deserialize::deserialize(deserializer)?;
        if bytes.len() != 72 {
            return Err(serde::de::Error::custom(format!(
                "Expected 72 bytes for WrappedSymmetricKey, got {}",
                bytes.len()
            )));
        }
        let mut wrapped_key = [0u8; 40];
        let mut eph_pub_key = [0u8; 32];
        wrapped_key.copy_from_slice(&bytes[0..40]);
        eph_pub_key.copy_from_slice(&bytes[40..72]);
        Ok(WrappedSymmetricKey {
            wrapped_key,
            eph_pub_key,
        })
    }
}

impl Default for WrappedSymmetricKey {
    fn default() -> Self {
        WrappedSymmetricKey {
            wrapped_key: [0u8; 40],
            eph_pub_key: [0u8; 32],
        }
    }
}

impl ReceiverEndpointsWithKeys {
    pub fn new(
        endpoints_with_keys: Vec<EndpointWithWrappedSymmetricKey>,
    ) -> Self {
        let count = endpoints_with_keys.len() as u8;
        ReceiverEndpointsWithKeys {
            count,
            endpoints_with_keys,
        }
    }
}

// min: 11 byte + 2 byte + 21 byte + 1 byte = 35 bytes
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Debug,
    Clone,
    BinWrite,
    BinRead,
    PartialEq,
    Eq,
)]
#[brw(little, magic = b"\x01\x64")]
pub struct RoutingHeader {
    pub version: u8,
    pub block_size: u16,
    pub flags: RoutingHeaderFlags,

    #[brw(if(flags.has_checksum()))]
    checksum: Option<u32>,

    pub distance: i8,
    pub ttl: u8,

    pub sender: Endpoint,

    // TODO #115: add custom match receiver queries
    #[brw(if(flags.receiver_type() == ReceiverType::Pointer))]
    receivers_pointer_id: Option<RemotePointerAddress>,
    #[brw(if(flags.receiver_type() == ReceiverType::Receivers))]
    #[serde(flatten)]
    receivers_endpoints: Option<ReceiverEndpoints>,
    #[brw(if(flags.receiver_type() == ReceiverType::ReceiversWithKeys))]
    #[serde(flatten)]
    receivers_endpoints_with_keys: Option<ReceiverEndpointsWithKeys>,
}

impl Serializable for RoutingHeader {}

impl RoutingHeader {
    pub fn unsigned() -> Self {
        RoutingHeader {
            flags: RoutingHeaderFlags::new()
                .with_signature_type(SignatureType::None),
            ..RoutingHeader::default()
        }
    }
}

impl Default for RoutingHeader {
    fn default() -> Self {
        RoutingHeader {
            version: 1,
            distance: 0,
            ttl: 42,
            flags: RoutingHeaderFlags::default(),
            checksum: None,
            block_size: 0,
            sender: Endpoint::default(),
            receivers_pointer_id: None,
            receivers_endpoints: None,
            receivers_endpoints_with_keys: None,
        }
    }
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    BinWrite,
    BinRead,
)]
pub struct EndpointWithWrappedSymmetricKey {
    pub(crate) endpoint: Endpoint,
    pub(crate) key: WrappedSymmetricKey,
}

impl EndpointWithWrappedSymmetricKey {
    pub fn new(endpoint: Endpoint, wrapped_key: WrappedSymmetricKey) -> Self {
        EndpointWithWrappedSymmetricKey {
            endpoint,
            key: wrapped_key,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndpointReceivers {
    Endpoints(Vec<Endpoint>),
    EndpointsWithKeys(Vec<EndpointWithWrappedSymmetricKey>),
}

impl Default for EndpointReceivers {
    fn default() -> Self {
        Self::none()
    }
}

impl EndpointReceivers {
    pub fn none() -> Self {
        EndpointReceivers::Endpoints(vec![])
    }

    pub fn len(&self) -> usize {
        match self {
            EndpointReceivers::Endpoints(endpoints) => endpoints.len(),
            EndpointReceivers::EndpointsWithKeys(endpoints_with_keys) => {
                endpoints_with_keys.len()
            }
        }
    }

    pub fn contains_endpoint(&self, endpoint: &Endpoint) -> bool {
        match self {
            EndpointReceivers::Endpoints(endpoints) => {
                endpoints.contains(endpoint)
            }
            EndpointReceivers::EndpointsWithKeys(endpoints_with_keys) => {
                endpoints_with_keys.iter().any(|e| &e.endpoint == endpoint)
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            EndpointReceivers::Endpoints(endpoints) => endpoints.is_empty(),
            EndpointReceivers::EndpointsWithKeys(endpoints_with_keys) => {
                endpoints_with_keys.is_empty()
            }
        }
    }

    pub fn endpoints(&self) -> Vec<Endpoint> {
        match self {
            EndpointReceivers::Endpoints(endpoints) => endpoints.clone(),
            EndpointReceivers::EndpointsWithKeys(endpoints_with_keys) => {
                endpoints_with_keys
                    .iter()
                    .map(|ep_with_key| ep_with_key.endpoint.clone())
                    .collect()
            }
        }
    }

    pub fn iter(&self) -> EndpointReceiversIterator<'_> {
        match self {
            EndpointReceivers::Endpoints(endpoints) => {
                EndpointReceiversIterator::Endpoints(endpoints.iter())
            }
            EndpointReceivers::EndpointsWithKeys(endpoints_with_keys) => {
                EndpointReceiversIterator::EndpointsWithKeys(
                    endpoints_with_keys.iter(),
                )
            }
        }
    }

    pub fn new_single(endpoint: Endpoint) -> Self {
        EndpointReceivers::Endpoints(vec![endpoint])
    }

    pub fn new(endpoints: Vec<Endpoint>) -> Self {
        EndpointReceivers::Endpoints(endpoints)
    }

    /// Creates a new Receivers instance with derived symmetric keys for each endpoint.
    pub async fn new_with_derived_keys(
        endpoints: &[(Endpoint, PeerPublicEncryptionKey)],
        symmetric_key: SymmetricEncryptionKey,
    ) -> Self {
        let key = &symmetric_key;
        let wrapped =
            join_all(endpoints.iter().map(|(ep, peer_pub_key)| async move {
                let wrapped_key =
                    key.derive_wrapped_symmetric_key(peer_pub_key).await;
                EndpointWithWrappedSymmetricKey {
                    endpoint: ep.clone(),
                    key: wrapped_key,
                }
            }))
            .await;

        Self::EndpointsWithKeys(wrapped)
    }

    pub fn extend(&mut self, other: EndpointReceivers) {
        match (self, other) {
            (
                EndpointReceivers::Endpoints(endpoints),
                EndpointReceivers::Endpoints(other_endpoints),
            ) => {
                endpoints.extend(other_endpoints);
            }
            (
                EndpointReceivers::EndpointsWithKeys(endpoints_with_keys),
                EndpointReceivers::EndpointsWithKeys(other_endpoints_with_keys),
            ) => {
                endpoints_with_keys.extend(other_endpoints_with_keys);
            }
            _ => panic!("Cannot extend EndpointReceivers of different types"),
        }
    }

    pub fn flatten(
        receivers: impl IntoIterator<Item = EndpointReceivers>,
    ) -> Self {
        let mut iterator = receivers.into_iter();
        let first_item = iterator.next();

        match first_item {
            None => EndpointReceivers::none(),
            Some(mut first_item) => {
                for r in iterator {
                    first_item.extend(r);
                }
                first_item
            }
        }
    }
}

/// Implement FromIterator for EndpointReceivers to allow collecting from an iterator of Endpoint
/// Panics if the iterator contains a mix of Endpoint and EndpointWithWrappedSymmetricKey
impl FromIterator<(Endpoint, Option<WrappedSymmetricKey>)>
    for EndpointReceivers
{
    fn from_iter<I>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (Endpoint, Option<WrappedSymmetricKey>)>,
    {
        let mut iter = pairs.into_iter();
        let Some((first_ep, first_key)) = iter.next() else {
            return Self::none();
        };
        let cap = iter.size_hint().0 + 1;

        match first_key {
            None => {
                let mut eps = Vec::with_capacity(cap);
                eps.push(first_ep);
                eps.extend(iter.map(|(ep, key)| {
                    assert!(key.is_none(), "mixed keyed and unkeyed endpoints");
                    ep
                }));
                Self::Endpoints(eps)
            }
            Some(first_key) => {
                let mut v = Vec::with_capacity(cap);
                v.push(EndpointWithWrappedSymmetricKey {
                    endpoint: first_ep,
                    key: first_key,
                });
                v.extend(iter.map(|(endpoint, key)| {
                    EndpointWithWrappedSymmetricKey {
                        endpoint,
                        key: key.expect("mixed keyed and unkeyed endpoints"),
                    }
                }));
                Self::EndpointsWithKeys(v)
            }
        }
    }
}

pub enum EndpointReceiversIterator<'a> {
    Endpoints(core::slice::Iter<'a, Endpoint>),
    EndpointsWithKeys(core::slice::Iter<'a, EndpointWithWrappedSymmetricKey>),
}
impl<'a> Iterator for EndpointReceiversIterator<'a> {
    type Item = (&'a Endpoint, Option<&'a WrappedSymmetricKey>);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            EndpointReceiversIterator::Endpoints(iter) => {
                iter.next().map(|ep| (ep, None))
            }
            EndpointReceiversIterator::EndpointsWithKeys(iter) => {
                iter.next().map(|ep_with_key| {
                    (&ep_with_key.endpoint, Some(&ep_with_key.key))
                })
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Receivers {
    None,
    // TODO #431 rename to PointerAddress
    PointerId(RemotePointerAddress),
    EndpointReceivers(EndpointReceivers),
}

impl From<EndpointReceivers> for Receivers {
    fn from(endpoint_receivers: EndpointReceivers) -> Self {
        Receivers::EndpointReceivers(endpoint_receivers)
    }
}

impl Display for Receivers {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self {
            Receivers::None => core::write!(f, "No receivers"),
            Receivers::PointerId(pid) => {
                core::write!(f, "Pointer ID: {:?}", pid)
            }
            Receivers::EndpointReceivers(endpoint_receivers) => {
                core::write!(
                    f,
                    "{}",
                    endpoint_receivers
                        .iter()
                        .map(|(ep, _)| ep.to_string())
                        .join(", ")
                )
            }
        }
    }
}

impl Receivers {
    pub fn endpoints(&self) -> Vec<Endpoint> {
        match self {
            Receivers::EndpointReceivers(endpoint_receivers) => {
                endpoint_receivers.endpoints()
            }
            _ => Vec::new(),
        }
    }

    /// Converts the Receivers enum into an EndpointReceivers enum.
    /// If the Receivers is not of type EndpointReceivers, it returns an empty EndpointReceivers.
    pub fn into_endpoint_receivers(self) -> EndpointReceivers {
        match self {
            Receivers::EndpointReceivers(endpoint_receivers) => {
                endpoint_receivers
            }
            _ => EndpointReceivers::none(),
        }
    }

    /// Returns true if this is a fixed number of receivers
    /// without wildcard instances, and no @@any receiver.
    pub fn has_exact_receiver_count(&self) -> bool {
        !self
            .endpoints()
            .iter()
            .any(|e| e.instance_is_broadcast() || e.is_any())
    }
}

impl<T> From<T> for Receivers
where
    T: Into<RemotePointerAddress>,
{
    fn from(pid: T) -> Self {
        Receivers::PointerId(pid.into())
    }
}
impl From<Vec<Endpoint>> for Receivers {
    fn from(endpoints: Vec<Endpoint>) -> Self {
        Receivers::from(endpoints.as_slice())
    }
}
impl From<&Vec<Endpoint>> for Receivers {
    fn from(endpoints: &Vec<Endpoint>) -> Self {
        Receivers::from(endpoints.as_slice())
    }
}
impl From<&[Endpoint]> for Receivers {
    fn from(endpoints: &[Endpoint]) -> Self {
        if endpoints.is_empty() {
            Receivers::None
        } else {
            Receivers::EndpointReceivers(EndpointReceivers::Endpoints(
                endpoints.to_vec(),
            ))
        }
    }
}
impl<T> From<Vec<(Endpoint, T)>> for Receivers
where
    T: Into<WrappedSymmetricKey>,
{
    fn from(endpoints_with_keys: Vec<(Endpoint, T)>) -> Self {
        if endpoints_with_keys.is_empty() {
            Receivers::None
        } else {
            Receivers::EndpointReceivers(EndpointReceivers::EndpointsWithKeys(
                endpoints_with_keys
                    .into_iter()
                    .map(|(ep, key)| EndpointWithWrappedSymmetricKey {
                        endpoint: ep,
                        key: key.into(),
                    })
                    .collect(),
            ))
        }
    }
}

impl RoutingHeader {
    pub fn with_sender(self, sender: Endpoint) -> Self {
        Self { sender, ..self }
    }
    pub fn with_receivers(mut self, receivers: Receivers) -> Self {
        self.set_receivers(receivers);
        self
    }
    pub fn with_ttl(self, ttl: u8) -> Self {
        Self { ttl, ..self }
    }
}

impl RoutingHeader {
    pub fn new(
        ttl: u8,
        flags: RoutingHeaderFlags,
        distance: i8,
        sender: Endpoint,
        receivers: Receivers,
    ) -> Self {
        let mut routing_header = RoutingHeader {
            sender,
            ttl,
            flags,
            distance,
            ..RoutingHeader::default()
        };
        routing_header.set_receivers(receivers);
        routing_header
    }

    pub fn set_size(&mut self, size: u16) {
        self.block_size = size;
    }

    pub fn set_receivers(&mut self, receivers: Receivers) {
        self.receivers_endpoints = None;
        self.receivers_pointer_id = None;
        self.receivers_endpoints_with_keys = None;
        self.flags.set_receiver_type(ReceiverType::None);

        match receivers {
            Receivers::PointerId(pid) => {
                self.receivers_pointer_id = Some(pid);
                self.flags.set_receiver_type(ReceiverType::Pointer);
            }
            Receivers::EndpointReceivers(EndpointReceivers::Endpoints(
                endpoints,
            )) => {
                if !endpoints.is_empty() {
                    self.receivers_endpoints =
                        Some(ReceiverEndpoints::new(endpoints));
                    self.flags.set_receiver_type(ReceiverType::Receivers);
                }
            }
            Receivers::EndpointReceivers(
                EndpointReceivers::EndpointsWithKeys(endpoints_with_keys),
            ) => {
                if !endpoints_with_keys.is_empty() {
                    self.receivers_endpoints_with_keys = Some(
                        ReceiverEndpointsWithKeys::new(endpoints_with_keys),
                    );
                    self.flags
                        .set_receiver_type(ReceiverType::ReceiversWithKeys);
                }
            }
            Receivers::None => {}
        }
    }

    /// Get the receivers from the routing header
    pub fn receivers(&self) -> Receivers {
        if let Some(pid) = &self.receivers_pointer_id {
            Receivers::PointerId(pid.clone())
        } else if let Some(endpoints) = &self.receivers_endpoints
            && endpoints.count > 0
        {
            Receivers::EndpointReceivers(EndpointReceivers::Endpoints(
                endpoints.endpoints.clone(),
            ))
        } else if let Some(endpoints_with_keys) =
            &self.receivers_endpoints_with_keys
            && endpoints_with_keys.count > 0
        {
            Receivers::EndpointReceivers(EndpointReceivers::EndpointsWithKeys(
                endpoints_with_keys.endpoints_with_keys.clone(),
            ))
        } else {
            Receivers::None
        }
    }

    /// Get a list of all receiver endpoints from the routing header.
    pub fn receiver_endpoints(&self) -> Vec<Endpoint> {
        match self.receivers() {
            Receivers::EndpointReceivers(EndpointReceivers::Endpoints(
                endpoints,
            )) => endpoints,
            Receivers::EndpointReceivers(
                EndpointReceivers::EndpointsWithKeys(endpoints_with_keys),
            ) => endpoints_with_keys
                .into_iter()
                .map(|endpoint_with_key| endpoint_with_key.endpoint)
                .collect(),
            Receivers::PointerId(_) => unimplemented!(),
            _ => Vec::new(),
        }
    }

    pub fn get_receiver_key(
        &self,
        endpoint: &Endpoint,
    ) -> Option<WrappedSymmetricKey> {
        if let Some(endpoints_with_keys) = &self.receivers_endpoints_with_keys {
            for EndpointWithWrappedSymmetricKey { endpoint: ep, key } in
                &endpoints_with_keys.endpoints_with_keys
            {
                if ep == endpoint {
                    return Some(key.clone());
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use core::str::FromStr;

    use super::*;
    #[test]
    fn single_receiver() {
        let routing_header = RoutingHeader::default()
            .with_sender(Endpoint::from_str("@jonas").unwrap())
            .with_ttl(64)
            .with_receivers(Receivers::EndpointReceivers(
                EndpointReceivers::Endpoints(vec![
                    Endpoint::from_str("@alice").unwrap(),
                ]),
            ))
            .to_owned();
        assert_eq!(
            routing_header.sender,
            Endpoint::from_str("@jonas").unwrap()
        );
        assert_eq!(routing_header.ttl, 64);
        assert_eq!(
            routing_header.receivers(),
            Receivers::EndpointReceivers(EndpointReceivers::Endpoints(vec![
                Endpoint::from_str("@alice").unwrap()
            ]))
        );
        assert_eq!(
            routing_header.flags.receiver_type(),
            ReceiverType::Receivers
        );
    }

    #[test]
    fn multiple_receivers() {
        let routing_header = RoutingHeader::default()
            .with_receivers(Receivers::EndpointReceivers(
                EndpointReceivers::Endpoints(vec![
                    Endpoint::from_str("@alice").unwrap(),
                    Endpoint::from_str("@bob").unwrap(),
                ]),
            ))
            .to_owned();
        assert_eq!(
            routing_header.receivers(),
            Receivers::EndpointReceivers(EndpointReceivers::Endpoints(vec![
                Endpoint::from_str("@alice").unwrap(),
                Endpoint::from_str("@bob").unwrap(),
            ]))
        );
        assert_eq!(
            routing_header.flags.receiver_type(),
            ReceiverType::Receivers
        );
    }

    #[test]
    fn no_receivers() {
        let routing_header = RoutingHeader::default()
            .with_receivers(Receivers::None)
            .to_owned();
        assert_eq!(routing_header.receivers(), Receivers::None);

        let routing_header = RoutingHeader::default()
            .with_receivers(Receivers::EndpointReceivers(
                EndpointReceivers::Endpoints(vec![]),
            ))
            .to_owned();
        assert_eq!(routing_header.receivers(), Receivers::None);
        assert_eq!(routing_header.flags.receiver_type(), ReceiverType::None);
    }
}
