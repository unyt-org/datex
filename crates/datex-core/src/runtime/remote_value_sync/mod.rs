pub mod synced_value_data;

use crate::core_compiler::core_compilation_context::CompileInput;
use crate::core_compiler::update_compiler::compile_updates;
use crate::prelude::*;
use crate::runtime::RuntimeInternal;
use crate::runtime::execution::context::{ExecutionMode, RemoteExecutionContext, RemoteExecutionTarget};
use crate::runtime::execution::remote_execution_options::RemoteExecutionOptions;
use crate::shared_values::base_shared_value_container::observers::{
    ObserveOptions, Observer, ObserverError, ObserverReceiver, TransceiverId,
};
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::{ReferenceMutability, SharedContainer, SharedContainerMutability, Subscribers};
use crate::task::sleep;
use crate::value_updates::update_data::Update;
use crate::values::core_values::endpoint::Endpoint;
use alloc::rc::Rc;
use core::fmt::Display;
use core::ops::Deref;
use core::time::Duration;
use log::warn;

/// Minimum time between two update blocks for the same shared container
const UPDATE_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Debug, PartialEq, Eq)]
pub enum SubscriberError {
    NotASelfOwnedContainer,
    Observer(ObserverError),
}

impl From<ObserverError> for SubscriberError {
    fn from(err: ObserverError) -> Self {
        SubscriberError::Observer(err)
    }
}

impl Display for SubscriberError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SubscriberError::NotASelfOwnedContainer => {
                write!(f, "The shared container is not self-owned.")
            }
            SubscriberError::Observer(err) => {
                write!(f, "Observer error: {}", err)
            }
        }
    }
}

impl RuntimeInternal {
    /// Sends local value updates back to the owner of a (remote) shared
    /// container. If the container is not mutable, this function does nothing.
    pub fn sync_value_with_owner(self: Rc<Self>, shared_container: &SharedContainer) -> Result<(), SubscriberError> {
        let is_mut_ref = match shared_container {
            SharedContainer::Referenced(r) => r.reference_mutability() == ReferenceMutability::Mutable,
            SharedContainer::Owned(_) => true,
        };

        if is_mut_ref && shared_container.container_mutability() == SharedContainerMutability::Mutable {
            // access as weak container so that the Rc can still be garbage
            // collected
            let weak_container = shared_container.derive_reference_with_max_mutability().downgrade();
            let self_clone = self.clone();

            let observer_id = shared_container.observe(Observer {
                transceiver_id: TransceiverId::Remote(shared_container.pointer_address().endpoint()),
                receiver: ObserverReceiver::new(move |update| {
                    if let Some(container) = weak_container.upgrade() {
                        let owner = container.pointer_address().endpoint();
                        self_clone.queue_update(SharedContainer::Referenced(container), update.clone(), vec![owner]);
                    }
                }),
                options: ObserveOptions::default(),
            })?;

            // store observer
            let mut synced_values = self.synced_value_data_mut();
            synced_values.set_owner_observer(shared_container.clone(), observer_id);
        }
        Ok(())
    }

    /// Subscribes an endpoint to a self-owned shared container with the
    /// specified access rights.
    ///
    /// # Safety
    /// The caller must ensure that the shared container is self-owned.
    pub unsafe fn subscribe_endpoint_to_owned_value(
        self: Rc<Self>,
        shared_container: &SharedContainer,
        endpoint: &Endpoint,
        access_rights: ReferenceMutability,
    ) -> Result<(), ObserverError> {
        let mut synced_values = self.synced_value_data_mut();
        let subscribers = if let Some(subscribers) = synced_values.get_subscribers_mut(shared_container) {
            subscribers
                .remote_execution_context_mut()
                .add_endpoint(endpoint.clone());
            // TODO: when new subscriber is added, send initial block for
            // context
            subscribers
        } else {
            let observer_id = if shared_container.base_shared_container().is_mutable() {
                let container = shared_container.clone();
                let self_clone = self.clone();
                Some(shared_container.observe(Observer {
                    transceiver_id: TransceiverId::Remote(Endpoint::ANY),
                    receiver: ObserverReceiver::new(move |data| {
                        self_clone.send_update_to_subscribers(&container, data)
                    }),
                    options: ObserveOptions::default(),
                })?)
            } else {
                None
            };

            let context =
                RemoteExecutionContext::new(vec![endpoint.clone()], ExecutionMode::Static, self.clone().into());

            unsafe { synced_values.set_subscribers(shared_container, Subscribers::new(observer_id, context)) }
        };
        subscribers.add_subscriber(endpoint, access_rights);

        Ok(())
    }

    /// Handles an update to a shared container by notifying all subscribed
    /// endpoints.
    fn send_update_to_subscribers(self: &Rc<Self>, container: &SharedContainer, update: &Update) {
        let subscriber = self.synced_value_data();
        let subscribers = subscriber.get_subscribers(container);

        if let Some(subscribers) = subscribers {
            // TODO: don't send full update to endpoints that already applied
            // it, but send update info with hash of the value
            let endpoints = subscribers
                .endpoints()
                .filter_map(|endpoint| {
                    let normalized_endpoint = endpoint.as_local_if_endpoint(self.endpoint());
                    // filter out endpoints that already have the update
                    if update
                        .source()
                        .is_applied_by(&TransceiverId::from(&normalized_endpoint))
                    {
                        None
                    } else {
                        Some(normalized_endpoint)
                    }
                })
                .collect::<Vec<_>>();

            if !endpoints.is_empty() {
                drop(subscriber);
                // TODO: no clone?
                self.queue_update(container.clone(), update.clone(), endpoints);
            } else {
                warn!(
                    "No endpoints to send update to for container: {:?}",
                    container.pointer_address()
                );
            }
        } else {
            warn!("No subscribers found for container: {:?}", container.pointer_address());
        }
    }

    /// Queues an update to be sent to the given endpoints.
    /// The first update is always sent immediatly,
    /// all updates that follow within [UPDATE_INTERVAL] are bundled into one
    /// block.
    fn queue_update(self: &Rc<Self>, container: SharedContainer, update: Update, endpoints: Vec<Endpoint>) {
        let is_first = self
            .synced_value_data_mut()
            .push_pending_update(container.pointer_address(), update, endpoints);
        if is_first {
            self.task_manager()
                .register_task(self.clone().send_pending_updates(container));
        }
    }

    /// Sends all pending updates of the container until none are left
    async fn send_pending_updates(self: Rc<Self>, container: SharedContainer) {
        let address = container.pointer_address();
        loop {
            let pending = self.synced_value_data_mut().take_pending_updates(&address);
            let Some((endpoints, updates)) = pending else { break };

            let dxb = {
                let updates = updates.iter().map(Update::data).collect::<Vec<_>>();
                let lookup = self.pointer_availability_lookup();
                let input = CompileInput::new(lookup.deref(), &endpoints);
                let mut cache = self.shared_references_cache_mut();
                compile_updates(&container, &updates, input, &mut cache)
            };

            let target = RemoteExecutionTarget::new(endpoints);
            let options = RemoteExecutionOptions {
                is_end_of_context: true,
                mark_as_debug: container.base_shared_container().is_debug(),
                expects_response: false,
            };
            if let Err(err) = self.clone().execute_remote(&target, dxb, options).await {
                // TODO: decide for which errors subscriber should be removed
                warn!("Failed to send updates: {err}");
            }
            sleep(UPDATE_INTERVAL).await;
        }
    }
}
