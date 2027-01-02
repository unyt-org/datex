use crate::libs::core::type_id::{CoreLibBaseTypeId, CoreLibTypeId};
use crate::types::literal_type_definition::LiteralTypeDefinition;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition::generic::GenericTypeDefinition;
use crate::value_updates::update_data::{Update, UpdateOperation};
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;
use core::slice;

impl Update {
    /// Casts numbers in this update to the number type of the updated value,
    /// e.g. a JS number (f64) or an integer without suffix to u32.
    pub fn cast_numbers(&mut self, container_type: &TypeDefinition) {
        let mut path = self.data.path.clone();
        let values = match &mut self.data.operation {
            UpdateOperation::Replace(data) => slice::from_mut(&mut data.value),
            UpdateOperation::Increment(data) => slice::from_mut(&mut data.value),
            UpdateOperation::Decrement(data) => slice::from_mut(&mut data.value),
            UpdateOperation::SetEntry(data) => {
                path.push(data.key.clone());
                slice::from_mut(&mut data.value)
            }
            UpdateOperation::AppendEntry(data) => {
                path.push(0u32.into()); // same type for all, index doesn't matter
                slice::from_mut(&mut data.value)
            }
            UpdateOperation::ListSplice(data) => {
                path.push(0u32.into()); // same type for all, index doesn't matter
                &mut data.items[..]
            }
            UpdateOperation::DeleteEntry(_) | UpdateOperation::Clear => return,
        };

        if let Some(number_type) = number_type_at_path(container_type, &path) {
            for value in values {
                if let ValueContainer::Local(Value::Core(core)) = value
                    && let Some(number) = core.inner.try_cast_number(number_type)
                {
                    core.inner = number;
                }
            }
        }
    }
}

/// Returns the type at the given path if it is a number
fn number_type_at_path(ty: &TypeDefinition, path: &[ValueContainer]) -> Option<CoreLibTypeId> {
    let resolve = |ty: &Type, path: &[ValueContainer]| match ty {
        Type::Definition(definition) => number_type_at_path(&definition.definition, path),
        Type::Entity(entity) => number_type_at_path(&entity.entity_definition().definition, path),
    };

    match (ty, path) {
        (TypeDefinition::Box(ty), _) => resolve(ty, path),
        (TypeDefinition::Union(union), _) => {
            let mut types = union.0.iter().filter_map(|ty| resolve(ty, path));
            types.next().filter(|_| types.next().is_none())
        }
        (TypeDefinition::CoreType(ty), []) => matches!(
            ty.base_type_id(),
            CoreLibBaseTypeId::Integer | CoreLibBaseTypeId::Decimal
        )
        .then(|| *ty),
        (TypeDefinition::Map(map), [key, path @ ..]) => map
            .iter()
            .find(|(key_type, _)| is_text_literal(key_type, key))
            .and_then(|(_, ty)| resolve(ty, path)),
        (TypeDefinition::List(list), [index, path @ ..]) => {
            resolve(list.0.get(*index.try_as::<u32>()? as usize)?, path)
        }
        (TypeDefinition::Generic(GenericTypeDefinition::List(list)), [_, path @ ..]) => resolve(&list.0, path),
        (TypeDefinition::Generic(GenericTypeDefinition::Map(map)), [_, path @ ..]) => resolve(&map.value_type, path),
        _ => None,
    }
}

fn is_text_literal(ty: &Type, text: &ValueContainer) -> bool {
    if let Type::Definition(definition) = ty
        && let TypeDefinition::Literal(LiteralTypeDefinition::Text(literal)) = &definition.definition
    {
        text.try_as_str() == Some(literal.as_str())
    } else {
        false
    }
}
