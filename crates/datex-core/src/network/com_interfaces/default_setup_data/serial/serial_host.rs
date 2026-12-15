use crate::network::com_interfaces::com_interface::properties::{ComInterfaceProperties, ReconnectionConfig};
use crate::prelude::*;
use datex_macros_internal::Datex;
use serde::{Deserialize, Serialize};

#[derive(Datex, Clone, Serialize, Deserialize)]
#[datex(structural)]
pub struct SerialHostInterfaceSetupData {
    pub port_name: Option<String>,
    pub baud_rate: u32,
}

impl SerialHostInterfaceSetupData {
    pub fn get_default_properties() -> ComInterfaceProperties {
        ComInterfaceProperties {
            interface_type: "serial-host".to_string(),
            channel: "serial".to_string(),
            round_trip_time: 40,
            max_bandwidth: 100,
            ..ComInterfaceProperties::default()
        }
    }
    pub fn get_reconnection_config() -> ReconnectionConfig {
        ReconnectionConfig::reconnect()
    }
}
