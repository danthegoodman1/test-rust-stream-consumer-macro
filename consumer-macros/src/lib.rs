use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input, ItemFn, LitStr, Token,
};

struct ConsumerArgs {
    key: String,
    produces: Option<String>,
}

impl Parse for ConsumerArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // Parse the first string literal (the consumer key)
        let key: LitStr = input.parse()?;
        let mut produces = None;

        // Check if there's a comma followed by "produces"
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;

            let ident: syn::Ident = input.parse()?;
            if ident != "produces" {
                return Err(syn::Error::new_spanned(ident, "expected 'produces'"));
            }

            input.parse::<Token![=]>()?;
            let produces_lit: LitStr = input.parse()?;
            produces = Some(produces_lit.value());
        }

        Ok(ConsumerArgs {
            key: key.value(),
            produces,
        })
    }
}

/// #[consumer("input-topic")]
/// #[consumer("input-topic", produces = "output-topic")]
///
/// Registers a function as an event consumer. The function can take any type that implements
/// Deserialize and return any type that implements Serialize. The macro will automatically
/// handle conversion to/from serde_json::Value.
///
/// Example:
/// ```
/// #[consumer("my-event", produces = "processed-event")]
/// fn handle_event(input: MyEvent) -> MyResponse {
///     // process event
/// }
/// ```
#[proc_macro_attribute]
pub fn consumer(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as ConsumerArgs);
    let func = parse_macro_input!(item as ItemFn);

    let key = args.key;
    let produces_value = match args.produces {
        Some(p) => quote! { Some(#p) },
        None => quote! { None },
    };

    let fn_name = &func.sig.ident;

    // Create a unique wrapper function name
    let wrapper_name = format_ident!("__wrapper_{}", fn_name);

    // Create a unique static name to avoid collisions
    let static_name = format_ident!("__REGISTER_{}", fn_name);

    let expanded = quote! {
        #func

        // Generate a wrapper function that handles serialization/deserialization
        #[allow(non_snake_case)]
        fn #wrapper_name(input: &serde_json::Value) -> Option<Vec<serde_json::Value>> {
            // Deserialize input to the expected type
            let deserialized = match serde_json::from_value(input.clone()) {
                Ok(v) => v,
                Err(e) => {
                    return Some(vec![serde_json::json!({
                        "error": format!("Failed to deserialize input: {}", e)
                    })]);
                }
            };

            // Call the actual consumer function
            let result = #fn_name(deserialized);

            // Handle the result based on its type
            // The user can return:
            // - None (no output)
            // - Some(single_value) (one output)
            // - Some(vec![...]) (multiple outputs)
            match serde_json::to_value(&result) {
                Ok(serialized) => {
                    // Check if result is None
                    if serialized.is_null() {
                        return None;
                    }

                    // Check if result is Some(array)
                    if let Some(arr) = serialized.as_array() {
                        // It's an array, convert each element
                        return Some(arr.clone());
                    }

                    // It's Some(single_value), wrap in array
                    Some(vec![serialized])
                }
                Err(e) => {
                    Some(vec![serde_json::json!({
                        "error": format!("Failed to serialize output: {}", e)
                    })])
                }
            }
        }

        // submit into the inventory
        #[allow(non_upper_case_globals)]
        #[used]
        #[allow(dead_code)]
        static #static_name: () = {
            inventory::submit! {
                consumer_registry::Consumer {
                    key: #key,
                    produces: #produces_value,
                    func: #wrapper_name,
                }
            }
        };
    };
    expanded.into()
}
