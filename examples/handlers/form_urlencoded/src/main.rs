//! An example of decoding requests from an HTML form element

use futures_util::future::{self, FutureExt};
use std::pin::Pin;
use url::form_urlencoded;

use irongate::handler::HandlerFuture;
use irongate::helpers::http::response::create_response;
use irongate::http::StatusCode;
use irongate::http_body_util::combinators::UnsyncBoxBody;
use irongate::http_body_util::BodyExt as _;
use irongate::mime::TEXT_PLAIN;
use irongate::prelude::*;
use irongate::router::builder::build_simple_router;
use irongate::router::Router;
use irongate::state::State;

/// Extracts the elements of the POST request and responds with the form keys and values
fn form_handler(mut state: State) -> Pin<Box<HandlerFuture>> {
    let f = UnsyncBoxBody::take_from(&mut state)
        .collect()
        .then(|full_body| match full_body {
            Ok(body_content) => {
                // Perform decoding on request body
                let body_content_bytes = body_content.to_bytes();
                let form_data = form_urlencoded::parse(&body_content_bytes).into_owned();
                // Add form keys and values to response body
                let mut res_body = String::new();
                for (key, value) in form_data {
                    let res_body_line = format!("{}: {}\n", key, value);
                    res_body.push_str(&res_body_line);
                }
                let res = create_response(&state, StatusCode::OK, TEXT_PLAIN, res_body);
                future::ok((state, res))
            }
            Err(e) => future::err((state, e.into())),
        });

    f.boxed()
}

/// Create a `Router`
fn router() -> Router {
    build_simple_router(|route| {
        route.post("/").to(form_handler);
    })
}

/// Start a server and use a `Router` to dispatch requests
pub fn main() {
    let addr = "127.0.0.1:7878";
    println!("Listening for requests at http://{}", addr);
    irongate::start(addr, router()).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use irongate::mime::APPLICATION_WWW_FORM_URLENCODED;
    use irongate::test::TestServer;

    #[test]
    fn form_request() {
        let test_server = TestServer::new(router()).unwrap();
        let response = test_server
            .client()
            .post(
                "http://localhost",
                "name=Bob&address=123+Jersey Ave.&message=Hello world%21",
                APPLICATION_WWW_FORM_URLENCODED,
            )
            .perform()
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.read_body().unwrap();
        assert_eq!(
            body,
            "name: Bob\naddress: 123 Jersey Ave.\nmessage: Hello world!\n".as_bytes()
        );
    }
}
