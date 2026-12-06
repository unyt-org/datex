use crate::dif::deserialize_serde_context::DeserializeSerdeContext;
use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContext;
use crate::dif::dif_vec::DIFVec;
use crate::dif::serde_context::SerdeContext;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContext;
use crate::dif::value_with_serde_context::ValueWithSerdeContext;
use crate::libs::core::core_lib_id::CoreLibIdIndex;
use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::values::core_values::list::List;
use crate::values::value_container::ValueContainer;
use num_traits::ToPrimitive;
use serde::Serializer;
use serde::de::Visitor;
use serde::ser::SerializeTuple;

impl SerializeWithSerdeContext for List {
    fn serialize_with_ctx<S>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // [CoreLibBaseTypeId::List, list]
        let mut tuple = serializer.serialize_tuple(2)?;
        tuple.serialize_element(&CoreLibIdIndex::from(CoreLibBaseTypeId::List).to_u16())?;
        tuple.serialize_element(&ValueWithSerdeContext::new(&DIFVec(&self.items), ctx))?;
        tuple.end()
    }
}

impl<'de> DeserializeWithSerdeContext<'de> for List {
    fn deserialize_with_ctx<D>(ctx: &SerdeContext<'_>, deserializer: D) -> Result<List, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_seq(DeserializeSerdeContext::<List>::new(ctx))
    }
}

impl<'de, 'a, 'ctx> Visitor<'de> for DeserializeSerdeContext<'a, 'ctx, List> {
    type Value = List;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
        formatter.write_str("a sequence of values for List")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<List, A::Error>
    where
        A: serde::de::SeqAccess<'de>,
    {
        let mut list = List::default();

        while let Some(value) = seq.next_element_seed(self.cast::<ValueContainer>())? {
            list.push(value);
        }

        Ok(list)
    }
}
