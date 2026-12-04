pub mod own_endpoint_keys;

use crate::{
    collections::HashMap,
    global::dxb_block::keys::{
        OwnPrivateEncryptionKey, OwnPrivateSignatureKey, OwnPublicSignatureKey,
        PeerPublicSignatureKey,
    },
    network::com_hub::key_manager::own_endpoint_keys::OwnEndpointKeys,
    values::core_values::endpoint::Endpoint,
};
use core::cell::{Ref, RefCell};
use log::{error, info};

pub struct KeyManager {
    /// The endpoint's own keys
    own_keys: RefCell<OwnEndpointKeys>,
    /// A map of peer endpoints to their public keys, used for signature validation of incoming blocks.
    endpoint_keys: RefCell<HashMap<Endpoint, PeerPublicSignatureKey>>,
}

impl KeyManager {
    pub fn new(own_keys: OwnEndpointKeys) -> Self {
        KeyManager {
            own_keys: RefCell::new(own_keys),
            endpoint_keys: RefCell::new(HashMap::new()),
        }
    }

    /// Overwrites the endpoint's own keys with the provided `OwnEndpointKeys`.
    pub fn set_own_keys(&self, own_keys: OwnEndpointKeys) {
        *self.own_keys.borrow_mut() = own_keys;
    }

    pub fn own_keys(&self) -> Ref<'_, OwnEndpointKeys> {
        self.own_keys.borrow()
    }

    pub fn pri_sig_key(&self) -> Ref<'_, OwnPrivateSignatureKey> {
        Ref::map(self.own_keys(), |vault| &vault.pri_sig_key)
    }

    pub fn pub_sig_key(&self) -> Ref<'_, OwnPublicSignatureKey> {
        Ref::map(self.own_keys(), |vault| &vault.pub_sig_key)
    }

    pub fn endpoint_keys(
        &self,
    ) -> Ref<'_, HashMap<Endpoint, PeerPublicSignatureKey>> {
        self.endpoint_keys.borrow()
    }

    pub fn get_endpoint_pub_sig_key(
        &self,
        endpoint: &Endpoint,
    ) -> Option<PeerPublicSignatureKey> {
        self.endpoint_keys.borrow().get(endpoint).cloned()
    }

    /// Registers the public key of a peer endpoint in the peer vault for signature validation of incoming blocks.
    /// If the endpoint is already registered, returns an error.
    pub fn register_endpoint_key(
        &self,
        endpoint: Endpoint,
        pub_key: PeerPublicSignatureKey,
    ) -> Result<(), ()> {
        let mut peer_vault = self.endpoint_keys.borrow_mut();
        if peer_vault.contains_key(&endpoint) {
            // check if the existing key is the same as the new key, if not return error
            return if peer_vault.get(&endpoint) != Some(&pub_key) {
                error!(
                    "Received a different public key for endpoint: {}, existing key: {:?}, new key: {:?}",
                    endpoint,
                    peer_vault.get(&endpoint),
                    pub_key
                );
                Err(())
            } else {
                Ok(())
            };
        }
        info!("Registering public key for endpoint: {}", endpoint);
        let _ = peer_vault.insert(endpoint, pub_key);
        Ok(())
    }

    pub fn pri_enc_key(&self) -> Ref<'_, OwnPrivateEncryptionKey> {
        Ref::map(self.own_keys(), |vault| &vault.pri_enc_key)
    }
}
