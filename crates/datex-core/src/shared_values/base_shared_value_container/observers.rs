use crate::prelude::*;
use crate::utils::freemap::{FreeHashMap, NextKey};
use crate::value_updates::update_data::Update;
use crate::values::core_values::endpoint::Endpoint;
use crate::values::core_values::native::DatexNative;
use crate::values::value_container::ValueContainer;
use core::fmt::{Debug, Display};
use core::ops::Deref;
use core::result::Result;
use core::str::FromStr;
use num_traits::ToPrimitive;
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, PartialEq, Eq)]
pub enum ObserverError {
    ObserverNotFound,
    ImmutableValue,
}

impl Display for ObserverError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ObserverError::ObserverNotFound => {
                write!(f, "Observer not found")
            }
            ObserverError::ImmutableValue => {
                write!(f, "Cannot observe an immutable reference")
            }
        }
    }
}

pub type ObserverCallback = Rc<dyn Fn(&Update)>;
pub type ObserverPropertyCallback = Rc<dyn Fn(&ValueContainer)>;

/// unique identifier for a transceiver (source of updates)
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub enum TransceiverId {
    #[default]
    /// ID used for local transceivers
    Local,
    /// ID used for remote endpoint transceivers
    Remote(Endpoint),
    /// ID used for DIF clients
    Dif(u8),
    /// Any external source (e.g. hardware device) that is not a remote endpoint
    /// or DIF client
    External,
}

impl From<&Endpoint> for TransceiverId {
    fn from(endpoint: &Endpoint) -> Self {
        if endpoint.is_local() {
            TransceiverId::Local
        } else {
            TransceiverId::Remote(endpoint.clone())
        }
    }
}

impl From<TransceiverId> for Endpoint {
    fn from(transceiver_id: TransceiverId) -> Self {
        match transceiver_id {
            TransceiverId::Local => Endpoint::LOCAL,
            TransceiverId::Remote(endpoint) => endpoint,
            TransceiverId::Dif(_) => Endpoint::LOCAL, // DIF clients are considered local for this conversion
            TransceiverId::External => Endpoint::LOCAL, // External sources are considered local for this conversion
        }
    }
}

impl Serialize for TransceiverId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            TransceiverId::Local => serializer.serialize_str("local"),
            TransceiverId::Remote(endpoint) => {
                let endpoint_str = endpoint.to_string();
                serializer.serialize_str(&endpoint_str)
            }
            TransceiverId::Dif(id) => serializer.serialize_u8(*id),
            TransceiverId::External => serializer.serialize_str("external"),
        }
    }
}

impl<'de> Deserialize<'de> for TransceiverId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TransceiverIdVisitor;

        impl<'de> Visitor<'de> for TransceiverIdVisitor {
            type Value = TransceiverId;

            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("a valid transceiver id")
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(TransceiverId::Dif(v.to_u8().ok_or_else(|| {
                    E::custom(format!("value {v} is too large to fit into u8"))
                })?))
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v == "local" {
                    Ok(TransceiverId::Local)
                } else if v == "external" {
                    Ok(TransceiverId::External)
                } else {
                    Ok(TransceiverId::Remote(Endpoint::from_str(v).map_err(Error::custom)?))
                }
            }
        }
        deserializer.deserialize_any(TransceiverIdVisitor)
    }
}

impl Display for TransceiverId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TransceiverId::Local => write!(f, "local"),
            TransceiverId::Remote(endpoint) => write!(f, "{}", endpoint),
            TransceiverId::Dif(id) => write!(f, "{}", id),
            TransceiverId::External => write!(f, "external"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default)]
pub struct ObserveOptions {
    /// If true, the transceiver will be notified of changes that originated
    /// from itself
    pub relay_own_updates: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(transparent)]
pub struct ObserverId(pub u32);

impl NextKey for ObserverId {
    fn next_key(&mut self) -> Self {
        ObserverId(self.0.next_key())
    }
}

/// ObserverReceiver is used to specify for which updates an observer should be
/// notified. It can either be for all updates, or for a specific property.
#[derive(Clone)]
pub enum ObserverReceiver {
    /// Triggers an observer callback for all updates to the shared value.
    All(ObserverCallback),
    /// Triggers an observer callback for updates to a specific property of the
    /// shared value.
    Property {
        key: Box<ValueContainer>,
        callback: ObserverPropertyCallback,
    },
}

impl ObserverReceiver {
    pub fn new(callback: impl Fn(&Update) + 'static) -> Self {
        ObserverReceiver::All(Rc::new(callback))
    }
    pub fn new_for_property<T: DatexNative>(key: ValueContainer, callback: impl Fn(&T) + 'static) -> Self {
        ObserverReceiver::Property {
            key: Box::new(key),
            callback: Rc::new(move |value_container| match value_container.try_as::<T>() {
                Some(value) => callback(value),
                None => log::warn!(
                    "Observer callback received value of unexpected type: {:?}, expected type: {:?}",
                    value_container,
                    core::any::type_name::<T>()
                ),
            }),
        }
    }

    /// Calls the observer callback if the update is applicable for this
    /// observer.
    pub fn call_if_applicable(&self, update: &Update) {
        match self {
            ObserverReceiver::All(callback) => callback(update),
            ObserverReceiver::Property { key, callback } => {
                if update.data().path().is_empty()
                    && let Some((update_key, Some(update_value))) =
                        update.data().operation().try_get_property_and_value()
                    && key.deref() == update_key
                {
                    callback(update_value);
                }
            }
        }
    }
}

pub struct Observer {
    pub transceiver_id: TransceiverId,
    pub options: ObserveOptions,
    pub receiver: ObserverReceiver,
}

impl Debug for Observer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Observer")
            .field("transceiver_id", &self.transceiver_id)
            .field("options", &self.options)
            .finish()
    }
}

impl<T: Fn(&Update) + 'static> From<T> for Observer {
    fn from(callback: T) -> Self {
        Observer::new(callback)
    }
}

impl Observer {
    /// Creates a new local observer with the given callback function,
    /// using the default options and [TransceiverId::Local].
    pub fn new<F: Fn(&Update) + 'static>(callback: F) -> Self {
        Observer {
            transceiver_id: TransceiverId::Local,
            options: ObserveOptions::default(),
            receiver: ObserverReceiver::All(Rc::new(callback)),
        }
    }

    /// Creates a new local observer with the given callback function,
    /// using provided options and [TransceiverId::Local].
    pub fn new_with_options<F: Fn(&Update) + 'static>(callback: F, options: ObserveOptions) -> Self {
        Observer {
            transceiver_id: TransceiverId::Local,
            options,
            receiver: ObserverReceiver::All(Rc::new(callback)),
        }
    }

    /// Creates a new local observer for a specific property with the given
    /// callback function, using the default options and [TransceiverId::Local].
    pub fn new_for_property<T: DatexNative, F: Fn(&T) + 'static>(key: impl Into<ValueContainer>, callback: F) -> Self {
        Observer {
            transceiver_id: TransceiverId::Local,
            options: ObserveOptions::default(),
            receiver: ObserverReceiver::new_for_property(key.into(), callback),
        }
    }

    /// Creates a new local observer for a specific property with the given
    /// callback function, using provided options and [TransceiverId::Local].
    pub fn new_for_property_with_options<T: DatexNative, F: Fn(&T) + 'static>(
        key: impl Into<ValueContainer>,
        callback: F,
        options: ObserveOptions,
    ) -> Self {
        Observer {
            transceiver_id: TransceiverId::Local,
            options,
            receiver: ObserverReceiver::new_for_property(key.into(), callback),
        }
    }
}

#[derive(Default)]
pub struct ObserverData {
    /// List of observer callbacks
    observers: FreeHashMap<ObserverId, Observer>,
    local_observers_enabled: bool,
}

impl Debug for ObserverData {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ObserverData")
            .field("observers", &self.observers.len())
            .field("local_observers_enabled", &self.local_observers_enabled)
            .finish()
    }
}

impl ObserverData {
    /// Adds an observer to this reference that will be notified on value
    /// changes. Returns an error if the reference is immutable.
    /// The returned u32 is an observer ID that can be used to remove the
    /// observer later.
    pub(crate) fn observe(&mut self, observer: impl Into<Observer>) -> Result<ObserverId, ObserverError> {
        // Add the observer to the list of observers
        // TODO #299: also set observers on child references if not yet active,
        // keep track of active observers
        Ok(self.observers.add(observer.into()))
    }

    /// Removes an observer by its ID.
    /// Returns an error if the observer ID is not found or the reference is
    /// immutable.
    pub(crate) fn unobserve(&mut self, observer_id: ObserverId) -> Result<(), ObserverError> {
        let removed = self.observers.remove(observer_id);
        if removed.is_some() {
            Ok(())
        } else {
            Err(ObserverError::ObserverNotFound)
        }
    }

    /// Updates the options for an existing observer by its ID.
    /// Returns an error if the observer ID is not found or the reference is
    /// immutable.
    pub fn update_observer_options(
        &mut self,
        observer_id: ObserverId,
        options: ObserveOptions,
    ) -> Result<(), ObserverError> {
        if let Some(observer) = self.observers.get_mut(&observer_id) {
            observer.options = options;
            Ok(())
        } else {
            Err(ObserverError::ObserverNotFound)
        }
    }

    /// Returns a list of all observer IDs currently registered to this
    /// reference. A type reference or immutable reference will always return an
    /// empty list.
    pub fn observers_ids(&self) -> Vec<ObserverId> {
        self.observers.keys().cloned().collect()
    }

    /// Removes all observers from this reference.
    /// Returns an error if the reference is immutable.
    #[allow(unused)]
    pub(crate) fn unobserve_all(&mut self) -> Result<(), ObserverError> {
        for id in self.observers_ids() {
            let _ = self.unobserve(id);
        }
        Ok(())
    }

    /// Notifies all observers of a change represented by the given [Update].
    pub fn get_current_observers(&self, source_id: &TransceiverId) -> Vec<ObserverReceiver> {
        self.observers
            .iter()
            .filter(|(_, observer)| {
                // Filter out bounced back transceiver updates if
                // relay_own_updates not enabled
                observer.options.relay_own_updates || &observer.transceiver_id != source_id
            })
            .map(|(_, f)| f.receiver.clone())
            .collect()
    }

    /// Check if there are any observers registered
    pub fn has_observers(&self) -> bool {
        !self.observers.is_empty()
    }

    /// Calls all observers with the given update.
    pub fn call_observers(&self, update: &Update) {
        for observer in self.get_current_observers(update.source_id()) {
            observer.call_if_applicable(update);
        }
    }

    pub fn get_local_observers_enabled(&self) -> bool {
        self.local_observers_enabled
    }

    pub fn set_local_observers_enabled(&mut self, enabled: bool) {
        self.local_observers_enabled = enabled;
    }
}

#[cfg(test)]
mod tests {
    use crate::shared_values::base_shared_value_container::observers::{
        Observer, ObserverData, ObserverError, ObserverId,
    };
    use core::assert_matches;

    #[test]
    fn observe_and_unobserve() {
        let mut data = ObserverData::default();
        assert!(!data.has_observers());
        let observer_id = data.observe(Observer::new(|_| {})).unwrap();
        assert_eq!(observer_id, ObserverId(0));
        assert!(data.has_observers());
        assert!(data.unobserve(observer_id).is_ok());
        assert!(!data.has_observers());
        assert_matches!(data.unobserve(observer_id), Err(ObserverError::ObserverNotFound));
    }

    #[test]
    fn observer_ids_incremental() {
        let mut data = ObserverData::default();
        let id1 = data.observe(Observer::new(|_| {})).unwrap();
        let id2 = data.observe(Observer::new(|_| {})).unwrap();
        assert_eq!(id1, ObserverId(0));
        assert_eq!(id2, ObserverId(1));
        assert!(data.unobserve(id1).is_ok());
        let id3 = data.observe(Observer::new(|_| {})).unwrap();
        assert_eq!(id3, ObserverId(0));
        let id4 = data.observe(Observer::new(|_| {})).unwrap();
        assert_eq!(id4, ObserverId(2));
    }
}
