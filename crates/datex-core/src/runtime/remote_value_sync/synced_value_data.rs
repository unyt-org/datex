use crate::collections::HashMap;
use crate::prelude::*;

use crate::runtime::execution::context::RemoteExecutionContext;
use crate::shared_values::base_shared_value_container::observers::ObserverId;
use crate::shared_values::{PointerAddress, SharedContainer, Subscribers};
use crate::value_updates::update_data::Update;
use crate::values::core_values::endpoint::Endpoint;
use alloc::collections::VecDeque;
use core::assert_matches;

#[derive(Debug, Default)]
pub struct SyncedValueData {
    subscribers: HashMap<SharedContainer, Subscribers>,
    owner_observers: HashMap<SharedContainer, ObserverId>,
    /// Updates that still have to be sent, with their receivers
    pending_updates: HashMap<PointerAddress, VecDeque<(Vec<Endpoint>, Update)>>,
}

impl SyncedValueData {
    /// Returns true if there are no updates being sent for the pointer address
    /// yet
    pub fn push_pending_update(&mut self, address: PointerAddress, update: Update, endpoints: Vec<Endpoint>) -> bool {
        let is_first = !self.pending_updates.contains_key(&address);
        self.pending_updates
            .entry(address)
            .or_default()
            .push_back((endpoints, update));
        is_first
    }

    /// Returns the next pending updates
    pub fn take_pending_updates(&mut self, address: &PointerAddress) -> Option<(Vec<Endpoint>, Vec<Update>)> {
        let pending = self.pending_updates.get_mut(address)?;
        let Some((endpoints, update)) = pending.pop_front() else {
            self.pending_updates.remove(address);
            return None;
        };
        let mut updates = vec![update];
        while let Some((_, update)) = pending.pop_front_if(|(next, _)| *next == endpoints) {
            updates.push(update);
        }
        Some((endpoints, updates))
    }

    pub fn get_subscribers_mut(&mut self, shared: &SharedContainer) -> Option<&mut Subscribers> {
        self.subscribers.get_mut(shared)
    }
    pub fn get_subscribers(&self, shared: &SharedContainer) -> Option<&Subscribers> {
        self.subscribers.get(shared)
    }

    pub fn remote_execution_context(&self, container: &SharedContainer) -> Option<&RemoteExecutionContext> {
        self.subscribers
            .get(container)
            .map(|subscribers| subscribers.remote_execution_context())
    }

    pub fn remote_execution_context_mut(&mut self, container: &SharedContainer) -> Option<&mut RemoteExecutionContext> {
        self.subscribers
            .get_mut(container)
            .map(|subscribers| subscribers.remote_execution_context_mut())
    }

    /// Registers a shared container.
    /// # Safety
    /// The caller must ensure, that the shared container has a owned address
    pub unsafe fn set_subscribers(&mut self, shared: &SharedContainer, subscribers: Subscribers) -> &mut Subscribers {
        assert_matches!(
            shared.pointer_address(),
            PointerAddress::SelfOwned(_),
            "Shared container must have a self-owned address"
        );
        self.subscribers.insert(shared.clone(), subscribers);
        self.subscribers.get_mut(shared).unwrap()
    }

    pub fn get_owner_observer(&self, shared: &SharedContainer) -> Option<&ObserverId> {
        self.owner_observers.get(shared)
    }

    pub fn delete_owner_observer(&mut self, shared: &SharedContainer) {
        self.owner_observers.remove(shared);
    }

    pub fn set_owner_observer(&mut self, shared: SharedContainer, observer: ObserverId) {
        self.owner_observers.insert(shared, observer);
    }
}
