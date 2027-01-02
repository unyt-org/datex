use crate::datex_proxy::data::{AnyField, Fields, StructureData};
use crate::datex_proxy::generator::helpers::{SelfAccess, generate_struct_or_enum_variants_fields_mapping};
use proc_macro2::TokenStream;
use quote::quote;

/// Generates the [ValueAccess] implementation
pub fn generate_value_access(structure_data: &StructureData) -> TokenStream {
    let StructureData { ident, generics, .. } = structure_data;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let try_get_property_impl_immutable = generate_struct_or_enum_variants_fields_mapping(
        &structure_data.structure,
        SelfAccess::Borrowed,
        generate_try_get_property_impl_immutable,
    );

    let try_get_property_impl_mutable = generate_struct_or_enum_variants_fields_mapping(
        &structure_data.structure,
        SelfAccess::BorrowedMut,
        generate_try_get_property_impl,
    );

    quote! {
        #[automatically_derived]
        impl #impl_generics ValueAccess for #ident #ty_generics #where_clause {
            fn try_get_property(&self, key: &ValueContainer) -> Result<BorrowedValueContainer<'_>, AccessError> {
                #try_get_property_impl_immutable
            }

            fn try_get_property_mut(&mut self, key: &ValueContainer) -> Result<BorrowedValueContainerMut<'_>, AccessError> {
                #try_get_property_impl_mutable
            }
        }
    }
}

fn generate_try_get_property_impl_immutable(fields: &Fields, tag: Option<&String>) -> TokenStream {
    generate_try_get_property_impl_with_mutability(fields, tag, false)
}

fn generate_try_get_property_impl(fields: &Fields, tag: Option<&String>) -> TokenStream {
    generate_try_get_property_impl_with_mutability(fields, tag, true)
}

fn generate_try_get_property_impl_with_mutability(fields: &Fields, tag: Option<&String>, mutable: bool) -> TokenStream {
    // TODO: implement enum variant assignments
    if tag.is_some() {
        return quote! {
            Err(AccessError::InvalidOperation("Cannot get property".to_string()))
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

        let property_value = if let Some(named) = field.try_as_named_field() {
            let name = &named.name;
            quote! { #name }
        } else if let Some(indexed) = field.try_as_indexed_field() {
            let index = indexed.index as u32;
            quote! { &#index }
        } else {
            unreachable!()
        };

        let as_borrowed_value_container = if mutable {
            quote! { as_borrowed_value_container_mut() }
        } else {
            quote! { as_borrowed_value_container() }
        };

        quote! {
            if key.#try_as == Some(#property_value) {
                return Ok(self.#accessor.#as_borrowed_value_container);
            }
        }
    });
    quote! {
        #(#fields)*

        Err(AccessError::InvalidOperation("Cannot get property".to_string()))
    }
}
