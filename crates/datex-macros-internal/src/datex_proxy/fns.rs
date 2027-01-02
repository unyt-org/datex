use crate::datex_proxy::helpers::{NameAttributes, get_pointer_address_for_fn};
use crate::datex_proxy::native_callable::generate_native_callable_from_fn;
use crate::utils::{derive_datex_prelude, get_datex_core_crate_name, get_project_relative_file_path};
use proc_macro2::TokenStream;
use quote::quote;
use syn::ItemFn;

/// `#[datex]` / `#[datex(name = "...")]` on a top-level function:
/// keeps the function as is and registers it, so the runtime exposes it as an
/// endpoint property
pub fn generate_fn_glue_code(args: Option<TokenStream>, _input: TokenStream, mut item: ItemFn) -> TokenStream {
    let datex_core_crate_name = get_datex_core_crate_name();

    let attributes: Option<NameAttributes> = args
        .filter(|args| !args.is_empty())
        .map(|args| syn::parse2(args).unwrap_or_else(|e| panic!("invalid #[datex] attributes: {e}")));

    let fn_name = item.sig.ident.to_string();
    // endpoint property name: #[datex(name = "...")] or fn name
    let property_name = attributes
        .and_then(|attrs| attrs.name)
        .unwrap_or_else(|| fn_name.clone());

    let namespace = {
        let mut ns = get_project_relative_file_path();
        ns.set_extension("");
        ns.to_str().expect("Failed to convert file path to string").to_string()
    };
    let ptr_address_init = get_pointer_address_for_fn(&namespace, &fn_name);

    let callable = generate_native_callable_from_fn(&mut item);
    let prelude = derive_datex_prelude(false);

    quote! {
        #item

        const _: () = {
            #prelude

            #datex_core_crate_name::datex_registry::registry_register!(
                #datex_core_crate_name::datex_registry::DatexFunctionRegistration,
                DATEX_FUNCTION_REGISTRATIONS,
                #datex_core_crate_name::datex_registry::DatexFunctionRegistration {
                    name: #property_name,
                    create_function: |cache| ValueContainer::Shared(
                        /// SAFETY: The pointer address is generated at compile time and should be unique for each function.
                        OwnedSharedContainer::from(unsafe {
                            SelfOwnedSharedContainer::new_with_address(
                                BaseSharedValueContainer::new_with_inferred_allowed_type(
                                    #callable,
                                    SharedContainerMutability::Immutable,
                                    cache,
                                ),
                                #ptr_address_init,
                            )
                        }).into()
                    ),
                }
            );
        };
    }
}
