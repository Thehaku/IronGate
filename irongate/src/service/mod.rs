//! Defines the `irongateService` type which is used to wrap a irongate application and interface with
//! Hyper.

use std::net::SocketAddr;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use bytes::Bytes;
use futures_util::future::{BoxFuture, FutureExt};
use http::{Request, Response};
use http_body::Body as HttpBody;
use hyper::service::Service;

use crate::handler::NewHandler;
use crate::helpers::http::Body;
use crate::state::State;

mod trap;

pub use trap::call_handler;

/// Wraps a `NewHandler` which will be used to serve requests. Used in `irongate::os::*` to bind
/// incoming connections to `ConnectedirongateService` values.
pub(crate) struct irongateService<T>
where
    T: NewHandler + 'static,
{
    handler: Arc<T>,
}

impl<T> irongateService<T>
where
    T: NewHandler + 'static,
{
    pub(crate) fn new(handler: T) -> irongateService<T> {
        irongateService {
            handler: Arc::new(handler),
        }
    }

    pub(crate) fn connect(&self, client_addr: SocketAddr) -> ConnectedirongateService<T> {
        ConnectedirongateService {
            client_addr,
            handler: self.handler.clone(),
        }
    }
}

/// A `irongateService` which has been connected to a client. The major difference is that a
/// `client_addr` has been assigned (as this isn't available from Hyper).
pub(crate) struct ConnectedirongateService<T>
where
    T: NewHandler + 'static,
{
    handler: Arc<T>,
    client_addr: SocketAddr,
}

impl<B, T> Service<Request<B>> for ConnectedirongateService<T>
where
    B: HttpBody<Data = Bytes> + Send + 'static,
    B::Error: std::error::Error + Send + Sync,
    T: NewHandler,
{
    type Response = Response<Body>;
    type Error = anyhow::Error;
    type Future = BoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn call(&self, req: Request<B>) -> Self::Future {
        let state = State::from_request(req, self.client_addr);
        call_handler(self.handler.clone(), AssertUnwindSafe(state)).boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use http::StatusCode;

    use crate::helpers::http::response::create_empty_response;
    use crate::helpers::http::Body;
    use crate::router::builder::*;
    use crate::state::State;

    fn handler(state: State) -> (State, Response<Body>) {
        let res = create_empty_response(&state, StatusCode::ACCEPTED);
        (state, res)
    }

    #[test]
    fn new_handler_closure() {
        let service = irongateService::new(|| Ok(handler));

        let req = Request::get("http://localhost/")
            .body(Body::default())
            .unwrap();
        let f = service
            .connect("127.0.0.1:10000".parse().unwrap())
            .call(req);
        let response = futures_executor::block_on(f).unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);
    }

    #[test]
    fn router() {
        let router = build_simple_router(|route| {
            route.get("/").to(handler);
        });

        let service = irongateService::new(router);

        let req = Request::get("http://localhost/")
            .body(Body::default())
            .unwrap();
        let f = service
            .connect("127.0.0.1:10000".parse().unwrap())
            .call(req);
        let response = futures_executor::block_on(f).unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);
    }
}
