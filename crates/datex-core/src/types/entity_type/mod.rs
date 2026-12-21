pub mod serde_dif;
pub mod to_instructions;
#[cfg(feature = "ast")]
mod to_type_expression_data;
mod value_access;

use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
use crate::shared_values::traits::{_ExposeRcInternal, SharedContainerCommon};
use crate::shared_values::{PointerAddress, SharedContainer, SharedContainerMutability};
use crate::types::entities::entity_type_definition::EntityTypeDefinition;
use crate::types::shared_container_containing_type::SharedContainerContainingType;
use crate::types::traits::type_match::{TypeSatisfiesValueContainer, TypeSuperset};
use crate::values::core_value::CoreValue;
use crate::values::core_value_with_classification::CoreValueWithClassification;
use crate::values::value::Value;
use crate::values::value::value_classification::unresolved_value_classification::UnresolvedValueClassification;
use crate::values::value_container::ValueContainer;
use core::cell::Ref;
use core::ops::Deref;

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct EntityType(SharedContainer);

impl Deref for EntityType {
    type Target = SharedContainer;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<EntityType> for SharedContainer {
    fn from(value: EntityType) -> Self {
        value.0
    }
}

impl From<EntityType> for SharedContainerContainingType {
    fn from(value: EntityType) -> Self {
        unsafe { SharedContainerContainingType::new_unchecked(value.0) }
    }
}

impl EntityType {
    pub fn new_from_definition(
        definition: EntityTypeDefinition,
        address_provider: &mut SelfOwnedPointerAddressProvider,
        cache: &mut SharedReferencesCache,
    ) -> EntityType {
        EntityType(SharedContainer::new_owned_with_inferred_allowed_type(
            CoreValue::EntityTypeDefinition(definition),
            SharedContainerMutability::Immutable,
            address_provider,
            cache,
        ))
    }

    /// Converts the [EntityType] into a [SharedContainer], consuming the
    /// wrapper.
    pub fn to_shared_container(self) -> SharedContainer {
        self.0
    }

    /// Returns a reference to the inner [SharedContainer] of the [EntityType].
    pub fn shared_container(&self) -> &SharedContainer {
        &self.0
    }

    /// Creates a new [EntityType] from a [SharedContainer] without checking the
    /// constraint.
    ///
    /// # Safety
    /// The caller must ensure that the constraint for [EntityType] is satisfied
    /// (i.e. the allowed type of the container is a [Type::Nominal])
    pub unsafe fn new_unchecked(container: SharedContainer) -> Self {
        EntityType(container)
    }

    /// Returns a reference to the inner [EntityTypeDefinition] contained in the
    /// [SharedContainer]. The [EntityType] guarantees that the inner value is
    /// always a [CoreValue::EntityTypeDefinition], so this method can never
    /// panic.
    pub fn entity_definition(&self) -> Ref<'_, EntityTypeDefinition> {
        let val = self.0.value_container();
        Ref::map(val, |v| match v {
            ValueContainer::Local(Value::Core(CoreValueWithClassification {
                inner: CoreValue::EntityTypeDefinition(ty),
                ..
            })) => ty,
            _ => unreachable!(
                "The constraint for SharedContainerContainingEntityType guarantees that the inner value is always a CoreValue::EntityTypeDefinition"
            ),
        })
    }

    /// Replaces the inner [EntityTypeDefinition] contained in the
    /// [SharedContainer].
    #[allow(unused)]
    pub(crate) fn replace_definition(&self, definition: EntityTypeDefinition) {
        let reference = self.0.clone().derive_reference_with_max_mutability();
        let mut inner = reference.get_rc_internal().borrow_mut();
        *inner.base_shared_container_mut().value_container_mut() =
            ValueContainer::Local(Value::from(CoreValue::EntityTypeDefinition(definition)));
    }
}

impl TryFrom<SharedContainer> for EntityType {
    type Error = ();
    fn try_from(value: SharedContainer) -> Result<Self, Self::Error> {
        // entity types are always immutable
        if value.container_mutability() != SharedContainerMutability::Immutable {
            return Err(());
        }

        // placeholder from a self-referencing preamble, will be initialized
        // later
        if value.is_uninitialized() {
            return Ok(EntityType(value));
        }

        // must contain a entity type definition
        let is_type_definition = {
            let collapsed = value.collapsed_value();
            let inner = collapsed.borrow();
            matches!(
                *inner,
                Value::Core(CoreValueWithClassification {
                    inner: CoreValue::EntityTypeDefinition(_),
                    ..
                })
            )
        };

        if is_type_definition {
            Ok(EntityType(value))
        } else {
            Err(())
        }
    }
}

impl TypeSuperset<EntityType> for EntityType {
    fn is_superset_of(&self, other: &EntityType) -> bool {
        // if it is directly the same nominal type definition
        self.pointer_address() == other.pointer_address()
    }
}

impl TypeSuperset<PointerAddress> for EntityType {
    fn is_superset_of(&self, other: &PointerAddress) -> bool {
        &self.pointer_address() == other
    }
}

impl TypeSatisfiesValueContainer for EntityType {
    fn satisfies_value_container(&self, value: &ValueContainer) -> bool {
        match &value.collapsed_value().borrow().unresolved_classification() {
            UnresolvedValueClassification {
                entity_type_address: Some(entity_type_address),
                ..
            } => self.is_superset_of(entity_type_address),
            _ => false,
        }
    }
}
