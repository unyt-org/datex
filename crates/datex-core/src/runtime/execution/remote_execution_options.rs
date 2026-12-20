#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteExecutionOptions {
    pub is_end_of_context: bool,
    pub mark_as_debug: bool,
    /// If false, the block is sent without waiting for a response and the
    /// receiver does not send one.
    pub expects_response: bool,
}

impl RemoteExecutionOptions {
    pub fn new_with_end_of_context(is_end_of_context: bool) -> Self {
        RemoteExecutionOptions {
            is_end_of_context,
            mark_as_debug: false,
            expects_response: true,
        }
    }
}
