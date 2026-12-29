use crate::datex_proxy::data::{AnyField, Fields, StructureData};
use crate::datex_proxy::generator::helpers::{SelfAccess, generate_struct_or_enum_variants_fields_mapping};
use proc_macro2::TokenStream;
use quote::quote;

/// Generates the [UpdateHandlerImpl] implementation
pub fn generate_update_handler(structure_data: &StructureData) -> TokenStream {
    let StructureData { ident, generics, .. } = structure_data;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let set_entry_impl = generate_struct_or_enum_variants_fields_mapping(
        &structure_data.structure,
        SelfAccess::BorrowedMut,
        generate_set_entry_impl,
    );

    quote! {
        #[automatically_derived]
        impl #impl_generics UpdateHandlerImpl for #ident #ty_generics #where_clause {
            fn try_set_entry(
                &mut self,
                data: SetEntryUpdateData,
                _cache: &core::cell::RefCell<SharedReferencesCache>,
            ) -> Result<Option<ValueContainer>, UpdateError> {
                #set_entry_impl
            }
        }
    }
}

fn generate_set_entry_impl(fields: &Fields, tag: Option<&String>) -> TokenStream {
    // TODO: implement enum variant assignments
    if tag.is_some() {
        return quote! {
            Err(UpdateError::InvalidUpdate)
        };
    }

    let fields = fields.iter().map(|field: &dyn AnyField| {
        let accessor = field.accessor();

        let try_as = if field.try_as_named_field().is_some() {
            quote! { try_as_str() }
        } else {
            quote! { try_as::<u32>() }
        };

        // skip serde fields (for now)
        if field.attributes().field_mapping.is_serde() {
            return quote! {};
        }

        // skip if field marked with input binding (TODO: general read-only
        // field support)
        if field.attributes().input.is_some() {
            return quote! {};
        }

        let property_value = if let Some(named) = field.try_as_named_field() {
            let name = &named.name;
            quote! { #name }
        } else if let Some(indexed) = field.try_as_indexed_field() {
            let index = indexed.index as u32;
            quote! { &#index }
        } else {
            unreachable!()
        };

        quote! {
            if data.key.#try_as == Some(#property_value) {
                self.#accessor = data.value.try_convert_into_value().map_err(|_| UpdateError::InvalidUpdate)?;
                return Ok(None);
            }
        }
    });
    quote! {
        #(#fields)*

        Err(UpdateError::InvalidUpdate)
    }
}
