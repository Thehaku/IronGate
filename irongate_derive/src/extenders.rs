use quote::quote;

pub(crate) fn bad_request_static_response_extender(
    ast: &syn::DeriveInput,
) -> proc_macro::TokenStream {
    let name = &ast.ident;
    let (impl_generics, ty_generics, where_clause) = ast.generics.split_for_impl();

    let expanded = quote! {
        impl #impl_generics ::irongate::router::response::StaticResponseExtender for #name
            #ty_generics #where_clause
        {
            type ResBody = ::irongate::http_body_util::combinators::UnsyncBoxBody<::irongate::bytes::Bytes, ::std::io::Error>;

            fn extend(state: &mut ::irongate::state::State, res: &mut ::irongate::http::Response<Self::ResBody>) {
                res.headers_mut().insert(::irongate::helpers::http::header::X_REQUEST_ID,
                                         ::irongate::state::request_id(state).parse().unwrap());
                *res.status_mut() = ::irongate::http::StatusCode::BAD_REQUEST;
            }
        }
    };

    expanded.into()
}
