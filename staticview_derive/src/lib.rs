use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, GenericParam, Type, parse_macro_input};

#[proc_macro_derive(StaticView)]
pub fn derive_static_view(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // must have exactly one lifetime
    let lifetime = input
        .generics
        .params
        .iter()
        .find_map(|p| {
            if let GenericParam::Lifetime(lt) = p {
                Some(&lt.lifetime)
            } else {
                None
            }
        })
        .expect("StaticView: struct must have exactly one lifetime parameter");

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(f) => &f.named,
            _ => panic!("StaticView: only named fields are supported"),
        },
        _ => panic!("StaticView: only structs are supported"),
    };

    let mut extract_calls = Vec::new(); // tokens for building SlicePart array entries
    let mut reconstruct = Vec::new(); // tokens for reconstructing each field
    let mut slice_index = 0usize; // index into the parts/ptrs arrays

    for field in fields.iter() {
        let field_name = field.ident.as_ref().unwrap();
        let ty = &field.ty;

        match classify_field(ty) {
            FieldKind::Str => {
                let idx = slice_index;
                extract_calls.push(quote! {
                    ::staticview::extract_slice_part::<str, u8>(&self.#field_name)
                });
                reconstruct.push(quote! {
                    #field_name: core::str::from_utf8_unchecked(
                        core::slice::from_raw_parts(
                            ptrs[#idx],
                            parts[#idx].total_size / parts[#idx].elem_size,
                        )
                    )
                });
                slice_index += 1;
            }
            FieldKind::Slice(elem_ty) => {
                let idx = slice_index;
                extract_calls.push(quote! {
                    ::staticview::extract_slice_part::<[#elem_ty], #elem_ty>(&self.#field_name)
                });
                reconstruct.push(quote! {
                    #field_name: core::slice::from_raw_parts(
                        ptrs[#idx] as *const #elem_ty,
                        parts[#idx].total_size / parts[#idx].elem_size,
                    )
                });
                slice_index += 1;
            }
            FieldKind::Cow => {
                reconstruct.push(quote! {
                    #field_name: self.#field_name.clone().into_owned().into()
                });
            }
            FieldKind::StaticBox => {
                reconstruct.push(quote! {
                    #field_name: self.#field_name.static_view()
                });
            }
            FieldKind::Owned => {
                reconstruct.push(quote! {
                    #field_name: self.#field_name.clone()
                });
            }
        }
    }

    let expanded = quote! {
        unsafe impl<#lifetime> ::staticview::StaticView for #name<#lifetime> {
            type Static = #name<'static>;

            fn static_view(&self) -> ::staticview::StaticBox<Self::Static> {
                let parts = [#(#extract_calls),*];

                unsafe {
                    let (buf, layout, ptrs) = ::staticview::alloc_and_copy(&parts);

                    let value = #name {
                        #(#reconstruct),*
                    };

                    ::staticview::build_static_box(buf, layout, core::mem::transmute(value))
                }
            }
        }
    };

    expanded.into()
}

enum FieldKind {
    Str,
    Slice(Type),
    Cow,
    StaticBox,
    Owned,
}

fn classify_field(ty: &Type) -> FieldKind {
    if let Type::Reference(r) = ty {
        let inner = &*r.elem;
        // &str
        if let Type::Path(p) = inner {
            if p.path.is_ident("str") {
                return FieldKind::Str;
            }
        }
        // &[T]
        if let Type::Slice(s) = inner {
            return FieldKind::Slice((*s.elem).clone());
        }
    }
    if let Type::Path(p) = ty {
        if let Some(seg) = p.path.segments.last() {
            // Cow<'_, B>
            if seg.ident == "Cow" {
                return FieldKind::Cow;
            }
            // StaticBox<T>
            if seg.ident == "StaticBox" {
                return FieldKind::StaticBox;
            }
        }
    }
    FieldKind::Owned
}
