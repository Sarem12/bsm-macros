extern crate proc_macro;
use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput, Data};

use quote::quote;
#[proc_macro_attribute]
pub fn sling_enum(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // 1. Parse the Enum code into a Syntax Tree
    let input = parse_macro_input!(item as DeriveInput);
    let name = &input.ident;

    // 2. Extract the variants (Admin, Guest, etc.)
    let variants = if let Data::Enum(data) = &input.data {
        &data.variants
    } else {
        panic!("Sling: #[sling_enum] can only be used on Enums");
    };

    let variant_idents: Vec<_> = variants.iter().map(|v| &v.ident).collect();

    // 3. Generate the actual Rust code
    let expanded = quote! {
        // Keep the original enum so it stays readable in the code
        #input 

        impl AutoParse for #name {
            fn parse_val(s: &str) -> Option<Self> {
                match s.trim().as_str() {
                    #(
                        s if s == stringify!(#variant_idents).to_lowercase() => Some(#name::#variant_idents),
                    )*
                    _ => None,
                }
            }
            fn to_sling_string(&self) -> String {
                match self {
                    #( #name::#variant_idents => stringify!(#variant_idents), )*
                }
            }
        }
    };

    // 4. Hand the new code back to the compiler
    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn sling_struct(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let name = &input.ident;

    let fields = if let Data::Struct(data) = &input.data {
        &data.fields
    } else {
        return syn::Error::new_spanned(&input.ident, "Sling: #[sling_struct] can only be used on Structs")
            .to_compile_error()
            .into();
    };

    let field_idents: Vec<_> = fields.iter().map(|f| &f.ident).collect();
    let field_names: Vec<_> = field_idents.iter().map(|f| f.as_ref().unwrap().to_string()).collect();

    let expanded = quote! {
        #input // Keep original struct

        impl ::sling::AutoParse for #name {
            fn parse_val(s: &str) -> Option<Self> {
                let cleaned = s.trim().trim_matches(|c| c == '{' || c == '}');
                if cleaned.is_empty() { return None; }
                
                let mut map = ::std::collections::HashMap::new();
                for pair in cleaned.split(',') {
                    if let Some((k, v)) = pair.split_once(':') {
                        map.insert(k.trim(), v.trim());
                    }
                }

                Some(#name {
                    #(
                        #field_idents: map.get(#field_names)
                            .and_then(|v| <_ as ::sling::AutoParse>::parse_val(v))?,
                    )*
                })
            }

            fn to_sling_string(&self) -> String {
                let mut parts = Vec::new();
                #(
                    parts.push(format!("{}:{}", #field_names, self.#field_idents.to_sling_string()));
                )*
                format!("{{{}}}", parts.join(","))
            }
        }
    };

    TokenStream::from(expanded)
}