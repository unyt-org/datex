use crate::network::{
    com_hub::{
        ComHub, InterfacePriority,
        errors::{ComInterfaceCreateError, InterfaceAddError},
        managers::com_interface_manager::DynInterfaceImplementationFactoryFn,
    },
    com_interfaces::com_interface::{
        ComInterfaceUUID,
        factory::{ComInterfaceConfiguration, ComInterfaceSyncFactory},
    },
};
use log::info;

use crate::{
    network::{
        com_hub::managers::com_interface_manager::InterfaceInfo,
        com_interfaces::com_interface::{
            factory::ComInterfaceAsyncFactory,
            properties::{ComInterfaceProperties, ReconnectionConfig},
        },
    },
    prelude::*,
    values::value::Value,
};

/// Interface management methods
impl ComHub {
    /// Registers a new sync interface factory for the given interface type
    pub fn register_sync_interface_factory<T: ComInterfaceSyncFactory>(&self) {
        self.interfaces_manager
            .register_sync_interface_factory::<T>();
    }

    pub fn register_async_interface_factory<T: ComInterfaceAsyncFactory>(
        &self,
    ) {
        self.interfaces_manager
            .register_async_interface_factory::<T>();
    }

    pub fn register_dyn_interface_factory(
        &self,
        interface_type: String,
        factory: DynInterfaceImplementationFactoryFn,
        reconnection_config: ReconnectionConfig,
        get_default_properties: fn() -> ComInterfaceProperties,
    ) {
        self.interfaces_manager.register_dyn_interface_factory(
            interface_type,
            factory,
            reconnection_config,
            get_default_properties,
        );
    }

    /// Adds a new interface to the ComHub based on the provided configuration
    pub fn add_interface_from_configuration(
        self: Rc<Self>,
        interface_configuration: ComInterfaceConfiguration,
        priority: InterfacePriority,
    ) -> Result<Option<impl Future<Output = Result<(), ()>>>, InterfaceAddError>
    {
        let uuid = interface_configuration.uuid();
        let close_receiver = self.interfaces_manager.add_interface(
            uuid,
            interface_configuration.properties.clone(),
            priority,
            None,
        )?;
        let ready_signal = self.register_com_interface_handler(
            interface_configuration,
            priority,
            close_receiver,
        );
        Ok(ready_signal)
    }

    /// Creates a new interface of the given type with the provided setup data
    pub async fn create_interface(
        self: Rc<Self>,
        interface_type: &str,
        setup_data: Value,
        priority: InterfacePriority,
    ) -> Result<
        (
            ComInterfaceUUID,
            Option<impl Future<Output = Result<(), ()>>>,
        ),
        ComInterfaceCreateError,
    > {
        let (interface_configuration, close_receiver) = self
            .interfaces_manager
            .create_and_add_interface(interface_type, setup_data, priority)
            .await?;

        let uuid = interface_configuration.uuid();
        // add event handler task
        let ready_signal = self.register_com_interface_handler(
            interface_configuration,
            priority,
            close_receiver,
        );
        Ok((uuid, ready_signal))
    }

    /// Creates a new interface of the given type with the provided setup data
    /// If the interface does not support sync initialization, an error is returned
    pub async fn create_interface_sync(
        self: Rc<Self>,
        interface_type: &str,
        setup_data: Value,
        priority: InterfacePriority,
    ) -> Result<
        (
            ComInterfaceUUID,
            Option<impl Future<Output = Result<(), ()>>>,
        ),
        ComInterfaceCreateError,
    > {
        let (interface_configuration, close_receiver) =
            self.interfaces_manager.create_and_add_interface_sync(
                interface_type,
                setup_data,
                priority,
            )?;

        let uuid = interface_configuration.uuid();
        // add event handler task
        let ready_signal = self.register_com_interface_handler(
            interface_configuration,
            priority,
            close_receiver,
        );

        Ok((uuid, ready_signal))
    }

    pub async fn remove_interface(
        &self,
        interface_uuid: &ComInterfaceUUID,
    ) -> Result<InterfaceInfo, ()> {
        info!("Removing interface with UUID: {}", interface_uuid);

        if !self.interfaces_manager.has_interface(interface_uuid) {
            return Err(());
        }

        let interface_loop_active = self
            .interfaces_manager
            .is_interface_waiting_for_socket_connections(interface_uuid);

        let remove_future = if interface_loop_active {
            Some(
                self.interfaces_manager
                    .trigger_remove_interface(interface_uuid),
            )
        } else {
            None
        };

        let info = self.interfaces_manager.cleanup_interface(interface_uuid)?;

        // clean up all associated sockets first, to trigger socket close callbacks and interface cleanup if necessary
        self.socket_manager
            .remove_sockets_for_interface_uuid(interface_uuid)
            .await;

        // interface is still active, must be explicitly stopped
        // otherwise, the interface cleanup was called by the sockets after close
        if let Some(remove_future) = remove_future {
            let _ = remove_future.await;
        }

        Ok(info)
    }

    pub fn has_interface(&self, interface_uuid: &ComInterfaceUUID) -> bool {
        self.interfaces_manager.has_interface(interface_uuid)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        global::dxb_block::incoming_section::IncomingSection,
        network::com_hub::test_utils::run_with_coupled_com_hubs,
    };

    use crate::{
        channel::mpsc::create_unbounded_channel,
        network::{
            block_handler::{BlockHandler, create_incoming_sections_channel},
            com_hub::{
                ComHub, ComInterfaceReconnectRequest, InterfacePriority,
            },
            com_interfaces::com_interface::{
                ComInterfaceUUID,
                factory::{
                    ComInterfaceConfiguration, SendCallback, SendSuccess,
                    SocketConfiguration, SocketProperties,
                },
                properties::{ComInterfaceProperties, InterfaceDirection},
            },
        },
        prelude::*,
        task::sleep,
        values::core_values::endpoint::Endpoint,
    };

    use crate::{
        global::protocol_structures::routing_header::EndpointReceivers,
        network::com_hub::key_manager::own_endpoint_keys::OwnEndpointKeys,
    };
    use core::time::Duration;
    use futures_util::future::select;

    #[cfg(feature = "std")]
    fn get_metadata_sockets(
        com_hub_metadata: crate::network::com_hub::metadata::ComHubMetadata,
    ) -> Vec<(Option<Endpoint>, Option<i8>)> {
        com_hub_metadata
            .interfaces
            .into_iter()
            .flat_map(|e| {
                e.sockets
                    .into_iter()
                    .map(|s| (s.endpoint, s.properties.map(|p| p.distance)))
            })
            .collect::<Vec<_>>()
    }

    async fn generate_test_com_hub_configuration()
    -> (Rc<ComHub>, impl Future<Output = ()>, ComInterfaceUUID) {
        let configuration = ComInterfaceConfiguration::new_single_socket(
            ComInterfaceProperties::default(),
            SocketConfiguration::new_in_out(
                SocketProperties::new(InterfaceDirection::InOut, 1),
                async gen move {
                    // yield no data, just keep the socket open
                    loop {
                        sleep(Duration::from_secs(1)).await;
                        yield Ok(vec![]);
                    }
                },
                SendCallback::new_sync(|_block| Ok(SendSuccess::Sent)),
            ),
        );
        let interface_uuid = configuration.uuid();
        let properties = configuration.properties.clone();

        let (incoming_sections_sender, _incoming_sections_receiver) =
            create_incoming_sections_channel();
        let (reconnect_request_sender, _reconnect_request_receiver) =
            create_unbounded_channel::<ComInterfaceReconnectRequest>();
        let (com_hub, task_future) = ComHub::create(
            Endpoint::default(),
            OwnEndpointKeys::new().await,
            incoming_sections_sender,
            reconnect_request_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        // add interface
        com_hub
            .clone()
            .add_interface_from_configuration(
                configuration,
                InterfacePriority::default(),
            )
            .expect("failed to add interface");
        assert!(com_hub.has_interface(&interface_uuid));
        assert_eq!(
            com_hub
                .interfaces_manager
                .interfaces
                .borrow()
                .get(&interface_uuid)
                .unwrap()
                .properties,
            properties
        );

        (com_hub, task_future, interface_uuid)
    }

    #[tokio::test]
    async fn add_interface_from_configuration() {
        let _ = generate_test_com_hub_configuration().await;
    }

    #[tokio::test]
    async fn remove_interface_from_configuration_before_init() {
        let (com_hub, task_future, interface_uuid) =
            generate_test_com_hub_configuration().await;

        // remove interface before the com interface is fully initialized
        select(
            Box::pin(async {
                com_hub.remove_interface(&interface_uuid).await.unwrap();
            }),
            Box::pin(task_future),
        )
        .await;

        assert!(!com_hub.has_interface(&interface_uuid));
        assert!(
            !com_hub
                .socket_manager
                .are_sockets_registered_for_interface(&interface_uuid)
        );
    }

    #[tokio::test]
    async fn remove_interface_from_configuration_after_init() {
        let (com_hub, task_future, interface_uuid) =
            generate_test_com_hub_configuration().await;

        // remove interface after the com interface is fully initialized
        select(
            Box::pin(async {
                sleep(Duration::from_millis(20)).await;
                // socket should be registered for interface
                assert!(
                    com_hub
                        .socket_manager
                        .are_sockets_registered_for_interface(&interface_uuid)
                );
                com_hub.remove_interface(&interface_uuid).await.unwrap();
            }),
            Box::pin(task_future),
        )
        .await;

        assert!(!com_hub.has_interface(&interface_uuid));
        assert!(
            !com_hub
                .socket_manager
                .are_sockets_registered_for_interface(&interface_uuid)
        );
    }

    #[tokio::test]
    async fn remove_nonexistent_interface() {
        let (incoming_sections_sender, _incoming_sections_receiver) =
            create_incoming_sections_channel();
        let (reconnect_request_sender, _reconnect_request_receiver) =
            create_unbounded_channel::<ComInterfaceReconnectRequest>();
        let (com_hub, _task_future) = ComHub::create(
            Endpoint::default(),
            OwnEndpointKeys::new().await,
            incoming_sections_sender,
            reconnect_request_sender,
            BlockHandler::DEFAULT_HISTORY_CAPACITY,
        );

        let result = com_hub.remove_interface(&ComInterfaceUUID::new()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    #[cfg(feature = "std")]
    async fn connected_interfaces() {
        use crate::network::com_hub::test_utils::{
            TEST_ENDPOINT_A, TEST_ENDPOINT_B, get_coupled_com_hubs,
        };
        let (peer_a, peer_b, init_future) = get_coupled_com_hubs().await;

        // run task futures for 10ms to allow sockets to connect
        let _ = crate::task::timeout(Duration::from_millis(10), async {
            tokio::join!(peer_a.task_future, peer_b.task_future, init_future,)
        })
        .await;

        let sockets_a = get_metadata_sockets(peer_a.com_hub.get_metadata());
        let sockets_b = get_metadata_sockets(peer_b.com_hub.get_metadata());

        // check that each peer has exactly one socket, and that they are correctly connected to each other
        assert_eq!(sockets_a.len(), 1);
        assert_eq!(sockets_b.len(), 1);

        assert_eq!(sockets_a[0].0.clone().unwrap(), TEST_ENDPOINT_B.clone());
        assert_eq!(sockets_b[0].0.clone().unwrap(), TEST_ENDPOINT_A.clone());
    }

    #[tokio::test]
    async fn interfaces_send_block() {
        flexi_logger::init();
        run_with_coupled_com_hubs(|peer_a, mut peer_b| async move {
            // create block to send from A to B
            let block_a_to_b_body = b"test";
            let (block_a_to_b, _) = peer_a
                .com_hub
                .new_default_block_builder()
                .with_body(block_a_to_b_body)
                .build()
                .await;

            // send block from A to B
            peer_a
                .com_hub
                .send_own_block_async(
                    &block_a_to_b,
                    EndpointReceivers::new(vec![
                        peer_b.com_hub.endpoint().clone(),
                    ]),
                )
                .await
                .unwrap();

            // receive block on B
            let section =
                peer_b.incoming_sections_receiver.next().await.unwrap();
            match section {
                IncomingSection::SingleBlock((Some(block), _)) => {
                    assert_eq!(block.body(), block_a_to_b_body);
                }
                _ => panic!("Expected block section"),
            }
        })
        .await;
    }
}
