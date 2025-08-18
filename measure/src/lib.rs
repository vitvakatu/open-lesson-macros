use proc_macro2::TokenStream;
use quote::{format_ident, quote};

#[proc_macro_attribute]
pub fn measure(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    measure_impl(attr.into(), item.into()).into()
}

fn measure_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed_function = syn::parse2::<syn::ItemFn>(item.clone())
        .expect("measure macro can only be used on functions");

    let FunctionParts {
        vis,
        name,
        tmp_name,
        arg_names,
        attrs,
        body,
        new_signature,
        signature,
    } = extract_function_parts(&parsed_function);

    quote! {
        #(#attrs)*
        #vis #signature {
            #new_signature {
                #body
            }
            let start = std::time::Instant::now();
            let result = #tmp_name(#(#arg_names),*);
            let duration = start.elapsed();
            println!("{} took: {:.2?} seconds", stringify!(#name), duration.as_secs_f64());
            result
        }
    }
}

struct FunctionParts {
    vis: syn::Visibility,
    name: syn::Ident,
    tmp_name: syn::Ident,
    arg_names: Vec<Box<syn::Pat>>,
    attrs: Vec<syn::Attribute>,
    body: Box<syn::Block>,
    new_signature: syn::Signature,
    signature: syn::Signature,
}

fn extract_function_parts(parsed_function: &syn::ItemFn) -> FunctionParts {
    let vis = parsed_function.vis.clone();
    let signature = parsed_function.sig.clone();
    let name = parsed_function.sig.ident.clone();
    let tmp_name = format_ident!("{}_tmp", name);
    let new_signature = syn::Signature {
        ident: tmp_name.clone(),
        ..parsed_function.sig.clone()
    };
    let args = parsed_function.sig.inputs.clone();
    let arg_names = args
        .iter()
        .map(|arg| {
            if let syn::FnArg::Typed(arg) = arg {
                arg.pat.clone()
            } else {
                panic!("measure macro can only be used on static functions");
            }
        })
        .collect();
    let attrs = parsed_function.attrs.clone();
    let body = parsed_function.block.clone();
    FunctionParts {
        vis,
        name,
        tmp_name,
        arg_names,
        attrs,
        body,
        signature,
        new_signature,
    }
}
