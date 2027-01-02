use proc_macro2::TokenStream;
use quote::quote;

use crate::datex_proxy::data::{AnyField, Fields, StructureData, TypeKind, TypeOrInstance};
use crate::datex_proxy::generator::helpers::{SelfAccess, generate_struct_or_enum_variants_fields_mapping};

/// Generates the [DatexNative] implementation for the given structure data.
/// Returns a TokenStream of the implementations.
pub fn generate_datex_native(structure_data: &StructureData) -> TokenStream {
    let StructureData { ident, generics, .. } = structure_data;

    let native_only_structural_impl = generate_datex_native_only_structural(structure_data);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let init_shared_impl = generate_struct_or_enum_variants_fields_mapping(
        &structure_data.structure,
        SelfAccess::Shared,
        generate_init_shared_impl,
    );

    quote! {
        use core::any::Any;

        impl #impl_generics DatexNative for #ident #ty_generics #where_clause {
            fn as_any(&self) -> &dyn Any {
                self
            }
            fn as_any_mut(&mut self) -> &mut dyn Any {
                self
            }

            fn init_shared(self: &Shared<Self>, runtime: &Runtime) where Self: Sized {
                #init_shared_impl
            }
        }

        // TODO move to separate mods
        impl #impl_generics DatexNativeOps for #ident #ty_generics #where_clause {}
        impl #impl_generics LocalChildPathResolver for #ident #ty_generics #where_clause {}
        impl #impl_generics UpdateCallbackDataAccess for #ident #ty_generics #where_clause {}

        #native_only_structural_impl
    }
}

// TODO: how to handle enums here correctly?
pub fn generate_init_shared_impl(fields: &Fields, _tag: Option<&String>) -> TokenStream {
    // self is &Shared<Self>
    let init_tokens = fields
        .iter()
        .flat_map(|field: &dyn AnyField| {
            let field_attributes = field.attributes();
            let datex_value_accessor = field.datex_value_accessor();
            let field_type = field.ty();
            let accessor = field.accessor();

            let mut tokens = vec![];

            if let Some(output) = &field_attributes.output {
                let output_type_or_instance = &output.output;
                tokens.push(match output_type_or_instance {
                    TypeOrInstance::Type(path) => {
                        quote! {
                            let on_update = <#path as DatexOutput<#field_type>>::init(&self.borrow().#accessor, runtime);
                            <#path as DatexOutput<#field_type>>::bind_shared_value(
                                self.container(),
                                ValueContainer::Local(#datex_value_accessor),
                                on_update,
                                runtime
                            );
                        }
                    }
                    TypeOrInstance::Instance(tokens) => {
                        quote! {
                            let instance = #tokens;
                            let on_update = <_ as DatexInstanceOutput<#field_type>>::init(&instance, &self.borrow().#accessor, runtime);
                            <_ as DatexInstanceOutput<#field_type>>::bind_shared_value(
                                instance,
                                self.container(),
                                ValueContainer::Local(#datex_value_accessor),
                                on_update,
                                runtime,
                            );
                        }
                    }
                });
            }
            if let Some(input) = &field_attributes.input {
                let input_type_or_instance = &input.input;
                tokens.push(match input_type_or_instance {
                    TypeOrInstance::Type(path) => {
                        quote! {
                            <#path as DatexInput<#field_type>>::bind_shared_value(
                                self.container(),
                                ValueContainer::Local(#datex_value_accessor),
                                runtime
                            );
                        }
                    }
                    TypeOrInstance::Instance(tokens) => {
                        quote! {
                            let instance = #tokens;
                            <_ as DatexInstanceInput<#field_type>>::bind_shared_value(
                                instance,
                                self.container(),
                                ValueContainer::Local(#datex_value_accessor),
                                runtime,
                            );
                        }
                    }
                });
            }
            tokens.into_iter()
        })
        .collect::<Vec<_>>();
    quote! {
        #(#init_tokens)*
    }
}

pub fn generate_datex_native_only_structural(structure_data: &StructureData) -> TokenStream {
    let StructureData { ident, generics, .. } = structure_data;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    // TODO: validate that all children also implement DatexNativeOnlyStructural
    match structure_data.attributes.type_kind {
        TypeKind::Structural { only_structural: false } => quote! {
            impl #impl_generics DatexNativeStructural for #ident #ty_generics #where_clause {}
        },
        TypeKind::Structural { only_structural: true } => quote! {
            impl #impl_generics DatexNativeStructural for #ident #ty_generics #where_clause {}
            impl #impl_generics DatexNativeOnlyStructural for #ident #ty_generics #where_clause {}
        },
        _ => quote! {},
    }
}
