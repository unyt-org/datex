use core::time::Duration;

#[derive(Debug)]
pub struct ComHubOptions {
    pub default_receive_timeout: Duration,
    /// Maximum number of received blocks that should be processed by the com hub at the same time.
    pub max_concurrent_incoming_blocks: usize,
}

impl Default for ComHubOptions {
    fn default() -> Self {
        ComHubOptions {
            default_receive_timeout: Duration::from_secs(5),
            max_concurrent_incoming_blocks: if cfg!(feature = "embassy_runtime")
            {
                4
            } else {
                64
            },
        }
    }
}
