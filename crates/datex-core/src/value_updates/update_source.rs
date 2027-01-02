use crate::shared_values::base_shared_value_container::observers::TransceiverId;
use crate::values::core_values::endpoint::Endpoint;

/// Describes where an [Update] comes from.
///
/// [UpdateSource::author] and [UpdateSource::applied_by] are e.g. different
/// when an endpoint runs a script on another endpoint: The caller is the
/// author, but all updates made by script are not yet applied to the caller
/// value references.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UpdateSource {
    /// Who caused the update (used for permission)
    author: Endpoint,
    /// Who already has the update (used to not send an update back to where it
    /// came from)
    applied_by: Option<TransceiverId>,
}

impl UpdateSource {
    /// An update that was made by the local transceiver
    pub const LOCAL: UpdateSource = UpdateSource {
        author: Endpoint::LOCAL,
        applied_by: Some(TransceiverId::Local),
    };

    /// An update that no transceiver has applied yet, so all observers are
    /// notified, e.g. for a script executed for a remote endpoint, or an update
    /// from a hardware input.
    pub fn not_applied(author: Endpoint) -> Self {
        UpdateSource {
            author,
            applied_by: None,
        }
    }

    /// The endpoint that caused the update
    pub fn author(&self) -> &Endpoint {
        &self.author
    }

    /// The transceiver that already applied the update and does not have to be
    /// notified about it agin.
    pub fn applied_by(&self) -> Option<&TransceiverId> {
        self.applied_by.as_ref()
    }

    pub fn is_applied_by(&self, transceiver_id: &TransceiverId) -> bool {
        self.applied_by() == Some(transceiver_id)
    }
}

/// An update that was already applied by the given transceiver.
impl From<TransceiverId> for UpdateSource {
    fn from(transceiver_id: TransceiverId) -> Self {
        UpdateSource {
            author: match &transceiver_id {
                TransceiverId::Remote(endpoint) => endpoint.clone(),
                TransceiverId::Local | TransceiverId::Dif(_) => Endpoint::LOCAL,
            },
            applied_by: Some(transceiver_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn already_applied() {
        let endpoint = Endpoint::new("@test");
        let source = UpdateSource::from(TransceiverId::Remote(endpoint.clone()));
        assert_eq!(source.author(), &endpoint);
        assert!(source.is_applied_by(&TransceiverId::Remote(endpoint)));

        assert_eq!(UpdateSource::from(TransceiverId::Local), UpdateSource::LOCAL);
        assert_eq!(UpdateSource::from(TransceiverId::Dif(1)).author(), &Endpoint::LOCAL);
    }

    #[test]
    fn not_applied() {
        let endpoint = Endpoint::new("@test");
        let source = UpdateSource::not_applied(endpoint.clone());
        assert_eq!(source.author(), &endpoint);
        assert!(!source.is_applied_by(&TransceiverId::Remote(endpoint)));
        assert!(!source.is_applied_by(&TransceiverId::Local));
    }
}
