use crate::dif::error::{DIFObserveError, DIFUpdateError};
use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::prelude::*;
use crate::runtime::Runtime;
use crate::runtime::cache::shared_values_cache::{SharedValuesCache, ValueNotFoundInCacheError};
use crate::runtime::execution::ExecutionError;
use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
use crate::shared_values::base_shared_value_container::BaseSharedValueContainer;
use crate::shared_values::base_shared_value_container::observers::{
    ObserveOptions, Observer, ObserverId, ObserverReceiver, TransceiverId,
};
use crate::shared_values::{
    OwnedSharedContainer, PointerAddress, SelfOwnedPointerAddress, SelfOwnedSharedContainer, SharedContainer,
    SharedContainerMutability, SharedContainerOwnership,
};
use crate::traits::apply::{Apply, ApplyArgument, ApplyError};
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition::callable::CallableTypeDefinition;
use crate::value_updates::UpdateReturn;
use crate::value_updates::update_data::Update;
use crate::values::core_values::callable::{Callable, CallableBody, NativeCallable};
use crate::values::core_values::native::NativeCoreValue;
use crate::values::core_values::stream_source::ValueContainerStreamSource;
use crate::values::value::Value;
use crate::values::value::value_classification::ValueClassification;
use crate::values::value_container::ValueContainer;
use alloc::rc::Rc;
use core::cell::RefCell;
use core::result::Result;

pub type DIFUpdateResult = Result<UpdateReturn, DIFUpdateError>;

pub struct DIFInterface {
    pub cache: RefCell<SharedValuesCache>,
    address_provider: Rc<RefCell<SelfOwnedPointerAddressProvider>>,
    transceiver_id: TransceiverId,
}

impl DIFInterface {
    pub fn new(transceiver_id: TransceiverId, address_provider: Rc<RefCell<SelfOwnedPointerAddressProvider>>) -> Self {
        DIFInterface {
            cache: RefCell::new(SharedValuesCache::default()),
            address_provider,
            transceiver_id,
        }
    }
}
impl DIFInterface {
    /// Registers a native callable function in the DIFInterface as a shared
    /// value and returns its pointer address.
    pub fn register_callable(
        &self,
        callable: NativeCallable,
        name: Option<String>,
        signature: CallableTypeDefinition,
    ) -> SelfOwnedPointerAddress {
        let callable = Callable {
            name,
            signature: signature.clone(),
            body: CallableBody::Native(callable),
            creator: Default::default(),
            docs: None,
        };
        let shared_base = BaseSharedValueContainer::try_new(
            ValueContainer::from(callable),
            TypeDefinition::Callable(signature),
            SharedContainerMutability::Immutable,
        )
        .unwrap();
        self.create_pointer(shared_base)
    }

    pub fn register_stream_source(
        &self,
        receiver: ValueContainerStreamSource,
        impls: Vec<PointerAddress>,
    ) -> SelfOwnedPointerAddress {
        let shared_base = BaseSharedValueContainer::try_new(
            ValueContainer::from(Value::Native(NativeCoreValue {
                classification: ValueClassification::new_with_impls(impls),
                ..NativeCoreValue::new(receiver)
            })),
            TypeDefinition::core(CoreLibBaseTypeId::StreamSource),
            SharedContainerMutability::Mutable,
        )
        .unwrap();
        self.create_pointer(shared_base)
    }

    /// Executes an apply operation, applying the `value` to the `callee`.
    pub fn apply_sync(
        &self,
        runtime: &Runtime,
        callee: ValueContainer,
        args: Vec<ApplyArgument>,
    ) -> Result<(Option<ValueContainer>, Vec<ValueContainer>), ApplyError> {
        callee.try_apply_sync_checked(runtime, args)
    }

    /// Executes an async apply operation, applying the `value` to the `callee`.
    pub async fn apply_async(
        self: Rc<Self>,
        runtime: &Runtime,
        callee: ValueContainer,
        args: Vec<ApplyArgument>,
    ) -> Result<(Option<ValueContainer>, Vec<ValueContainer>), ApplyError> {
        callee.try_apply_async_checked(runtime, args).await
    }

    /// Calls async method on a value
    pub fn call_method_sync(
        &self,
        runtime: &Runtime,
        callee: ValueContainer,
        method: String,
        args: Vec<ApplyArgument>,
    ) -> Result<(Option<ValueContainer>, Vec<ValueContainer>), ExecutionError> {
        let callee_arg = ApplyArgument::from(callee);
        callee_arg.try_call_method_sync(&method, args, runtime)
    }

    /// Calls an async method on a value
    pub async fn call_method_async(
        self: Rc<Self>,
        runtime: &Runtime,
        callee: ValueContainer,
        method: String,
        args: Vec<ApplyArgument>,
    ) -> Result<(Option<ValueContainer>, Vec<ValueContainer>), ExecutionError> {
        let callee_arg = ApplyArgument::from(callee);
        callee_arg.try_call_method_async(&method, args, runtime).await
    }

    /// Creates a new owned local pointer and stores it in memory.
    /// Returns the [SelfOwnedPointerAddress] of the newly created pointer.
    pub fn create_pointer(&self, value: BaseSharedValueContainer) -> SelfOwnedPointerAddress {
        let container = OwnedSharedContainer::new_from_self_owned_container(SelfOwnedSharedContainer::new(
            value,
            &mut self.address_provider.borrow_mut(),
        ));

        let pointer_address = container.pointer_address().clone();
        self.cache
            .borrow_mut()
            .store_shared_container(SharedContainer::Owned(container));
        pointer_address
    }

    /// Resolves a pointer address of a pointer that is currently in memory to
    /// its [SharedContainer]. Returns an error if the pointer is not found in
    /// memory.
    pub fn resolve_pointer_address(
        &self,
        address: PointerAddress,
    ) -> Result<SharedContainer, ValueNotFoundInCacheError> {
        self.cache.borrow().try_get_shared_container(&address).cloned()
    }

    pub fn has_address_with_ownership(
        &self,
        pointer_address: &PointerAddress,
        ownership: SharedContainerOwnership,
    ) -> bool {
        self.cache
            .borrow()
            .has_address_with_ownership(pointer_address, ownership)
    }

    /// Starts observing changes to the pointer at the given address.
    /// As long as the pointer is observed, it will not be garbage collected.
    pub fn observe_pointer(
        &self,
        address: PointerAddress,
        options: ObserveOptions,
        callback: impl Fn(&Update) + 'static,
    ) -> Result<ObserverId, DIFObserveError> {
        let cache = self.cache.borrow_mut();
        let shared_container_ref = cache
            .try_get_shared_container(&address)
            .map_err(|_| DIFObserveError::ReferenceNotFound)?;
        Ok(shared_container_ref.observe(Observer {
            transceiver_id: self.transceiver_id.clone(),
            options,
            receiver: ObserverReceiver::new(callback),
        })?)
    }

    /// Starts observing changes to a specific property of the pointer at the
    /// given address.
    pub fn observe_pointer_property(
        &self,
        address: PointerAddress,
        property: ValueContainer,
        options: ObserveOptions,
        callback: impl Fn(&ValueContainer) + 'static,
    ) -> Result<ObserverId, DIFObserveError> {
        let cache = self.cache.borrow_mut();
        let shared_container_ref = cache
            .try_get_shared_container(&address)
            .map_err(|_| DIFObserveError::ReferenceNotFound)?;
        Ok(shared_container_ref.observe(Observer {
            transceiver_id: self.transceiver_id.clone(),
            options,
            receiver: ObserverReceiver::new_for_property(property, callback),
        })?)
    }

    /// Updates the options for an existing observer on the pointer at the given
    /// address. If the observer does not exist, an error is returned.
    pub fn update_observer_options(
        &self,
        address: PointerAddress,
        observer_id: ObserverId,
        options: ObserveOptions,
    ) -> Result<(), DIFObserveError> {
        let cache = self.cache.borrow_mut();
        let shared_container_ref = cache
            .try_get_shared_container(&address)
            .map_err(|_| DIFObserveError::ReferenceNotFound)?;
        shared_container_ref.update_observer_options(observer_id, options)?;
        Ok(())
    }

    /// Stops observing changes to the pointer at the given address.
    /// If no other references to the pointer exist, it may be garbage collected
    /// after this call.
    pub fn unobserve_pointer(&self, address: PointerAddress, observer_id: ObserverId) -> Result<(), DIFObserveError> {
        let cache = self.cache.borrow_mut();
        let shared_container_ref = cache
            .try_get_shared_container(&address)
            .map_err(|_| DIFObserveError::ReferenceNotFound)?;
        shared_container_ref.unobserve(observer_id)?;
        Ok(())
    }

    // TODO: lock/unlock pointers
}
