use core::fmt::Display;

use crate::network::com_hub::errors::ComInterfaceCreateError;
use crate::prelude::*;
use crate::runtime::RuntimeConfigInterface;
use crate::traits::datex_native_structural::DatexNativeStructural;
use datex_macros_internal::Datex;
use serde::{Deserialize, Serialize};
#[cfg(feature = "url")]
use url::Url;

#[derive(Debug)]
pub enum URLError {
    InvalidURL,
    InvalidScheme,
}
impl Display for URLError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            URLError::InvalidURL => core::write!(f, "URLError: Invalid URL"),
            URLError::InvalidScheme => {
                core::write!(f, "URLError: Invalid URL scheme")
            }
        }
    }
}

#[derive(Datex, Debug, Serialize, Deserialize, Clone)]
#[datex(structural)]
pub enum TLSMode {
    /// The TLS certificate is handled externally (e.g., by a reverse proxy or
    /// load balancer).
    HandledExternally,
    /// The server must handle TLS using the provided certificate.
    WithCertificate { private_key: Vec<u8>, certificate: Vec<u8> },
}

#[derive(Datex, Debug, Serialize, Deserialize, Clone)]
#[datex(structural)]
pub struct AcceptAddress {
    address: String,
    tls_mode: Option<TLSMode>,
}

/// Parses a WebSocket URL and returns a `Url` object.
/// If no protocol is specified, it defaults to `ws` or `wss` based on the
/// `secure` parameter.
#[cfg(feature = "url")]
pub fn parse_websocket_url(address: &str) -> Result<Url, URLError> {
    let mut url = Url::parse(address).map_err(|_| URLError::InvalidURL)?;
    match url.scheme() {
        "https" => url.set_scheme("wss").unwrap(),
        "http" => url.set_scheme("ws").unwrap(),
        "wss" | "ws" => (),
        _ => return Err(URLError::InvalidScheme),
    }
    Ok(url)
}

/// Validates a WebSocket URL without the `url` crate (e.g. on targets without
/// atomics). Only checks the scheme and that a host part is present.
pub fn validate_websocket_url(address: &str) -> Result<(), URLError> {
    #[cfg(feature = "url")]
    {
        parse_websocket_url(address).map(|_| ())
    }
    #[cfg(not(feature = "url"))]
    {
        let (scheme, rest) = address.split_once("://").ok_or(URLError::InvalidURL)?;
        match scheme {
            "https" | "http" | "wss" | "ws" => (),
            _ => return Err(URLError::InvalidScheme),
        }
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        if host.is_empty() {
            return Err(URLError::InvalidURL);
        }
        Ok(())
    }
}

#[cfg(feature = "url")]
pub fn parse_http_url(address: &str) -> Result<Url, URLError> {
    let url = Url::parse(address).map_err(|_| URLError::InvalidURL)?;
    match url.scheme() {
        "http" | "https" => Ok(url),
        _ => Err(URLError::InvalidScheme),
    }
}

/// Generates the setup data for client interfaces based on the server's accept
/// addresses.
pub fn get_clients_setup_data<T: DatexNativeStructural>(
    accept_addresses: Option<Vec<AcceptAddress>>,
    protocols: (String, String),
    interface_type: String,
    generate_client_interface: fn(String) -> T,
) -> Result<Option<Vec<RuntimeConfigInterface>>, ComInterfaceCreateError> {
    accept_addresses
        .map(|addrs| {
            addrs
                .into_iter()
                .map(|AcceptAddress { address, tls_mode }| {
                    let url = format!(
                        "{}://{}",
                        if tls_mode.is_some() {
                            protocols.1.clone()
                        } else {
                            protocols.0.clone()
                        },
                        address
                    );
                    // parse and validate URL
                    validate_websocket_url(&url).map_err(|_| {
                        ComInterfaceCreateError::invalid_setup_data(format!(
                            "Invalid URL for WebSocket connection: {url}"
                        ))
                    })?;
                    RuntimeConfigInterface::new(interface_type.as_str(), generate_client_interface(url)).map_err(|e| {
                        ComInterfaceCreateError::invalid_setup_data(format!(
                            "Failed to create connectable interface for WebSocket client: {e}"
                        ))
                    })
                })
                .collect::<_>()
        })
        .transpose()
}

/// Splits an address string into host and port components.
/// Expects the address to be in the format "host:port".
pub fn split_address_into_host_and_port(address: &str) -> Result<(String, u16), URLError> {
    // split at ":" to separate host and port
    let parts: Vec<&str> = address.rsplitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(URLError::InvalidURL);
    }

    let host = parts[1].to_string();
    let port = parts[0].parse::<u16>().map_err(|_| URLError::InvalidURL)?;

    Ok((host, port))
}

/// Components of a `ws://` / `wss://` URL, see [split_websocket_url].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketAddress {
    pub secure: bool,
    pub host: String,
    pub port: u16,
    /// path including query, always starts with `/`
    pub path: String,
}

impl WebSocketAddress {
    /// Value for the HTTP `Host` header (port only if non-default)
    pub fn host_header(&self) -> String {
        if self.port == if self.secure { 443 } else { 80 } {
            self.host.clone()
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

/// Splits a websocket URL (`ws://`, `wss://`, compatibility for `http://`, `https://`) into its components.
/// Credentials and IPv6 hosts are not supported.
pub fn split_websocket_url(address: &str) -> Result<WebSocketAddress, URLError> {
    let (scheme, rest) = address.split_once("://").ok_or(URLError::InvalidURL)?;
    let secure = match scheme.to_ascii_lowercase().as_str() {
        "ws" | "http" => false,
        "wss" | "https" => true,
        _ => return Err(URLError::InvalidScheme),
    };
    let rest = rest.split('#').next().unwrap_or_default();
    let (authority, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let (host, port) = if authority.contains(':') {
        split_address_into_host_and_port(authority)?
    } else {
        (authority.to_string(), if secure { 443 } else { 80 })
    };
    if host.is_empty() || host.contains(['@', '[']) {
        return Err(URLError::InvalidURL);
    }
    Ok(WebSocketAddress {
        secure,
        host,
        port,
        path: if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_websocket_urls() {
        let a = split_websocket_url("ws://192.168.178.178:8043").unwrap();
        assert_eq!(
            (a.secure, a.host.as_str(), a.port, a.path.as_str()),
            (false, "192.168.178.178", 8043, "/")
        );
        assert_eq!(a.host_header(), "192.168.178.178:8043");

        let a = split_websocket_url("wss://example.com/ws?x=1#frag").unwrap();
        assert_eq!(
            (a.secure, a.host.as_str(), a.port, a.path.as_str()),
            (true, "example.com", 443, "/ws?x=1")
        );
        assert_eq!(a.host_header(), "example.com");

        let a = split_websocket_url("https://example.com:8443?a").unwrap();
        assert_eq!((a.secure, a.port, a.path.as_str()), (true, 8443, "/?a"));
        assert_eq!(a.host_header(), "example.com:8443");

        assert!(split_websocket_url("tcp://x:1").is_err());
        assert!(split_websocket_url("ws://:80").is_err());
        assert!(split_websocket_url("ws://host:abc").is_err());
        assert!(split_websocket_url("ws://user@host").is_err());
        assert!(split_websocket_url("host:80").is_err());
    }
}
