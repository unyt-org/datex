use crate::channel::mpsc;
use crate::channel::mpsc::create_unbounded_channel;
use crate::prelude::*;
use crate::shared_values::ReferencedSharedContainer;
use crate::shared_values::base_shared_value_container::observers::TransceiverId;
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::weak_shared_container::WeakSharedContainer;
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::value_updates::update_data::{AppendEntryUpdateData, Update, UpdateData, UpdateOperation};
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::stream_source::StreamSource;
use crate::values::value_container::ValueContainer;
mod classification;
mod convert_parts;
mod convert_value;
mod datex_hash;
mod datex_native;
mod datex_native_structural;
mod equality;
mod get_core_lib_type_id;
mod get_datex_type;
mod iter_parts;
mod serde_dif;
#[cfg(feature = "ast")]
mod to_datex_expression_data;
mod to_instructions;
mod update_handler;
mod value_access;

#[derive(Debug, Clone)]
pub enum StreamSink<T> {
    LocalReceiver { sender: mpsc::UnboundedSender<T> },
    RemoteReceiver { receiver: WeakSharedContainer },
}

impl<T: ConvertValueContainer> StreamSink<T> {
    pub fn new_with_local_receiver() -> (Self, mpsc::UnboundedReceiver<T>) {
        let (sender, receiver) = create_unbounded_channel();
        (StreamSink::LocalReceiver { sender }, receiver)
    }

    /// Creates a new [StreamSink] that sends to a remote receiver.
    /// The receiver is expected to be a SharedContainer that contains a
    /// Receiver<T>.
    ///
    /// # Safety
    /// The caller must ensure that the receiver is a valid SharedContainer that
    /// contains a Receiver<T>.
    pub unsafe fn new_with_remote_source(receiver: &ReferencedSharedContainer) -> Self {
        StreamSink::RemoteReceiver {
            receiver: receiver.downgrade(),
        }
    }

    /// Sends a value through the sender. Returns an error if the receiver has
    /// been dropped.
    pub fn send(&mut self, value: T) -> Result<(), ()> {
        match self {
            StreamSink::LocalReceiver { sender } => sender.start_send(value),
            StreamSink::RemoteReceiver { receiver } => {
                if let Some(receiver) = receiver.upgrade() {
                    receiver.observer_data().call_observers(&Update::new(
                        TransceiverId::Local,
                        UpdateData::new(UpdateOperation::AppendEntry(Box::new(AppendEntryUpdateData {
                            value: value.to_value_container(),
                        }))),
                    ));
                    Ok(())
                } else {
                    Err(())
                }
            }
        }
    }
}

impl<T: DatexNativeBase + 'static> TryFrom<&ReferencedSharedContainer> for StreamSink<T> {
    type Error = ();
    fn try_from(value: &ReferencedSharedContainer) -> Result<Self, Self::Error> {
        // TODO: also check if immutable, but currently not supported by
        // SharedRef

        // check if the contained value is a receiver
        let is_receiver = {
            let val = value.value_container();
            val.try_as::<StreamSource<T>>().is_some()
        };

        if is_receiver {
            Ok(StreamSink::RemoteReceiver {
                receiver: value.downgrade(),
            })
        } else {
            Err(())
        }
    }
}

pub type ValueContainerStreamSink = StreamSink<ValueContainer>;
