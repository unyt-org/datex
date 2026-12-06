use crate::prelude::*;
use crate::traits::convert_parts::{FromParts, HasPartsKind, IntoParts, PartsKind};
use crate::values::core_value::CoreValue;
use crate::values::core_values::list::List;
use crate::values::core_values::map::Map;
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;

impl FromParts for CoreValue {
    fn try_from_map_parts_with_tag(parts: Map, _tag: Option<&str>) -> Result<Self, ()>
    where
        Self: Sized,
    {
        Ok(CoreValue::Map(parts))
    }

    fn try_from_list_parts_with_tag(parts: List, _tag: Option<&str>) -> Result<Self, ()>
    where
        Self: Sized,
    {
        Ok(CoreValue::List(parts))
    }

    fn try_from_single_value_with_tag(value: ValueContainer, _tag: Option<&str>) -> Result<Self, ()>
    where
        Self: Sized,
    {
        match value {
            ValueContainer::Local(Value::Core(value)) => Ok(value.inner),
            _ => Err(()),
        }
    }
}

impl HasPartsKind for CoreValue {
    fn parts_kind(&self) -> PartsKind {
        match self {
            CoreValue::Map(_) => PartsKind::Map,
            CoreValue::List(_) => PartsKind::List,
            _ => PartsKind::SingleValue,
        }
    }
}

impl IntoParts for CoreValue {
    fn try_into_map_parts<'a>(self: Box<Self>) -> Result<Map, ()>
    where
        Self: 'a,
    {
        match self {
            CoreValue::Map(map) => Ok(map),
            _ => Err(()),
        }
    }

    fn try_into_list_parts<'a>(self: Box<Self>) -> Result<List, ()>
    where
        Self: 'a,
    {
        match self {
            CoreValue::List(list) => Ok(list),
            _ => Err(()),
        }
    }

    fn try_into_single_value<'a>(self: Box<Self>) -> Result<ValueContainer, ()>
    where
        Self: 'a,
    {
        Ok(ValueContainer::Local(Value::new(*self)))
    }
}
